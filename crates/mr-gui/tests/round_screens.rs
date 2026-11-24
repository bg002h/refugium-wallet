//! Plan lane D23, D23-8, `round_screens.rs`: the round's close. Lane U's
//! "Done when, per screen" for every screen this round adds (Node, Create
//! steps 1 to 5, Restore steps 1 to 6, Balance, Receive, Send): contrast, a
//! 44 px minimum target, a keyboard-only traversal with the focus ring
//! visible, and every control named; the round's entry points (ruling PMD-6;
//! UI §4.2.1 "Screen 'Node'"); and no Core call on mock time (§4.2.1 "No
//! background watching", ruling S1; §12.2 Receive).
//!
//! Every screen runs on Slint's testing backend with mock time, over a
//! scripted Core (plan "Test seams") and the real `api` calls; the
//! monotonic clock is a test clock moved by hand ("Test seams", *Clocks*).
//! The scripted tips are at this computer's clock, which check 7 reads.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::cell::Cell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use common::{INTERACTIVE, Node, by_label, has_label};
use i_slint_backend_testing::ElementRoot;
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_codec::api::{ExportRequest, KeyRequest, Network, ScriptedIo, SeatCheckRequest};
use mr_gui::shell;
use mr_gui::ui::{
    AppWindow, BalanceBridge, CreateBridge, NodeBridge, RestoreBridge, RoundBridge, Route,
    SaveLoadBridge, SendBridge, ShellBridge, Theme,
};
use refugium_node::core::{Failure, Method};
use refugium_node::fake::{Event, ScriptedCore};
use refugium_node::job::JobKind;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::fixtures;
use refugium_view::route::Route as ViewRoute;
use serde_json::{Value, json};
use slint::platform::WindowEvent;
use slint::winit_030::winit::keyboard::ModifiersState;
use slint::{Color, ComponentHandle};

// ---- Fixtures: the signet test wallets only ---------------------------------

/// The restore set (mnemonic-refugium `design/SPEC_mr_codec_api.md` §8.3).
const CARD: &str = "mr1q2qgytesqqs2pprl6hkvsyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc8kym3hjfgx6uc";
const PLATE0: &str = "mk1qpe88wpqqsqs464za2dx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7gyfjmqank3knfxx mk1qpe88wppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5unnhzkumsmzh2ys08lyfdq";
const PLATE1: &str = "mk1qplq0wpqqsqs464zafwn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jw49rgyrxvqy6c75 mk1qplq0wpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv3ls8h9u5futln6j2m7t8pfq";
const SC0: &str = "2137a84b584e5429:@0=sc:c400-b6d1-75c8-f0f0-9bec-abd1-8fe8-c6f5";
const SC1: &str = "2137a84b584e5429:@1=sc:14cb-7623-adb1-8ddd-d0b4-4567-a689-5f7a";
/// Seat @0's and @1's key records (the API spec §8.2's `REC0`, `REC1`).
const REC0: &str = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
const REC1: &str = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn";
const TIP_TIME: u64 = 1_790_985_704;
const N: &str = "watch-2137a84b";
/// The restore set's export at the scripted tip: mr 922027fe gives 34.
const DESCRIPTORS: usize = 34;
/// BIP 173's testnet example (a signet address).
const PAY: &str = "tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx";
/// BIP 174's magic and two more bytes, as `walletcreatefundedpsbt` gives
/// them in base64.
const PSBT_B64: &str = "cHNidP8BAA==";
/// Seed words, refused by every round field (UI §4.6.1).
const SEED_WORDS: &str = "bacon bacon bacon bacon bacon bacon";
const SEED_TEXT: &str = "This looks like seed words. Refugium Wallet never takes cold seeds here. If these are the words of one of your cold seeds, treat that seed as exposed: before any deposit, make a new seed for its seat; if the Refugium holds coins, plan a move (Recovery manual).";
const MINUTES_61: Duration = Duration::from_secs(61 * 60);

fn now() -> u64 {
    SystemClock.now()
}

/// A tip that passes checks 5 to 7.
fn tip() -> Value {
    json!({
        "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
        "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
    })
}

/// The time of a height-100 tip: 2021-06-01, early enough that the band's
/// early edge of every path falls before 2046-01-01, so mr's "paths that
/// open in 2046 or later" refusal does not fire, while both tip warnings do.
const TIP_100_TIME: u64 = 1_622_505_600;

/// `tip()` at height `blocks` (its `blocks` and `headers`), at
/// `TIP_100_TIME` (every caller passes 100).
fn tip_at(blocks: u64) -> Value {
    let mut t = tip();
    t["blocks"] = json!(blocks);
    t["headers"] = json!(blocks);
    t["mediantime"] = json!(TIP_100_TIME);
    t
}

/// mr's first tip warning at a tip of height 100 and time 1,622,505,600,
/// after its `warning: ` (mr-codec d954848b).
const TIP_W1: &str = "tip height 100 and time 1,622,505,600 disagree by 272 days with this \
release's anchor (height 0, 2020-09-01) extrapolated at 10 minutes per block, more than 180 days";
/// mr's second tip warning at that tip, after its `warning: `.
const TIP_W2: &str = "this release's anchor is 273 days old at this tip, which does not explain \
a gap of 272 days: check `--height` and `--time` (`blocks` and `mediantime` in your node's \
`bitcoin-cli getblockchaininfo`) or `--accept-tip`";
/// mr's first `--same-seed` warning line at a Mint under its consent.
const SS1_LINE: &str = "warning: seats @0 and @1 hold one seed (equal master fingerprints) inside \
one `thresh`: one seed then supplies several of the signatures the path requires, so the quorum \
is weaker than it looks";
/// mr's second `--same-seed` warning line.
const SS2_LINE: &str = "warning: seats @0 and @1 hold one seed (equal master fingerprints), which \
alone meets the quorum 2 of @0, @1, @2: whoever holds that seed spends there with no other signer";

/// A tip on which check 6 fails (row R14: "still syncing").
fn tip_syncing() -> Value {
    json!({
        "chain": "signet", "blocks": 10, "headers": 20, "time": now(),
        "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
    })
}

fn usable(txcount: u64) -> Value {
    json!({ "walletname": N, "private_keys_enabled": false, "descriptors": true,
            "scanning": false, "txcount": txcount })
}

fn imported() -> Value {
    Value::Array(
        (0..DESCRIPTORS)
            .map(|_| json!({ "success": true }))
            .collect(),
    )
}

/// The restore set's export, read once from mr: every descriptor (with its
/// checksum), member (0, 0)'s receive and change descriptors, mr's receive
/// address at index 0 and change address at index 0.
struct Set {
    descriptors: Vec<String>,
    receive: String,
    change: String,
    a0: String,
    change0: String,
}

fn set() -> &'static Set {
    static SET: OnceLock<Set> = OnceLock::new();
    SET.get_or_init(|| {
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
                assert_eq!(d.len(), DESCRIPTORS);
                let first = |desc: &str| {
                    mr_codec::export::addresses(desc, [0, 0], Network::Signet).unwrap()[0].clone()
                };
                Set {
                    a0: first(&d[0].descriptor),
                    change0: first(&d[1].descriptor),
                    receive: d[0].descriptor.clone(),
                    change: d[1].descriptor.clone(),
                    descriptors: d.into_iter().map(|w| w.descriptor).collect(),
                }
            })
            .unwrap()
            .join()
            .unwrap()
    })
}

fn utxo(n: u64, amount: &str, parent: &str) -> String {
    format!(
        "{{\"txid\": \"{n:064x}\", \"vout\": 0, \"address\": \"tb1qx\", \"amount\": {amount}, \
         \"confirmations\": 2, \"spendable\": false, \"solvable\": true, \
         \"parent_descs\": [{}], \"safe\": true}}",
        json!(parent)
    )
}

/// Member (0, 0) holds 0.00150000 sBTC on its receive chain and 0.00050000
/// on its change chain.
fn unspent() -> String {
    let s = set();
    format!(
        "[{}, {}]",
        utxo(1, "0.00150000", &s.receive),
        utxo(2, "0.00050000", &s.change)
    )
}

// ---- Scripts: one job's calls each ------------------------------------------

/// A Check's tip read.
fn add_check(sc: &ScriptedCore) {
    sc.reply(Method::GetBlockchainInfo, tip());
}

/// A run on a loaded N that imports every descriptor and reaches Watching.
fn add_run_import(sc: &ScriptedCore) {
    sc.reply(Method::ListWallets, json!([N]));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": N, "descriptors": [] }),
    );
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(Method::ImportDescriptors, imported());
    sc.reply(Method::GetWalletInfo, usable(0));
}

/// A Balance read that finds member (0, 0)'s two outputs.
fn add_balance_read(sc: &ScriptedCore) {
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply_text(Method::ListUnspent, &unspent());
    sc.reply_text(
        Method::GetBalances,
        "{\"mine\": {\"trusted\": 0.00200000, \"untrusted_pending\": 0.00000000, \"immature\": 0.00000000}}",
    );
}

/// A Receive read that finds index 0 unused.
fn add_receive_read(sc: &ScriptedCore) {
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::DeriveAddresses, json!([set().a0]));
    sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
}

/// A Build that pays 0.0015 sBTC to `PAY` from member (0, 0).
fn add_build(sc: &ScriptedCore) {
    let s = set();
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(
        Method::ValidateAddress,
        json!({ "isvalid": true, "address": PAY }),
    );
    sc.reply(
        Method::GetAddressInfo,
        json!({ "address": PAY, "ismine": false }),
    );
    sc.reply(Method::DeriveAddresses, json!([s.change0]));
    sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    sc.reply_text(Method::ListUnspent, &unspent());
    sc.reply_text(
        Method::WalletCreateFundedPsbt,
        &format!("{{\"psbt\": \"{PSBT_B64}\", \"fee\": 0.00000141, \"changepos\": 1}}"),
    );
    sc.reply_text(
        Method::DecodePsbt,
        &format!(
            "{{\"tx\": {{\"vin\": [], \"vout\": [\
             {{\"value\": 0.00150000, \"n\": 0, \"scriptPubKey\": {{\"address\": \"{PAY}\"}}}}, \
             {{\"value\": 0.00049859, \"n\": 1, \"scriptPubKey\": {{\"address\": \"{}\"}}}}]}}, \
             \"inputs\": [{{\"witness_utxo\": {{\"amount\": 0.00150000}}}}, \
             {{\"witness_utxo\": {{\"amount\": 0.00050000}}}}], \"fee\": 0.00000141}}",
            s.change0
        ),
    );
}

// ---- The window --------------------------------------------------------------

/// A monotonic clock the test moves by hand ("Test seams", *Clocks*).
#[derive(Clone, Default)]
struct TestClock(Rc<Cell<Duration>>);

impl TestClock {
    fn advance(&self, by: Duration) {
        self.0.set(self.0.get() + by);
    }
}

impl mr_gui::clock::MonotonicClock for TestClock {
    fn since_start(&self) -> Duration {
        self.0.get()
    }
}

fn init() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_mock_time);
}

/// A window over `sc` and `clock`; no start-up try yet.
fn app_with(sc: &ScriptedCore, clock: &TestClock) -> AppWindow {
    init();
    let app = AppWindow::new().unwrap();
    common::quiet_settings();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(clock.clone()),
    ));
    app.show().unwrap();
    app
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

/// Process queued events for `real` of this computer's time: long enough for
/// a worker thread started meanwhile to reach the scripted Core.
fn pump_for(real: Duration) {
    let until = Instant::now() + real;
    while Instant::now() < until {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn idle(a: &AppWindow) -> bool {
    !a.global::<NodeBridge>().get_job_running() && a.global::<RoundBridge>().get_mr_running() == 0
}

fn route(app: &AppWindow) -> Route {
    app.global::<ShellBridge>().get_route()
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

fn state_name(app: &AppWindow) -> String {
    app.global::<NodeBridge>().get_state_name().to_string()
}

/// The start-up try (UI §4.2.1 row N1), run to its end.
fn start_up(app: &AppWindow) {
    shell::start_up_connect(app);
    pump_until(app, "the start-up Connect", idle);
}

/// Back to the start screen, from wherever the window is.
fn to_start(app: &AppWindow) {
    if route(app) != Route::Start {
        by_label(app, "Back to start").invoke_accessible_default_action();
    }
    assert_eq!(route(app), Route::Start);
}

/// The Node screen's own fields and Connect are on screen (the Node screen,
/// or Restore's step 1, which is the Node screen: §12.1's step table).
fn node_screen_shown(app: &AppWindow) -> bool {
    by_role(app, AccessibleRole::TextInput, "Port").is_some()
        && by_role(app, AccessibleRole::TextInput, "Cookie file").is_some()
        && by_role(app, AccessibleRole::Button, "Connect").is_some()
}

fn open_node_screen(app: &AppWindow) {
    to_start(app);
    by_label(app, "Connect to your node").invoke_accessible_default_action();
    assert_eq!(route(app), Route::Node);
}

/// Create steps 1 and 2 of UI §8.3's example, through the screen's
/// callbacks, from the start screen.
fn create_steps_1_and_2(app: &AppWindow) {
    create_open(app);
    create_fill_1_and_2(app);
}

/// FIX file workflow D4: when the window holds work, the start screen's "Create a Refugium" and
/// "Open a Refugium from its plates" ask the New question first; these rows start fresh work,
/// so they answer "Close without saving".
fn answer_new(app: &AppWindow) {
    if let Some(b) = by_role(app, AccessibleRole::Button, "Close without saving") {
        b.invoke_accessible_default_action();
    }
}

/// The Create route, from the start screen.
fn create_open(app: &AppWindow) {
    to_start(app);
    by_label(app, "Create a Refugium").invoke_accessible_default_action();
    answer_new(app);
    assert_eq!(route(app), Route::CreateSetup);
}

/// Steps 1 and 2 filled, through the screen's callbacks.
fn create_fill_1_and_2(app: &AppWindow) {
    let b = app.global::<CreateBridge>();
    b.invoke_choose_preset("owner-heir".into());
    assert!(b.invoke_open_step(2));
    let a = slint::Model::row_data(&b.get_rows(), 0).unwrap().id;
    b.invoke_tick_row_role(a, common::role_index("creator"), true);
    b.invoke_set_name(a, "Ann".into());
    b.invoke_toggle_row_letter(a, common::role_index("creator"), "B".into());
    let h = slint::Model::row_data(&b.get_rows(), 1).unwrap().id;
    b.invoke_tick_row_role(h, common::role_index("heir"), true);
    b.invoke_set_name(h, "Ben".into());
    b.invoke_toggle_row_letter(h, common::role_index("heir"), "P".into());
    b.invoke_choose_seed(0, "B".into());
    b.invoke_choose_seed(1, "P".into());
    b.invoke_set_sibling(true);
    let words: Vec<_> = slint::Model::iter(&b.get_first_words()).collect();
    for w in words {
        b.invoke_toggle_first_word(w.letter);
    }
}

/// Create step 3, its path line drawn (or its not-Synced text).
fn create_step3(app: &AppWindow) {
    create_steps_1_and_2(app);
    assert!(app.global::<CreateBridge>().invoke_open_step(3));
    pump_until(app, "step 3's path call", idle);
}

/// Create step 4, the keys given.
fn create_step4(app: &AppWindow) {
    create_step3(app);
    let b = app.global::<CreateBridge>();
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.invoke_open_step(4));
}

/// The restore set typed into Restore steps 2 to 4.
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

/// Restore steps 2 to 4 filled, step 5 open, from the start screen.
fn restore_step5(app: &AppWindow) {
    to_start(app);
    by_label(app, "Open a Refugium from its plates").invoke_accessible_default_action();
    answer_new(app);
    assert_eq!(route(app), Route::Restore);
    let b = app.global::<RestoreBridge>();
    fill_restore_set(&b);
    assert!(b.invoke_open_step(5));
}

/// Step 5 Checked (the script holds the Check's tip read).
fn checked(app: &AppWindow) {
    restore_step5(app);
    press(app, "Check");
    pump_until(app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_watch_enabled()
    });
}

/// Step 6 at Watching (the script holds a Check and a run).
fn watching(app: &AppWindow) {
    checked(app);
    press(app, "Watch this Refugium");
    pump_until(app, "Watching", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s6_kind() == 4
    });
}

/// Balance from step 6's Continue, its read ended.
fn balance(app: &AppWindow) {
    press(app, "Open your Refugium");
    assert_eq!(route(app), Route::Dashboard);
    pump_until(app, "Balance's read", idle);
}

/// Send open, From chosen, the fields typed.
fn send_filled(app: &AppWindow) {
    press(app, "Send");
    assert_eq!(route(app), Route::RoundSend);
    let s = app.global::<SendBridge>();
    s.invoke_choose(0);
    s.invoke_pay_to_edited(PAY.into());
    s.invoke_amount_edited("0.0015".into());
    s.invoke_fee_edited("1.5".into());
    pump_until(app, "Build enabled", |a| {
        a.global::<SendBridge>().get_build_enabled()
    });
}

/// Every accessible element on screen, in tree order, as text: its role,
/// label, value and whether it is enabled.
fn screen(app: &AppWindow) -> Vec<String> {
    let mut out = Vec::new();
    app.root_element().visit_descendants(|e| {
        if let Some(role) = e.accessible_role()
            && role != AccessibleRole::None
        {
            out.push(format!(
                "{role:?} {:?} value={:?} enabled={:?}",
                e.accessible_label().unwrap_or_default(),
                e.accessible_value().unwrap_or_default(),
                e.accessible_enabled(),
            ));
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    out
}

// ---- The tour: every screen this round adds ---------------------------------

/// Walk every screen this round adds, in one window, calling `visit` with
/// each screen's name once it is drawn: the Node screen (Node not reachable
/// and Synced), the start screen, Create steps 1 to 5 (with the save dialog
/// and the close question), Restore steps 1 to 6 (with the wallet-file
/// screen), Balance, Receive and Send (with a Review and the save dialog).
fn tour(mut visit: impl FnMut(&str, &AppWindow)) {
    let sc = ScriptedCore::new();
    sc.cookie("__cookie__:aaaa");
    sc.fail(Method::GetNetworkInfo, Failure::NoReply);
    let clock = TestClock::default();
    let app = app_with(&sc, &clock);
    start_up(&app);
    assert_eq!(route(&app), Route::Node);
    visit("Node screen, Node not reachable", &app);
    let sc = sc.clone().synced(now());
    press(&app, "Retry");
    pump_until(&app, "the Retry", idle);
    assert_eq!(state_name(&app), "Synced");
    visit("Node screen, Synced", &app);
    to_start(&app);
    visit("start screen", &app);

    // Create.
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    let c = app.global::<CreateBridge>();
    visit("Create step 1, Guided", &app);
    c.invoke_set_advanced(true);
    // Fixture rule F-2 (walk-2 PR 3): the disclosures open.
    c.invoke_toggle_details("step1".into());
    visit("Create step 1, Advanced", &app);
    c.invoke_set_advanced(false);
    create_steps_1_and_2(&app);
    visit("Create step 2", &app);
    assert!(c.invoke_open_step(3));
    pump_until(&app, "step 3's path call", idle);
    c.invoke_toggle_details("step3".into());
    visit("Create step 3", &app);
    c.invoke_edit_key(0, REC0.into());
    c.invoke_edit_key(1, REC1.into());
    assert!(c.invoke_open_step(4));
    visit("Create step 4", &app);
    sc.reply(Method::GetBlockchainInfo, tip());
    press(&app, "Mint");
    pump_until(&app, "the Mint", idle);
    assert!(c.get_minted(), "not Minted: {}", c.get_job_text());
    // SL-11: with no file open, a Mint asks T24; the question lies over the page.
    visit("Create, the Mint question dialog", &app);
    press(&app, "Not now");
    c.invoke_toggle_details("minted".into());
    visit("Create step 4, Minted", &app);
    press(&app, "Save as text file…");
    assert!(c.get_save_open());
    visit("Create, the save dialog", &app);
    press(&app, "Go back");
    assert!(c.invoke_open_step(5));
    c.invoke_toggle_kit_notes(0);
    c.invoke_toggle_details("checklist".into());
    c.invoke_toggle_details("other".into());
    visit("Create step 5", &app);
    app.window().dispatch_event(WindowEvent::CloseRequested);
    assert!(c.get_close_asking());
    visit("Create, the close question", &app);
    press(&app, "Go back");

    // Restore.
    to_start(&app);
    by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
    answer_new(&app);
    let r = app.global::<RestoreBridge>();
    assert_eq!(r.get_step(), 2, "Synced: step 1 is skipped");
    visit("Restore step 2", &app);
    r.invoke_edit_card(CARD.into());
    assert!(r.invoke_open_step(3));
    let i = r.invoke_add_plate();
    r.invoke_edit_plate(i, format!("@0={PLATE0}").into());
    let j = r.invoke_add_plate();
    r.invoke_edit_plate(j, format!("@1={PLATE1}").into());
    visit("Restore step 3", &app);
    assert!(r.invoke_open_step(4));
    let k = r.invoke_add_seat_check();
    r.invoke_edit_seat_check(k, SC0.into());
    let l = r.invoke_add_seat_check();
    r.invoke_edit_seat_check(l, SC1.into());
    visit("Restore step 4", &app);
    assert!(r.invoke_open_step(1));
    visit("Restore step 1", &app);
    assert!(r.invoke_open_step(5));
    visit("Restore step 5", &app);
    add_check(&sc);
    press(&app, "Check");
    pump_until(&app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_watch_enabled()
    });
    visit("Restore step 5, Checked", &app);
    // [W3a-E2] mr's panels are under "Show details", closed until pressed.
    press(&app, "Show details");
    visit("Restore step 5, Checked, details open", &app);
    press(&app, "Hide details");
    sc.reply(Method::ListWallets, json!([]));
    sc.reply(Method::ListWalletDir, json!({ "wallets": [] }));
    press(&app, "Watch this Refugium");
    pump_until(&app, "the wallet-file screen", |a| {
        a.global::<RestoreBridge>().get_s6_kind() == 2
    });
    visit("Restore step 6, the wallet-file screen", &app);
    sc.reply(Method::CreateWallet, json!({ "name": N, "warning": "" }));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": N, "descriptors": [] }),
    );
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(Method::ImportDescriptors, imported());
    sc.reply(Method::GetWalletInfo, usable(0));
    press(&app, "Create the wallet");
    pump_until(&app, "Watching", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s6_kind() == 4
    });
    visit("Restore step 6, Watching", &app);

    // Balance, Receive and Send.
    add_balance_read(&sc);
    balance(&app);
    assert!(app.global::<BalanceBridge>().get_has_sums());
    visit("Balance", &app);
    add_receive_read(&sc);
    press(&app, "Receive");
    pump_until(&app, "Receive's read", |a| {
        idle(a) && a.global::<BalanceBridge>().get_address() == set().a0.as_str()
    });
    visit("Receive", &app);
    add_balance_read(&sc);
    app.global::<BalanceBridge>().invoke_opened();
    app.global::<ShellBridge>()
        .invoke_navigate(Route::Dashboard);
    pump_until(&app, "Balance's read", idle);
    press(&app, "Send");
    visit("Send", &app);
    let s = app.global::<SendBridge>();
    s.invoke_choose(0);
    s.invoke_pay_to_edited(PAY.into());
    s.invoke_amount_edited("0.0015".into());
    s.invoke_fee_edited("1.5".into());
    add_build(&sc);
    pump_until(&app, "Build enabled", |a| {
        a.global::<SendBridge>().get_build_enabled()
    });
    press(&app, "Build PSBT");
    pump_until(&app, "the Build", |a| {
        idle(a) && a.global::<SendBridge>().get_has_review()
    });
    visit("Send, a Review", &app);
    press(&app, "Save unsigned PSBT…");
    assert!(s.get_save_open());
    visit("Send, the save dialog", &app);
    press(&app, "Go back");
}

// ---- Lane U: contrast ----------------------------------------------------------

fn luminance(c: Color) -> f64 {
    let lin = |v: u8| {
        let s = f64::from(v) / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.red()) + 0.7152 * lin(c.green()) + 0.0722 * lin(c.blue())
}

fn ratio(a: Color, b: Color) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// The body of the component `name` in `text`: from its `component <name>
/// inherits` line to the next top-level item.
fn component_body(text: &str, name: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let head = format!("component {name} inherits");
    let start = lines
        .iter()
        .position(|l| l.starts_with(&head) || l.starts_with(&format!("export {head}")))
        .unwrap_or_else(|| panic!("no component {name}"));
    let top = |l: &str| {
        [
            "component ",
            "export component ",
            "export global ",
            "export struct ",
            "export enum ",
        ]
        .iter()
        .any(|p| l.starts_with(p))
    };
    let end = lines[start + 1..]
        .iter()
        .position(|l| top(l))
        .map_or(lines.len(), |i| start + 1 + i);
    lines[start..end].join("\n")
}

/// The round's screens' sources: each round screen's file and the start
/// screen's, whole, and the shared components they draw with (the shell's
/// status bar and header, the widgets and wizard parts their `import` lines
/// name), each body alone.
fn round_sources() -> Vec<(String, String)> {
    let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("ui");
    let read = |p: &Path| std::fs::read_to_string(p).unwrap();
    let mut out = Vec::new();
    let mut round: Vec<PathBuf> = std::fs::read_dir(ui.join("round"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "slint"))
        .filter(|p| !p.ends_with("harness.slint"))
        .collect();
    round.sort();
    round.push(ui.join("start.slint"));
    for p in round {
        out.push((p.display().to_string(), read(&p)));
    }
    for (file, names) in [
        ("shell.slint", &["Footer", "StartFlowHeader"][..]),
        (
            "widgets.slint",
            &[
                "FocusRing",
                "Kicker",
                "Heading",
                "Icon",
                "ActionNotice",
                "Dot",
                "IceButton",
                "NetworkBand",
                "Panel",
                "IceGround",
                "Shield",
                "Brand",
            ][..],
        ),
        (
            "wizard/parts.slint",
            &["WizButton", "ModeTab", "Disc", "RailBody", "RailStep"][..],
        ),
    ] {
        let text = read(&ui.join(file));
        for name in names {
            out.push((format!("{file} {name}"), component_body(&text, name)));
        }
    }
    out
}

/// `Theme.<token>` names in the values of the property `prop` in `text`
/// (a value runs from its `prop:` to the `;` that ends it, over lines).
fn tokens_of(text: &str, prop: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let lines: Vec<&str> = text.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        let l = line.trim();
        let Some(rest) = l.strip_prefix(prop) else {
            continue;
        };
        let Some(value) = rest.trim_start().strip_prefix(':') else {
            continue;
        };
        let mut v = value.to_owned();
        let mut j = i + 1;
        while !v.contains(';') && j < lines.len() {
            v.push(' ');
            v.push_str(lines[j]);
            j += 1;
        }
        let v = v.split(';').next().unwrap_or("");
        let mut rest = v;
        while let Some(at) = rest.find("Theme.") {
            let tail = &rest[at + "Theme.".len()..];
            let name: String = tail
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
                .collect();
            rest = &tail[name.len()..];
            out.insert(name);
        }
    }
    out
}

#[test]
fn round_screens_contrast() {
    init();
    let app = AppWindow::new().unwrap();
    common::quiet_settings();
    let t = app.global::<Theme>();
    let colour = |name: &str| -> Option<Color> {
        Some(match name {
            "ground" => t.get_ground(),
            "glow" => t.get_glow(),
            "panel" => t.get_panel(),
            "panel-raised" => t.get_panel_raised(),
            "panel-deep" => t.get_panel_deep(),
            "card" => t.get_card(),
            "nav-active" => t.get_nav_active(),
            "nav-hover" => t.get_nav_hover(),
            "button-hover" => t.get_button_hover(),
            "button-pressed" => t.get_button_pressed(),
            "line" => t.get_line(),
            "line-soft" => t.get_line_soft(),
            "control-edge" => t.get_control_edge(),
            "text" => t.get_text(),
            "text-muted" => t.get_text_muted(),
            "caption" => t.get_caption(),
            "frost" => t.get_frost(),
            "frost-hover" => t.get_frost_hover(),
            "frost-pressed" => t.get_frost_pressed(),
            "amber-hover" => t.get_amber_hover(),
            "amber-pressed" => t.get_amber_pressed(),
            "on-frost" => t.get_on_frost(),
            "ice" => t.get_ice(),
            "ice-light" => t.get_ice_light(),
            "ice-deep" => t.get_ice_deep(),
            "amber" => t.get_amber(),
            "on-amber" => t.get_on_amber(),
            "amber-ground" => t.get_amber_ground(),
            "amber-pale" => t.get_amber_pale(),
            "heir" => t.get_heir(),
            "network-text" => t.get_network_text(),
            "network-ground" => t.get_network_ground(),
            "surface-done" => t.get_surface_done(),
            "scrim" => t.get_scrim(),
            _ => return None,
        })
    };
    // Fills a control draws its own text or mark on (UI §5.1): the pair
    // each needs, checked below; nothing else is drawn on them.
    let fills: &[(&str, &[&str])] = &[
        ("frost", &["on-frost"]),
        ("frost-hover", &["on-frost"]),
        ("frost-pressed", &["on-frost"]),
        ("amber", &["on-amber"]),
        // The amber button's hover and pressed shades (walk M1a, set C).
        ("amber-hover", &["on-amber"]),
        ("amber-pressed", &["on-amber"]),
        // TickBox's checked box: its tick.
        ("ice", &["on-frost"]),
        // Step 1's "Selected" chip (D24-E22).
        ("ice-light", &["on-frost"]),
        ("network-ground", &["network-text"]),
    ];
    // The focus ring's inner ring, drawn only on a frost button (checked
    // below, "focus ring").
    let on_frost_only = ["ground"];
    // Fills that are controls (3:1 against the grounds they sit on); the
    // network band is a label, its text checked above.
    let control_fills = [
        "frost",
        "frost-hover",
        "frost-pressed",
        "amber",
        "amber-hover",
        "amber-pressed",
        "ice",
    ];
    // Lines that only separate (UI §5.1: not a control and not text).
    let separators = ["line", "line-soft"];
    // Decorations: step 1's 8 px heir dots ("decorative, the text carries
    // the meaning", §8.3); no text is drawn on them. The confirm picture's calendar page
    // tab (`ice-deep`, as the grid's) is one too.
    let decorations = ["heir", "ice-deep"];
    // The secondary button's pressed ground (walk M1a, set C): transient, and
    // the pressed button draws only its own label (`text`) on it, checked
    // below; the grounds' other pairs do not apply to it.
    let pressed_grounds = ["button-pressed"];
    // The done step's disc (R4): it draws only its numeral and its ice border.
    let disc_grounds = ["surface-done"];
    let mut grounds = BTreeSet::new();
    let mut texts = BTreeSet::new();
    let mut controls = BTreeSet::new();
    let mut unknown = Vec::new();
    for (file, text) in round_sources() {
        for tok in tokens_of(&text, "background") {
            grounds.insert(tok);
        }
        for tok in tokens_of(&text, "color") {
            texts.insert(tok);
        }
        for prop in ["border-color", "stroke", "fill", "tone"] {
            for tok in tokens_of(&text, prop) {
                controls.insert(tok);
            }
        }
        for tok in tokens_of(&text, "background")
            .iter()
            .chain(&tokens_of(&text, "color"))
        {
            if colour(tok).is_none() {
                unknown.push(format!("{file}: Theme.{tok}"));
            }
        }
    }
    assert!(
        unknown.is_empty(),
        "tokens this test cannot read: {unknown:?}"
    );
    let fill_names: BTreeSet<&str> = fills.iter().map(|(f, _)| *f).collect();
    let on_fill: BTreeSet<&str> = fills.iter().flat_map(|(_, t)| t.iter().copied()).collect();
    let mut failures = Vec::new();
    let mut check = |what: &str, fg: &str, bg: &str, min: f64| {
        let (Some(f), Some(b)) = (colour(fg), colour(bg)) else {
            failures.push(format!("{what}: {fg} on {bg}: unknown token"));
            return;
        };
        let r = ratio(f, b);
        if r < min {
            failures.push(format!("{what}: {fg} on {bg} is {r:.2}:1, needs {min}:1"));
        }
    };
    // Text, 4.5:1, on every ground the round's screens draw text on.
    for bg in grounds.iter().filter(|g| {
        !fill_names.contains(g.as_str())
            && !separators.contains(&g.as_str())
            && !decorations.contains(&g.as_str())
            && !pressed_grounds.contains(&g.as_str())
            && !disc_grounds.contains(&g.as_str())
    }) {
        for fg in texts.iter().filter(|f| !on_fill.contains(f.as_str())) {
            check("text", fg, bg, 4.5);
        }
        // Controls and graphics, 3:1: edges, icons, the focus ring.
        for fg in controls.iter().filter(|c| {
            !separators.contains(&c.as_str())
                && !on_fill.contains(c.as_str())
                && !on_frost_only.contains(&c.as_str())
        }) {
            check("control", fg, bg, 3.0);
        }
    }
    for ground in pressed_grounds {
        check("text on a pressed ground", "text", ground, 4.5);
    }
    for ground in disc_grounds {
        check("numeral on a done disc", "text", ground, 4.5);
        check("border of a done disc", "ice", ground, 3.0);
    }
    for (fill, on) in fills {
        for fg in *on {
            check("text on a fill", fg, fill, 4.5);
        }
        // A filled control against the grounds it sits on.
        if grounds.contains(*fill) && control_fills.contains(fill) {
            for bg in ["ground", "panel", "panel-deep"] {
                check("filled control", fill, bg, 3.0);
            }
        }
    }
    // The focus ring on a frost button: a ground ring inside the ice ring.
    check("focus ring", "ground", "frost", 3.0);
    for text in &texts {
        assert!(
            colour(text).is_some(),
            "a text colour this test cannot read: {text}"
        );
    }
    assert!(
        failures.is_empty(),
        "contrast failures on the round's screens:\n{}",
        failures.join("\n")
    );
}

// ---- Lane U: 44 px, names, keyboard ------------------------------------------

fn interactive(app: &AppWindow) -> Vec<Node> {
    common::dump(app)
        .into_iter()
        .filter(|n| INTERACTIVE.contains(&n.role))
        .collect()
}

#[test]
fn round_screens_min_target() {
    let mut failures = Vec::new();
    let mut seen = 0;
    tour(|name, app| {
        for n in interactive(app) {
            seen += 1;
            if n.w < 44.0 || n.h < 44.0 {
                failures.push(format!(
                    "{name}: {:?} {:?} ({}) is {}x{}, under 44 px",
                    n.role, n.label, n.type_name, n.w, n.h
                ));
            }
        }
    });
    assert!(seen > 0, "no control on any screen?");
    assert!(
        failures.is_empty(),
        "controls under 44 px (UI §5.5):\n{}",
        failures.join("\n")
    );
}

#[test]
fn round_screens_accessible_names() {
    let mut failures = Vec::new();
    tour(|name, app| {
        let nodes = common::dump(app);
        assert!(
            nodes.iter().any(|n| INTERACTIVE.contains(&n.role)),
            "{name}: no control at all?"
        );
        for n in &nodes {
            if (INTERACTIVE.contains(&n.role) || n.role == AccessibleRole::Image)
                && n.label.trim().is_empty()
            {
                failures.push(format!("{name}: an unnamed {:?} ({})", n.role, n.type_name));
            }
        }
    });
    assert!(
        failures.is_empty(),
        "controls with no name (UI §5.5):\n{}",
        failures.join("\n")
    );
}

/// What Tab stops at: every control, and every selectable text (a read-only
/// text input: the panel "What mr printed", Send's Review, each one text
/// holding all its lines, walk1 I-1), which takes keyboard focus so its text
/// can be selected and copied.
fn stops(app: &AppWindow) -> Vec<Node> {
    common::dump(app)
        .into_iter()
        .filter(|n| {
            INTERACTIVE.contains(&n.role)
                || (n.role == AccessibleRole::Text && n.type_name == "TextInput")
        })
        .collect()
}

/// The stop inside the one visible focus ring.
fn focused(app: &AppWindow) -> Result<Node, String> {
    let rings = common::focus_rings(app);
    if rings.len() != 1 {
        return Err(format!("{} visible focus rings: {rings:?}", rings.len()));
    }
    let (x, y, w, h) = rings[0];
    let inside: Vec<Node> = stops(app)
        .into_iter()
        .filter(|n| {
            n.x >= x - 0.5 && n.y >= y - 0.5 && n.x + n.w <= x + w + 0.5 && n.y + n.h <= y + h + 0.5
        })
        .collect();
    // A ring 4 px outside its control: a block's ring can be taller than the
    // page that clips it, and then also enclose the action bar's buttons
    // below the page (walk-2 PR 2); the focused stop is the one the ring
    // sits 4 px around.
    let snug: Vec<&Node> = inside
        .iter()
        .filter(|n| {
            (n.x - (x + 4.0)).abs() < 1.0
                && (n.y - (y + 4.0)).abs() < 1.0
                && (n.w - (w - 8.0)).abs() < 1.0
                && (n.h - (h - 8.0)).abs() < 1.0
        })
        .collect();
    match (inside.as_slice(), snug.as_slice()) {
        ([one], _) => Ok(one.clone()),
        (_, [one]) => Ok((*one).clone()),
        _ => Err(format!(
            "the ring {:?} surrounds {} stops: {:?}",
            rings[0],
            inside.len(),
            inside.iter().map(|n| &n.label).collect::<Vec<_>>()
        )),
    }
}

fn key_of(n: &Node) -> String {
    format!("{:?} {:?} at ({}, {})", n.role, n.label, n.x, n.y)
}

#[test]
fn round_screens_keyboard() {
    let mut failures = Vec::new();
    tour(|name, app| {
        let all: BTreeSet<String> = stops(app).iter().map(key_of).collect();
        if name.contains("dialog") || name.contains("close question") {
            // A modal holds the keyboard (SL-E36): Tab goes round its own controls only, the
            // default button first, and never reaches the page under it.
            let first = match focused(app) {
                Ok(n) => key_of(&n),
                Err(e) => {
                    failures.push(format!("{name}: no default focus: {e}"));
                    return;
                }
            };
            let mut cycle = vec![first.clone()];
            for _ in 0..12 {
                common::tab(app.window());
                match focused(app) {
                    Ok(n) if key_of(&n) == first => break,
                    Ok(n) => cycle.push(key_of(&n)),
                    Err(e) => {
                        failures.push(format!("{name}: in the modal's cycle: {e}"));
                        return;
                    }
                }
            }
            if cycle.iter().any(|k| k.contains("Back to start")) || cycle.len() > 8 {
                failures.push(format!("{name}: Tab left the modal: {cycle:?}"));
            }
            return;
        }
        let mut order = Vec::new();
        for _ in 0..all.len() {
            common::tab(app.window());
            match focused(app) {
                Ok(n) => order.push(key_of(&n)),
                Err(e) => {
                    failures.push(format!("{name}: after Tab {}: {e}", order.len() + 1));
                    return;
                }
            }
        }
        let reached: BTreeSet<String> = order.iter().cloned().collect();
        if reached != all {
            failures.push(format!(
                "{name}: Tab did not reach every control once; missed {:?}, order {order:?}",
                all.difference(&reached).collect::<Vec<_>>()
            ));
            return;
        }
        common::tab(app.window());
        match focused(app) {
            Ok(n) if key_of(&n) == order[0] => {}
            other => failures.push(format!("{name}: the traversal does not wrap: {other:?}")),
        }
    });
    assert!(
        failures.is_empty(),
        "keyboard-only traversal with the focus ring visible (UI §5.5):\n{}",
        failures.join("\n")
    );
}

// ---- The round's entry points ------------------------------------------------

/// Labels of the stand-in shell (its sidebar and dashboard) and the stand-in
/// wizard, none of which a round screen shows (ruling PMD-6).
const STAND_IN: &[&str] = &[
    "Switch profile",
    "Overview",
    "Epochs",
    "Setups",
    "Plates & kits",
    "Signers",
    "Recovery manual",
    "New setup",
    "Report a lost or compromised Refugium computer",
];

/// Every control of the screen `build` draws that opens the Node screen:
/// each control is pressed in a window `build` draws afresh, so the screen's
/// own control that does it is found whatever its name (D23-8 STOP 1).
fn node_screen_openers(build: &dyn Fn() -> AppWindow) -> Vec<String> {
    let app = build();
    assert!(!node_screen_shown(&app), "the Node screen is already open");
    let controls: Vec<Node> = interactive(&app)
        .into_iter()
        .filter(|n| n.role != AccessibleRole::TextInput)
        .collect();
    drop(app);
    let mut found = Vec::new();
    for (i, c) in controls.iter().enumerate() {
        let app = build();
        let e = ElementHandle::find_by_accessible_label(&app, &c.label)
            .filter(|e| e.accessible_role() == Some(c.role))
            .nth(
                controls[..i]
                    .iter()
                    .filter(|d| d.label == c.label && d.role == c.role)
                    .count(),
            );
        let Some(e) = e else { continue };
        e.invoke_accessible_default_action();
        pump_for(Duration::from_millis(20));
        if node_screen_shown(&app) {
            found.push(c.label.clone());
        }
    }
    found
}

#[test]
fn round_entry_points() {
    // The start screen (PMD-6): the Signet band and four buttons, nothing
    // else to press.
    let sc = ScriptedCore::new();
    let app = app_with(&sc, &TestClock::default());
    assert!(
        has_label(&app, "Network: Signet"),
        "the Signet profile's band"
    );
    let labels: Vec<String> = interactive(&app).into_iter().map(|n| n.label).collect();
    assert_eq!(
        labels,
        [
            "Create a Refugium",
            "Open a Refugium from its plates",
            "Open saved work",
            "Connect to your node"
        ],
        "the start screen's controls"
    );
    for (button, want) in [
        ("Create a Refugium", Route::CreateSetup),
        ("Open a Refugium from its plates", Route::Restore),
        ("Connect to your node", Route::Node),
    ] {
        to_start(&app);
        by_label(&app, button).invoke_accessible_default_action();
        assert_eq!(route(&app), want, "{button}");
    }
    assert!(
        sc.events().is_empty(),
        "the start screen's buttons call Core"
    );

    // The stand-ins: no round screen shows them...
    let mut shown = Vec::new();
    tour(|name, app| {
        for n in interactive(app) {
            // The icon rail's "Signers" is the new shell's item (SP-3), not the
            // old sidebar's stand-in.
            if n.type_name != "RailItem" && STAND_IN.contains(&n.label.as_str()) {
                shown.push(format!("{name}: {:?}", n.label));
            }
        }
    });
    assert!(
        shown.is_empty(),
        "stand-in controls on round screens: {shown:?}"
    );
    // ...and the existing test hooks reach them.
    to_start(&app);
    app.invoke_open_profile(0);
    assert_eq!(route(&app), Route::Overview);
    assert!(by_role(&app, AccessibleRole::Button, "Switch profile").is_some());
    app.global::<ShellBridge>()
        .invoke_navigate(Route::CreateWizard);
    assert_eq!(route(&app), Route::CreateWizard, "the stand-in wizard");
    drop(app);

    // Balance is reached from Restore step 6: Continue at Watching opens it,
    // and it reads (moved here from D23-5's `watch_item8_watching`).
    let sc = ScriptedCore::new().synced(now());
    add_check(&sc);
    add_run_import(&sc);
    add_balance_read(&sc);
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    watching(&app);
    let before = sc.calls().len();
    let cont = by_role(&app, AccessibleRole::Button, "Open your Refugium").unwrap();
    assert_eq!(
        cont.accessible_enabled(),
        Some(true),
        "Continue at Watching"
    );
    balance(&app);
    assert_eq!(route(&app), Route::Dashboard);
    assert_eq!(
        sc.calls()[before..],
        [
            Method::GetBlockchainInfo,
            Method::GetWalletInfo,
            Method::ListUnspent,
            Method::GetBalances
        ],
        "opening Balance runs its read"
    );
    assert!(app.global::<BalanceBridge>().get_has_sums());
    drop(app);

    // The Node screen opens from each screen that needs the node while it is
    // not Synced (moved here from D23-2's `node_screen_only_when_defaults_fail`):
    // Create steps 3 and 4, Restore's Check, Balance, Receive and Send, the
    // node Not connected and Node not reachable.
    type Build = Box<dyn Fn() -> AppWindow>;
    let not_connected = |then: fn(&AppWindow)| -> Build {
        Box::new(move || {
            let app = app_with(&ScriptedCore::new(), &TestClock::default());
            then(&app);
            assert_eq!(state_name(&app), "Not connected");
            app
        })
    };
    let unreachable = |then: fn(&AppWindow)| -> Build {
        Box::new(move || {
            let sc = ScriptedCore::new();
            sc.cookie("__cookie__:aaaa");
            sc.fail(Method::GetNetworkInfo, Failure::NoReply);
            let app = app_with(&sc, &TestClock::default());
            start_up(&app);
            then(&app);
            assert_eq!(state_name(&app), "Node not reachable");
            app
        })
    };
    // Balance, Receive and Send lose the node there (row N6), after Watching.
    let lost = |then: fn(&ScriptedCore, &AppWindow)| -> Build {
        Box::new(move || {
            let sc = ScriptedCore::new().synced(now());
            add_check(&sc);
            add_run_import(&sc);
            let app = app_with(&sc, &TestClock::default());
            start_up(&app);
            watching(&app);
            then(&sc, &app);
            assert_eq!(state_name(&app), "Node not reachable");
            app
        })
    };
    fn create3(app: &AppWindow) {
        create_step3(app);
    }
    fn create4(app: &AppWindow) {
        create_step4(app);
    }
    fn restore_check(app: &AppWindow) {
        restore_step5(app);
    }
    fn hook(app: &AppWindow, r: Route) {
        let b = app.global::<BalanceBridge>();
        match r {
            Route::Dashboard => b.invoke_opened(),
            _ => b.invoke_send_opened(),
        }
        app.global::<ShellBridge>().invoke_navigate(r);
        pump_until(app, "the screen", idle);
    }
    let cases: Vec<(&str, Build)> = vec![
        ("Create step 3, Not connected", not_connected(create3)),
        ("Create step 4, Not connected", not_connected(create4)),
        (
            "Restore's Check, Not connected",
            not_connected(restore_check),
        ),
        (
            "Balance, Not connected (the navigate hook)",
            not_connected(|a| hook(a, Route::Dashboard)),
        ),
        (
            "Send, Not connected (the navigate hook)",
            not_connected(|a| hook(a, Route::RoundSend)),
        ),
        ("Create step 3, Node not reachable", unreachable(create3)),
        ("Create step 4, Node not reachable", unreachable(create4)),
        (
            "Restore's Check, Node not reachable",
            unreachable(restore_check),
        ),
        (
            "Balance, Node not reachable (its read gets no reply)",
            lost(|sc, a| {
                sc.fail(Method::GetBlockchainInfo, Failure::NoReply);
                balance(a);
            }),
        ),
        (
            "Receive, Node not reachable (its read gets no reply)",
            lost(|sc, a| {
                add_balance_read(sc);
                balance(a);
                sc.fail(Method::GetBlockchainInfo, Failure::NoReply);
                press(a, "Receive");
                pump_until(a, "Receive's read", idle);
            }),
        ),
        (
            "Send, Node not reachable (its Build gets no reply)",
            lost(|sc, a| {
                add_balance_read(sc);
                balance(a);
                send_filled(a);
                sc.fail(Method::GetBlockchainInfo, Failure::NoReply);
                press(a, "Build PSBT");
                pump_until(a, "the Build", idle);
                assert_eq!(route(a), Route::RoundSend);
            }),
        ),
    ];
    let mut missing = Vec::new();
    for (case, build) in &cases {
        if node_screen_openers(build.as_ref()).is_empty() {
            missing.push(*case);
        }
    }
    assert!(
        missing.is_empty(),
        "no control opens the Node screen from: {missing:#?}"
    );
}

// ---- STOP 1 (the D23-8 STOPs decision) ----------------

/// The Node screen's opener on the screens that need the node (STOP 1 (a),
/// PROVISIONAL): the start screen's label.
const OPENER: &str = "Connect to your node";
const CHECK_AGAIN_TEXT: &str = "Refugium Wallet needs this Refugium checked and watched again: press Check (Restore, step 5), then 'Watch this Refugium'.";

fn has_button(app: &AppWindow, label: &str) -> bool {
    by_role(app, AccessibleRole::Button, label).is_some()
}

fn strings(m: slint::ModelRc<slint::SharedString>) -> Vec<String> {
    use slint::Model;
    m.iter().map(|s| s.to_string()).collect()
}

/// The text the screen shows in place of its amounts, address or fields.
fn node_data_text(app: &AppWindow) -> Vec<String> {
    match route(app) {
        Route::Dashboard => strings(app.global::<BalanceBridge>().get_lines()),
        Route::RoundSend => strings(app.global::<SendBridge>().get_lines()),
        r => panic!("not a screen that shows node data: {r:?}"),
    }
}

/// A step on a window over a scripted Core.
type Then = fn(&ScriptedCore, &AppWindow);

/// A window at Watching over a synced scripted Core, then `then`.
fn watching_then(then: Then) -> (ScriptedCore, AppWindow) {
    let sc = ScriptedCore::new().synced(now());
    add_check(&sc);
    add_run_import(&sc);
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    watching(&app);
    then(&sc, &app);
    (sc, app)
}

fn lost_on_balance(sc: &ScriptedCore, a: &AppWindow) {
    sc.fail(Method::GetBlockchainInfo, Failure::NoReply);
    balance(a);
}

fn lost_on_send(sc: &ScriptedCore, a: &AppWindow) {
    add_balance_read(sc);
    balance(a);
    send_filled(a);
    sc.fail(Method::GetBlockchainInfo, Failure::NoReply);
    press(a, "Build PSBT");
    pump_until(a, "the Build", idle);
}

#[test]
fn stop_1_node_opener_only_while_not_synced() {
    // Synced: no opener on any screen that needs the node (§4.2.1 "while it
    // is not Synced").
    let mut shown = Vec::new();
    for (case, then) in [
        ("Create step 3", create_step3 as fn(&AppWindow)),
        ("Create step 4", create_step4),
    ] {
        let sc = ScriptedCore::new().synced(now());
        let app = app_with(&sc, &TestClock::default());
        start_up(&app);
        then(&app);
        assert_eq!(state_name(&app), "Synced", "{case}");
        if has_button(&app, OPENER) {
            shown.push(case);
        }
    }
    let synced_round: [(&str, Then); 3] = [
        ("Balance with amounts", |sc, a| {
            add_balance_read(sc);
            balance(a);
            assert!(a.global::<BalanceBridge>().get_has_sums());
        }),
        ("Receive at Address ready", |sc, a| {
            add_balance_read(sc);
            balance(a);
            add_receive_read(sc);
            press(a, "Receive");
            pump_until(a, "Receive's read", idle);
            assert!(!a.global::<BalanceBridge>().get_address().is_empty());
        }),
        ("Send with its fields", |sc, a| {
            add_balance_read(sc);
            balance(a);
            send_filled(a);
        }),
    ];
    for (case, then) in synced_round {
        let (_sc, app) = watching_then(then);
        assert_eq!(state_name(&app), "Synced", "{case}");
        if has_button(&app, OPENER) {
            shown.push(case);
        }
    }
    assert!(
        shown.is_empty(),
        "the Node screen's opener shows while Synced: {shown:?}"
    );

    // Not connected, Create step 4: the opener opens the Node screen with no
    // call, and Create keeps the holder's work.
    let sc = ScriptedCore::new();
    let app = app_with(&sc, &TestClock::default());
    create_step4(&app);
    assert_eq!(state_name(&app), "Not connected");
    let opener = by_role(&app, AccessibleRole::Button, OPENER).expect("the opener at step 4");
    assert_eq!(opener.accessible_enabled(), Some(true), "the opener");
    opener.invoke_accessible_default_action();
    assert_eq!(route(&app), Route::Node);
    assert!(node_screen_shown(&app));
    pump_for(Duration::from_millis(20));
    assert!(sc.events().is_empty(), "the opener calls Core");
    to_start(&app);
    // FIX file workflow D12: Create's work is held; it is reached by "Return to your work".
    by_label(&app, "Return to your work").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::CreateSetup);
    let b = app.global::<CreateBridge>();
    assert_eq!(b.get_step(), 4, "Create's step");
    let keys: Vec<String> = {
        use slint::Model;
        b.get_seats().iter().map(|s| s.key.to_string()).collect()
    };
    assert_eq!(keys, [REC0, REC1], "Create's key fields");
}

#[test]
fn stop_1_retry_beside_node_text() {
    // §4.2.1 Node not reachable: "in place of every amount and address on
    // every screen that shows node data, its text is …, with 'Retry'" (BOUND).
    for (case, then, at) in [
        ("Balance", lost_on_balance as Then, Route::Dashboard),
        ("Send", lost_on_send, Route::RoundSend),
    ] {
        let (sc, app) = watching_then(then);
        assert_eq!(route(&app), at, "{case}");
        assert_eq!(state_name(&app), "Node not reachable", "{case}");
        let text = app.global::<NodeBridge>().get_state_text().to_string();
        assert_eq!(node_data_text(&app), [text.as_str()], "{case}: the text");
        let retry = by_role(&app, AccessibleRole::Button, "Retry")
            .unwrap_or_else(|| panic!("{case}: no Retry beside {text:?}"));
        assert_eq!(retry.accessible_enabled(), Some(true), "{case}: Retry");
        // Retry runs a Connect with the Node screen's values (row N7) and the
        // screen stays; once Synced it shows the check-again text (row E25).
        let _ = sc.clone().synced(now());
        let before = sc.calls().len();
        retry.invoke_accessible_default_action();
        // "every Retry" is disabled while a job runs (§4.2.1 "One Core job
        // at a time"); the Connect's result arrives through the event loop.
        assert_eq!(
            retry.accessible_enabled(),
            Some(false),
            "{case}: Retry while its Connect runs"
        );
        pump_until(&app, "the Connect", idle);
        assert_eq!(
            sc.calls()[before..],
            [
                Method::GetNetworkInfo,
                Method::GetBlockchainInfo,
                Method::ListWallets
            ],
            "{case}: Retry runs a Connect"
        );
        assert_eq!(route(&app), at, "{case}: the screen stays");
        assert_eq!(state_name(&app), "Synced", "{case}");
        assert_eq!(
            node_data_text(&app),
            [CHECK_AGAIN_TEXT],
            "{case}: after Retry"
        );
        assert!(!has_button(&app, "Retry"), "{case}: Retry while Synced");
    }
}

#[test]
fn stop_1_retry_beside_check_state_text() {
    // STOP 1 (c), PROVISIONAL: a check state's text there has its Retry too.
    let (sc, app) = watching_then(lost_on_balance);
    sc.reply(
        Method::GetNetworkInfo,
        json!({ "version": 310_100, "subversion": "/Satoshi:31.1.0/" }),
    );
    sc.reply(Method::GetBlockchainInfo, bci(json!({ "chain": "test" })));
    press(&app, "Retry");
    pump_until(&app, "the Connect", idle);
    assert_eq!(state_name(&app), "Wrong network");
    assert_eq!(
        node_data_text(&app),
        ["This node is on test, not signet. Start it with -signet, then press Retry."]
    );
    let retry = by_role(&app, AccessibleRole::Button, "Retry").expect("Retry beside the text");
    assert_eq!(retry.accessible_enabled(), Some(true));
    assert!(has_button(&app, OPENER), "the opener beside it");
}

// ---- D23-8 whole-diff r1 I-1 -------------------------------------------------

/// Node not reachable's text with reason U2 at the default port (§4.2.1).
const NOT_REACHABLE_U2: &str = "Refugium Wallet cannot reach Bitcoin Core: no node answers at 127.0.0.1:38332. Start Bitcoin Core with -signet and -server, or correct the port. Press Retry when Bitcoin Core is running.";
/// A Connect's line (§4.2.1 "One Core job at a time").
const CONNECT_LINE: &str = "Refugium Wallet is connecting to Bitcoin Core.";

/// A step that opens a screen.
type Open = fn(&AppWindow);

/// The status bar on screen (`Footer`, ui/shell.slint): exactly one.
fn status_bar(app: &AppWindow) -> ElementHandle {
    let mut bars: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(app, "Footer").collect();
    assert_eq!(bars.len(), 1, "status bars on screen");
    bars.remove(0)
}

/// The status bar's texts, in tree order.
fn bar_texts(app: &AppWindow) -> Vec<String> {
    status_bar(app)
        .query_descendants()
        .match_accessible_role(AccessibleRole::Text)
        .find_all()
        .iter()
        .map(|e| e.accessible_label().unwrap_or_default().to_string())
        .collect()
}

/// The status bar's "Retry", if it shows one.
fn bar_retry(app: &AppWindow) -> Option<ElementHandle> {
    let mut found: Vec<ElementHandle> = status_bar(app)
        .query_descendants()
        .match_accessible_role(AccessibleRole::Button)
        .find_all()
        .into_iter()
        .filter(|e| e.accessible_label().as_deref() == Some("Retry"))
        .collect();
    assert!(
        found.len() <= 1,
        "{} Retry buttons on the status bar",
        found.len()
    );
    found.pop()
}

/// The status bar's texts and buttons that reach outside it (a wrapping text
/// measured short makes the bar clip its text or Retry).
fn bar_clipped(app: &AppWindow) -> Vec<String> {
    let bar = status_bar(app);
    let (p, s) = (bar.absolute_position(), bar.size());
    let mut out = Vec::new();
    for role in [AccessibleRole::Text, AccessibleRole::Button] {
        for e in bar
            .query_descendants()
            .match_accessible_role(role)
            .find_all()
        {
            let (q, t) = (e.absolute_position(), e.size());
            if q.y < p.y - 0.5 || q.y + t.height > p.y + s.height + 0.5 {
                out.push(format!(
                    "{:?} at y {}..{}, the bar {}..{}",
                    e.accessible_label().unwrap_or_default(),
                    q.y,
                    q.y + t.height,
                    p.y,
                    p.y + s.height
                ));
            }
        }
    }
    out
}

/// The status bar when any part of it lies outside the window (walk1 N-8:
/// a screen taller than the window pushed it off).
fn bar_outside_window(app: &AppWindow) -> Option<String> {
    let Some(bar) = ElementHandle::find_by_element_type_name(app, "Footer").next() else {
        return Some("no status bar in the window".into());
    };
    let (p, s) = (bar.absolute_position(), bar.size());
    let win = app.window().size().to_logical(app.window().scale_factor());
    (p.y < -0.5
        || p.y + s.height > win.height + 0.5
        || p.x < -0.5
        || p.x + s.width > win.width + 0.5)
        .then(|| {
            format!(
                "the status bar at ({}, {}) {}x{} is outside the {}x{} window",
                p.x, p.y, s.width, s.height, win.width, win.height
            )
        })
}

#[test]
fn fold_i1_status_bar_not_reachable_text_and_retry() {
    // §4.2.1 Node not reachable: "On the Node screen, on the status bar's
    // state, and in place of every amount and address on every screen that
    // shows node data, its text is …, with 'Retry'"; §12.1 row E18 "… on the
    // Node screen and on the status bar". Built in D23-8 at Brian's word
    // (2026-10-21, whole-diff r1 I-1). The other states that show Retry are
    // row fold_i1_status_bar_every_retry_state_text_and_retry (D23-8 fold
    // STOP 1, ruled B).

    // Not connected and Synced: the state's name only, no text and no Retry.
    let sc = ScriptedCore::new().synced(now());
    let app = app_with(&sc, &TestClock::default());
    for (case, name) in [
        ("before the start-up try", "Not connected"),
        ("Synced", "Synced"),
    ] {
        if name == "Synced" {
            start_up(&app);
        }
        assert_eq!(state_name(&app), name, "{case}");
        let texts = bar_texts(&app);
        assert!(
            texts.iter().any(|t| t == name),
            "{case}: the name in {texts:?}"
        );
        assert!(
            !texts
                .iter()
                .any(|t| t.starts_with("Refugium Wallet cannot reach")),
            "{case}: Node not reachable's text in {texts:?}"
        );
        assert!(bar_retry(&app).is_none(), "{case}: Retry on the status bar");
    }

    // Node not reachable (check 2, reason U2) at the start-up try: the Node
    // screen opens.
    let sc = failing(Method::GetNetworkInfo, Failure::NoReply);
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    assert_eq!(route(&app), Route::Node);
    assert_eq!(state_name(&app), "Node not reachable");
    let nb = app.global::<NodeBridge>();
    assert_eq!(nb.get_state_text().as_str(), NOT_REACHABLE_U2);

    // The Node screen and Restore step 1 (it opens at step 1 while not
    // Synced) show the Node form, with the text and Retry: the status bar
    // shows the state's name only (D24-E14, walk2 r1 I-2).
    let name_only: [(&str, Open, Route); 2] = [
        ("Node", |_| {}, Route::Node),
        (
            "Restore",
            |a| {
                to_start(a);
                by_label(a, "Open a Refugium from its plates").invoke_accessible_default_action();
            },
            Route::Restore,
        ),
    ];
    for (case, open, at) in name_only {
        open(&app);
        assert_eq!(route(&app), at, "{case}");
        let texts = bar_texts(&app);
        assert!(
            texts.iter().any(|t| t == "Node not reachable"),
            "{case}: the name in {texts:?}"
        );
        assert!(
            !texts.iter().any(|t| t == NOT_REACHABLE_U2),
            "{case}: the text in {texts:?}"
        );
        assert!(bar_retry(&app).is_none(), "{case}: Retry on the status bar");
        assert_eq!(
            bar_clipped(&app),
            Vec::<String>::new(),
            "{case}: the bar clips"
        );
    }
    // Every other screen with the status bar, the start screen and Create and
    // Restore's other steps among them (no node data there): the name, the
    // text once, and one Retry, enabled exactly as the Node screen's Connect.
    let screens: [(&str, Open, Route); 3] = [
        (
            "Restore step 2",
            |a| {
                to_start(a);
                by_label(a, "Open a Refugium from its plates").invoke_accessible_default_action();
                assert!(a.global::<RestoreBridge>().invoke_open_step(2));
            },
            Route::Restore,
        ),
        ("the start screen", to_start, Route::Start),
        ("Create step 4", create_step4, Route::CreateSetup),
    ];
    for (case, open, at) in screens {
        open(&app);
        assert_eq!(route(&app), at, "{case}");
        let texts = bar_texts(&app);
        assert!(
            texts.iter().any(|t| t == "Node not reachable"),
            "{case}: the name in {texts:?}"
        );
        assert_eq!(
            texts.iter().filter(|t| *t == NOT_REACHABLE_U2).count(),
            1,
            "{case}: the text in {texts:?}"
        );
        let retry = bar_retry(&app).unwrap_or_else(|| panic!("{case}: no Retry on the status bar"));
        assert_eq!(retry.accessible_enabled(), Some(true), "{case}: Retry");
        assert_eq!(
            bar_clipped(&app),
            Vec::<String>::new(),
            "{case}: the bar clips"
        );
        // The narrowest window (UI §6): the text wraps onto more lines. At
        // the AppWindow's minimum size the whole bar is in the window (walk1
        // N-8).
        app.window().set_size(slint::LogicalSize::new(MIN_W, MIN_H));
        pump_once();
        assert_eq!(
            bar_clipped(&app),
            Vec::<String>::new(),
            "{case}: the narrow bar clips"
        );
        assert_eq!(bar_outside_window(&app), None, "{case}: at {MIN_W}x{MIN_H}");
        app.window()
            .set_size(slint::LogicalSize::new(1440.0, 40000.0));
        // Port holds no port: disabled, as Connect and every Retry (D23-2
        // STOP 1, `NodeBridge.can-connect`).
        nb.invoke_edit_port("".into());
        assert!(!nb.get_can_connect(), "{case}");
        assert_eq!(
            bar_retry(&app).map(|r| r.accessible_enabled()),
            Some(Some(false)),
            "{case}: Retry with no port"
        );
        nb.invoke_edit_port("38332".into());
        assert!(nb.get_can_connect(), "{case}");
        assert_eq!(
            bar_retry(&app).map(|r| r.accessible_enabled()),
            Some(Some(true)),
            "{case}: Retry with the port back"
        );
    }

    // Retry from Create step 4: a Connect with the Node screen's values (row
    // N7), disabled with its line while it runs; Create stays open with
    // every input kept.
    let _ = sc.clone().synced(now());
    let before = sc.calls().len();
    let retry = bar_retry(&app).expect("Retry on Create step 4's status bar");
    retry.invoke_accessible_default_action();
    assert_eq!(
        bar_retry(&app).map(|r| r.accessible_enabled()),
        Some(Some(false)),
        "Retry while its Connect runs"
    );
    assert!(
        bar_texts(&app).iter().any(|t| t == CONNECT_LINE),
        "the running job's line beside Retry: {:?}",
        bar_texts(&app)
    );
    assert_eq!(bar_clipped(&app), Vec::<String>::new(), "the bar clips");
    pump_until(&app, "the Connect", idle);
    assert_eq!(
        sc.calls()[before..],
        [
            Method::GetNetworkInfo,
            Method::GetBlockchainInfo,
            Method::ListWallets
        ],
        "the status bar's Retry runs a Connect"
    );
    assert_eq!(route(&app), Route::CreateSetup, "the open screen");
    let b = app.global::<CreateBridge>();
    assert_eq!(b.get_step(), 4, "Create's step");
    let keys: Vec<String> = {
        use slint::Model;
        b.get_seats().iter().map(|s| s.key.to_string()).collect()
    };
    assert_eq!(keys, [REC0, REC1], "Create's key fields");
    let names: Vec<String> = {
        use slint::Model;
        b.get_rows().iter().map(|r| r.name.to_string()).collect()
    };
    assert_eq!(names, ["Ann", "Ben"], "Create's names");
    assert_eq!(state_name(&app), "Synced");
    assert!(
        bar_retry(&app).is_none(),
        "Retry on the status bar while Synced"
    );
    assert!(
        !bar_texts(&app).iter().any(|t| t == NOT_REACHABLE_U2),
        "Node not reachable's text while Synced"
    );

    // Balance, a screen that shows node data: the status bar's Retry beside
    // the screen's own; it keeps Balance open.
    let (sc, app) = watching_then(lost_on_balance);
    assert_eq!(route(&app), Route::Dashboard);
    assert_eq!(state_name(&app), "Node not reachable");
    assert_eq!(
        bar_texts(&app)
            .iter()
            .filter(|t| *t == NOT_REACHABLE_U2)
            .count(),
        1,
        "Balance: the text on the status bar"
    );
    let _ = sc.clone().synced(now());
    let before = sc.calls().len();
    bar_retry(&app)
        .expect("Balance: Retry on the status bar")
        .invoke_accessible_default_action();
    pump_until(&app, "the Connect", idle);
    assert_eq!(
        sc.calls()[before..],
        [
            Method::GetNetworkInfo,
            Method::GetBlockchainInfo,
            Method::ListWallets
        ],
        "Balance: the status bar's Retry runs a Connect"
    );
    assert_eq!(route(&app), Route::Dashboard, "Balance: the open screen");
    assert_eq!(
        node_data_text(&app),
        [CHECK_AGAIN_TEXT],
        "Balance: after Retry"
    );
}

#[test]
fn fold_i1_status_bar_every_retry_state_text_and_retry() {
    // D23-8 fold STOP 1, ruled B by Brian (2026-10-21): the status bar shows
    // the state's text and "Retry" in every state that shows Retry
    // (`NodeState::shows_retry`: every state but Synced and Not connected),
    // as §4.2.1 binds for Node not reachable. Node not reachable is row
    // fold_i1_status_bar_not_reachable_text_and_retry.

    // Wrong network (check 5): on the Node screen and on the start screen,
    // the name, the text once and one Retry; Retry runs a Connect and keeps
    // the open screen.
    let sc = ScriptedCore::new().synced_but(
        now(),
        Method::GetBlockchainInfo,
        bci(json!({ "chain": "test" })),
    );
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    assert_eq!(route(&app), Route::Node);
    assert_eq!(state_name(&app), "Wrong network");
    const WRONG_NETWORK: &str =
        "This node is on test, not signet. Start it with -signet, then press Retry.";
    assert_eq!(
        app.global::<NodeBridge>().get_state_text().as_str(),
        WRONG_NETWORK
    );
    // The Node screen: the state's name only (D24-E14).
    assert_eq!(route(&app), Route::Node);
    let texts = bar_texts(&app);
    assert!(
        texts.iter().any(|t| t == "Wrong network"),
        "Node: the name in {texts:?}"
    );
    assert!(
        !texts.iter().any(|t| t == WRONG_NETWORK),
        "Node: the text in {texts:?}"
    );
    assert!(bar_retry(&app).is_none(), "Node: Retry on the status bar");
    let screens: [(&str, Open, Route); 1] = [("the start screen", to_start, Route::Start)];
    for (case, open, at) in screens {
        open(&app);
        assert_eq!(route(&app), at, "{case}");
        let texts = bar_texts(&app);
        assert!(
            texts.iter().any(|t| t == "Wrong network"),
            "{case}: the name in {texts:?}"
        );
        assert_eq!(
            texts.iter().filter(|t| *t == WRONG_NETWORK).count(),
            1,
            "{case}: the text in {texts:?}"
        );
        let retry = bar_retry(&app).unwrap_or_else(|| panic!("{case}: no Retry on the status bar"));
        assert_eq!(retry.accessible_enabled(), Some(true), "{case}: Retry");
        assert_eq!(
            bar_clipped(&app),
            Vec::<String>::new(),
            "{case}: the bar clips"
        );
    }
    sc.clear();
    let _ = sc.clone().synced(now());
    let before = sc.calls().len();
    bar_retry(&app)
        .expect("Retry on the start screen's status bar")
        .invoke_accessible_default_action();
    pump_until(&app, "the Connect", idle);
    assert_eq!(
        sc.calls()[before..],
        [
            Method::GetNetworkInfo,
            Method::GetBlockchainInfo,
            Method::ListWallets
        ],
        "the status bar's Retry runs a Connect"
    );
    assert_eq!(route(&app), Route::Start, "the open screen");
    assert_eq!(state_name(&app), "Synced");
    assert!(
        bar_retry(&app).is_none(),
        "Retry on the status bar while Synced"
    );
    assert!(
        !bar_texts(&app).iter().any(|t| t == WRONG_NETWORK),
        "Wrong network's text while Synced"
    );

    // Every other state that shows Retry: the name, the text once and one
    // Retry, unclipped at the widest and the narrowest window (UI §6).
    // Pruned's text is longer than Node not reachable's U2 and holds a line
    // break; Node error's detail is Core's message, of any length.
    let long = "x ".repeat(200);
    let old = ScriptedCore::new();
    old.cookie("__cookie__:aaaa");
    old.reply(Method::GetNetworkInfo, json!({ "version": 250_200 }));
    let states: Vec<(&str, ScriptedCore)> = vec![
        ("Node too old", old),
        (
            "Syncing",
            ScriptedCore::new().synced_but(
                now(),
                Method::GetBlockchainInfo,
                bci(json!({ "blocks": 10, "headers": 20 })),
            ),
        ),
        (
            "Tip old",
            ScriptedCore::new().synced_but(
                now(),
                Method::GetBlockchainInfo,
                bci(json!({ "time": now() - 7201 })),
            ),
        ),
        (
            "Wallets disabled",
            ScriptedCore::new().synced_failing(
                now(),
                Method::ListWallets,
                Failure::Rpc {
                    code: -32601,
                    message: "Method not found".into(),
                },
            ),
        ),
        (
            "Pruned",
            ScriptedCore::new().synced_but(
                now(),
                Method::GetBlockchainInfo,
                bci(json!({ "pruned": true })),
            ),
        ),
        (
            "Node error",
            ScriptedCore::new().synced_failing(
                now(),
                Method::ListWallets,
                Failure::Rpc {
                    code: -1,
                    message: long.trim_end().into(),
                },
            ),
        ),
    ];
    for (name, sc) in states {
        let app = app_with(&sc, &TestClock::default());
        start_up(&app);
        assert_eq!(state_name(&app), name);
        let text = app.global::<NodeBridge>().get_state_text().to_string();
        assert!(!text.is_empty(), "{name}: no text");
        // The start-up try opened the Node screen: the name only (D24-E14).
        assert_eq!(route(&app), Route::Node, "{name}");
        let texts = bar_texts(&app);
        assert!(
            texts.iter().any(|t| t == name),
            "{name} on the Node screen: the name in {texts:?}"
        );
        assert!(
            !texts.contains(&text),
            "{name} on the Node screen: the text in {texts:?}"
        );
        assert!(
            bar_retry(&app).is_none(),
            "{name}: Retry on the Node screen's bar"
        );
        to_start(&app);
        // The widest window, and the AppWindow's minimum size, where the
        // whole bar must be in the window (walk1 N-8).
        for (width, height) in [(1440.0, 40000.0), (MIN_W, MIN_H)] {
            app.window()
                .set_size(slint::LogicalSize::new(width, height));
            pump_once();
            assert_eq!(bar_outside_window(&app), None, "{name} at {width}x{height}");
            let texts = bar_texts(&app);
            assert!(
                texts.iter().any(|t| t == name),
                "{name} at {width}: the name in {texts:?}"
            );
            assert_eq!(
                texts.iter().filter(|t| **t == text).count(),
                1,
                "{name} at {width}: the text in {texts:?}"
            );
            let retry = bar_retry(&app)
                .unwrap_or_else(|| panic!("{name} at {width}: no Retry on the status bar"));
            assert_eq!(
                retry.accessible_enabled(),
                Some(true),
                "{name} at {width}: Retry"
            );
            assert_eq!(
                bar_clipped(&app),
                Vec::<String>::new(),
                "{name} at {width}: the bar clips"
            );
        }
    }
}

/// D24-E14 (walk2 r1 I-2): the status bar shows the state's name only on the
/// Node screen and Restore step 1, which show the Node form; elsewhere every
/// state that shows Retry shows its text and Retry there.
#[test]
fn status_bar_name_only_on_node_form() {
    let tagline = refugium_view::texts::FOOTER_TAGLINE;
    let name_only = |app: &AppWindow, name: &str, case: &str| {
        assert_eq!(
            bar_texts(app),
            // The band "Signet" is spoken "Network: Signet".
            [name, "Network: Signet", tagline],
            "{case}: the status bar's texts"
        );
        assert!(bar_retry(app).is_none(), "{case}: Retry on the status bar");
    };
    let with_text = |app: &AppWindow, name: &str, case: &str| {
        let text = app.global::<NodeBridge>().get_state_text().to_string();
        let texts = bar_texts(app);
        assert!(
            texts.iter().any(|t| t == name),
            "{case}: the name in {texts:?}"
        );
        assert_eq!(
            texts.iter().filter(|t| **t == text).count(),
            1,
            "{case}: the text once in {texts:?}"
        );
        assert!(
            bar_retry(app).is_some(),
            "{case}: no Retry on the status bar"
        );
    };
    let restore_step = |app: &AppWindow, step: i32| {
        to_start(app);
        by_label(app, "Open a Refugium from its plates").invoke_accessible_default_action();
        let b = app.global::<RestoreBridge>();
        if b.get_step() != step {
            assert!(b.invoke_open_step(step));
        }
        assert_eq!(b.get_step(), step);
    };
    let wrong = || {
        ScriptedCore::new().synced_but(
            now(),
            Method::GetBlockchainInfo,
            bci(json!({ "chain": "test" })),
        )
    };
    for (name, sc) in [
        (
            "Node not reachable",
            failing(Method::GetNetworkInfo, Failure::NoReply),
        ),
        ("Wrong network", wrong()),
    ] {
        let app = app_with(&sc, &TestClock::default());
        start_up(&app);
        assert_eq!(state_name(&app), name);
        assert_eq!(route(&app), Route::Node);
        name_only(&app, name, &format!("{name}, the Node screen"));
        restore_step(&app, 1);
        name_only(&app, name, &format!("{name}, Restore step 1"));
        restore_step(&app, 2);
        with_text(&app, name, &format!("{name}, Restore step 2"));
        to_start(&app);
        with_text(&app, name, &format!("{name}, the start screen"));
        create_step4(&app);
        with_text(&app, name, &format!("{name}, Create step 4"));
    }
    // Balance: the node lost (U2), then a Retry giving Wrong network.
    let (sc, app) = watching_then(lost_on_balance);
    assert_eq!(route(&app), Route::Dashboard);
    with_text(&app, "Node not reachable", "Node not reachable, Balance");
    let _ = sc.clone().synced_but(
        now(),
        Method::GetBlockchainInfo,
        bci(json!({ "chain": "test" })),
    );
    bar_retry(&app).unwrap().invoke_accessible_default_action();
    pump_until(&app, "the Connect", idle);
    assert_eq!(state_name(&app), "Wrong network");
    assert_eq!(route(&app), Route::Dashboard);
    with_text(&app, "Wrong network", "Wrong network, Balance");
    // Synced and Not connected: the name only everywhere, each on a new
    // window (Create keeps its entries through Back to start).
    for name in ["Not connected", "Synced"] {
        let sc = ScriptedCore::new().synced(now());
        let app = app_with(&sc, &TestClock::default());
        if name == "Synced" {
            start_up(&app);
        }
        assert_eq!(state_name(&app), name);
        to_start(&app);
        name_only(&app, name, &format!("{name}, the start screen"));
        open_node_screen(&app);
        name_only(&app, name, &format!("{name}, the Node screen"));
        to_start(&app);
        by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
        name_only(&app, name, &format!("{name}, Restore"));
        create_step4(&app);
        name_only(&app, name, &format!("{name}, Create step 4"));
    }
}

// ---- Walk-2 PR 1: Continue to <place> (D24-E16, D24-E32 (1), (2)) -----------

/// The Node form's Connect (or Retry), with `then` scripted after a Synced
/// Connect, run to its end.
fn connect_synced(app: &AppWindow, sc: &ScriptedCore, button: &str, then: fn(&ScriptedCore)) {
    sc.clear();
    let _ = sc.clone().synced(now());
    then(sc);
    let b = by_role(app, AccessibleRole::Button, button)
        .unwrap_or_else(|| panic!("no {button} on the Node screen"));
    b.invoke_accessible_default_action();
    pump_until(app, "the Connect", idle);
    assert_eq!(state_name(app), "Synced");
    assert_eq!(route(app), Route::Node);
}

/// The one focus ring is on the button `label`.
fn focus_on(app: &AppWindow, label: &str, case: &str) {
    let f = focused(app).unwrap_or_else(|e| panic!("{case}: {e}"));
    assert_eq!(
        (f.role, f.label.as_str()),
        (AccessibleRole::Button, label),
        "{case}: the focus"
    );
}

fn nothing(_: &ScriptedCore) {}

#[test]
fn continue_after_synced_connect() {
    // Create step 3, both keys typed.
    let sc = ScriptedCore::new();
    let app = app_with(&sc, &TestClock::default());
    create_step3(&app);
    let b = app.global::<CreateBridge>();
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    press(&app, "Connect to your node");
    assert_eq!(route(&app), Route::Node);
    connect_synced(&app, &sc, "Connect", nothing);
    focus_on(&app, "Continue to Create a Refugium", "Create step 3");
    let calls = sc.calls().len();
    press(&app, "Continue to Create a Refugium");
    pump_until(&app, "Create step 3", idle);
    assert_eq!(route(&app), Route::CreateSetup);
    assert_eq!(b.get_step(), 3, "Create's step");
    let keys: Vec<String> = {
        use slint::Model;
        b.get_seats().iter().map(|s| s.key.to_string()).collect()
    };
    assert_eq!(keys, [REC0, REC1], "Create's key fields");
    let names: Vec<String> = {
        use slint::Model;
        b.get_rows().iter().map(|r| r.name.to_string()).collect()
    };
    assert_eq!(names, ["Ann", "Ben"], "Create's names");
    assert_eq!(sc.calls().len(), calls, "no Core call by the press");
    drop(app);

    // Create step 3 again, the start-up try held: the try ends on the open
    // Node screen, which keeps its place (D24-E32 (1)).
    let sc = ScriptedCore::new();
    let app = app_with(&sc, &TestClock::default());
    create_step3(&app);
    let go = sc.hold();
    sc.cookie("__cookie__:aaaa");
    sc.fail(Method::GetNetworkInfo, Failure::NoReply);
    shell::start_up_connect(&app);
    press(&app, "Connect to your node");
    assert_eq!(route(&app), Route::Node);
    go.send(()).unwrap();
    pump_until(&app, "the start-up try", idle);
    assert_eq!(state_name(&app), "Node not reachable");
    assert_eq!(route(&app), Route::Node);
    connect_synced(&app, &sc, "Retry", nothing);
    focus_on(
        &app,
        "Continue to Create a Refugium",
        "Create, the try ended on Node",
    );
    drop(app);

    // Balance after the node was lost (a read's reply, §12.1 row E18): the
    // Retry's Connect cleared the kept results (row E25), so Continue opens
    // Balance with no Core call and the check-again text (STOP 1 ruling).
    let (sc, app) = watching_then(lost_on_balance);
    press(&app, "Connect to your node");
    connect_synced(&app, &sc, "Retry", nothing);
    focus_on(&app, "Continue to Dashboard", "Balance");
    let before = sc.calls().len();
    press(&app, "Continue to Dashboard");
    assert_eq!(route(&app), Route::Dashboard);
    pump_for(Duration::from_millis(200));
    assert_eq!(sc.calls().len(), before, "Balance: no Core call");
    assert_eq!(node_data_text(&app), [CHECK_AGAIN_TEXT], "Balance");
    drop(app);

    // Send alike, with no call.
    let (sc, app) = watching_then(lost_on_send);
    assert_eq!(route(&app), Route::RoundSend);
    press(&app, "Connect to your node");
    connect_synced(&app, &sc, "Retry", nothing);
    focus_on(&app, "Continue to Send", "Send");
    let before = sc.calls().len();
    press(&app, "Continue to Send");
    assert_eq!(route(&app), Route::RoundSend);
    pump_for(Duration::from_millis(200));
    assert_eq!(sc.calls().len(), before, "Send: no call");
    drop(app);

    // The start screen.
    let sc = ScriptedCore::new();
    let app = app_with(&sc, &TestClock::default());
    open_node_screen(&app);
    connect_synced(&app, &sc, "Connect", nothing);
    focus_on(&app, "Continue to the start screen", "the start screen");
    press(&app, "Continue to the start screen");
    assert_eq!(route(&app), Route::Start);
    drop(app);

    // Restore: step 1 while Not connected, the card typed at step 2, step 3;
    // the start-up try, held, ends Node not reachable and opens the Node
    // screen; Continue goes back to step 3 with the card kept.
    let sc = ScriptedCore::new();
    let app = app_with(&sc, &TestClock::default());
    to_start(&app);
    by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
    let r = app.global::<RestoreBridge>();
    assert_eq!((route(&app), r.get_step()), (Route::Restore, 1));
    press(&app, "Continue");
    assert_eq!(r.get_step(), 2);
    r.invoke_edit_card(CARD.into());
    press(&app, "Continue");
    assert_eq!(r.get_step(), 3);
    let go = sc.hold();
    sc.cookie("__cookie__:aaaa");
    sc.fail(Method::GetNetworkInfo, Failure::NoReply);
    shell::start_up_connect(&app);
    go.send(()).unwrap();
    pump_until(&app, "the start-up try", idle);
    assert_eq!(state_name(&app), "Node not reachable");
    assert_eq!(route(&app), Route::Node);
    connect_synced(&app, &sc, "Retry", nothing);
    focus_on(
        &app,
        "Continue to Open a Refugium from its plates",
        "Restore step 3",
    );
    press(&app, "Continue to Open a Refugium from its plates");
    assert_eq!(route(&app), Route::Restore);
    assert_eq!(r.get_step(), 3, "Restore's step");
    assert_eq!(r.get_card_text().as_str(), CARD, "the card kept");
}

#[test]
fn synced_after_leaving_node_moves_no_focus() {
    // The holder leaves the Node screen while the Connect runs.
    let sc = ScriptedCore::new();
    let app = app_with(&sc, &TestClock::default());
    open_node_screen(&app);
    let go = sc.hold();
    let _ = sc.clone().synced(now());
    press(&app, "Connect");
    by_label(&app, "Back to start").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::Start);
    let nb = app.global::<NodeBridge>();
    let serial = nb.get_focus_continue();
    let before = format!("{:?}", focused(&app).map(|n| key_of(&n)));
    go.send(()).unwrap();
    pump_until(&app, "the Connect", idle);
    assert_eq!(state_name(&app), "Synced");
    assert_eq!(nb.get_focus_continue(), serial, "focus-continue unchanged");
    assert_eq!(
        format!("{:?}", focused(&app).map(|n| key_of(&n))),
        before,
        "the focus unchanged"
    );
    assert_eq!(route(&app), Route::Start);
    drop(app);

    // The Node screen shown at the release.
    let sc = ScriptedCore::new();
    let app = app_with(&sc, &TestClock::default());
    open_node_screen(&app);
    let go = sc.hold();
    let _ = sc.clone().synced(now());
    press(&app, "Connect");
    let nb = app.global::<NodeBridge>();
    let serial = nb.get_focus_continue();
    go.send(()).unwrap();
    pump_until(&app, "the Connect", idle);
    assert_ne!(nb.get_focus_continue(), serial, "focus-continue changed");
    focus_on(&app, "Continue to the start screen", "shown at the release");
}

// ---- Walk-2 PR 1: selectable blocks (D24-E30) -------------------------------

/// The status bar's read-only text inputs (its selectable blocks).
fn bar_blocks(app: &AppWindow) -> Vec<ElementHandle> {
    status_bar(app)
        .query_descendants()
        .match_predicate(|e| {
            e.type_name().as_deref() == Some("TextInput") && e.accessible_read_only() == Some(true)
        })
        .find_all()
}

#[test]
fn status_bar_state_text_block() {
    // Node not reachable on Create step 2 (STOP 2 ruling: its page scrolls at
    // 1440 x 560).
    let sc = failing(Method::GetNetworkInfo, Failure::NoReply);
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    create_steps_1_and_2(&app);
    assert_eq!(app.global::<CreateBridge>().get_step(), 2);
    assert_eq!(state_name(&app), "Node not reachable");
    let blocks = bar_blocks(&app);
    let values: Vec<String> = blocks
        .iter()
        .map(|e| e.accessible_value().unwrap_or_default().to_string())
        .collect();
    assert_eq!(values, [NOT_REACHABLE_U2], "one block, the state's text");
    let name: Vec<ElementHandle> = status_bar(&app)
        .query_descendants()
        .match_predicate(|e| e.accessible_label().as_deref() == Some("Node not reachable"))
        .find_all();
    assert_eq!(name.len(), 1, "the state's name once");
    assert_eq!(
        name[0].type_name().as_deref(),
        Some("Text"),
        "the name a plain Text"
    );
    // At 1440 x 560 the page, at its top, can scroll.
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 560.0));
    pump_once();
    let page = ElementHandle::find_by_element_type_name(&app, "RoundPage")
        .next()
        .expect("the round page");
    let marker = page
        .query_descendants()
        .match_predicate(|e| e.accessible_label().as_deref() == Some("Who holds each seat?"))
        .find_first()
        .expect("the step's page title in the page");
    let (page_h, top) = (page.size().height, marker.absolute_position().y);
    let over = slint::LogicalPosition::new(
        page.absolute_position().x + 40.0,
        page.absolute_position().y + page_h / 2.0,
    );
    let wheel = |dy: f32| {
        app.window().dispatch_event(WindowEvent::PointerScrolled {
            position: over,
            delta_x: 0.0,
            delta_y: dy,
        });
        pump_once();
    };
    wheel(-200.0);
    assert!(
        marker.absolute_position().y < top - 0.5,
        "the page's content is not taller than the page ({page_h} px)"
    );
    wheel(400.0);
    assert_eq!(marker.absolute_position().y, top, "the page at its top");
    // With nothing focused, Shift+Tab: the bar's Retry, then its block; the
    // page stays at its top after each (D24-E32 (5)).
    common::press(app.window(), slint::platform::Key::Backtab);
    pump_once();
    let f = focused(&app).expect("the first Shift+Tab focuses");
    assert_eq!(
        (f.type_name.as_str(), f.label.as_str()),
        ("IceButton", "Retry"),
        "first Shift+Tab"
    );
    assert_eq!(
        marker.absolute_position().y,
        top,
        "after the first Shift+Tab"
    );
    common::press(app.window(), slint::platform::Key::Backtab);
    pump_once();
    let f = focused(&app).expect("the second Shift+Tab focuses");
    assert_eq!(
        (f.type_name.as_str(), f.value.as_str()),
        ("TextInput", NOT_REACHABLE_U2),
        "the second Shift+Tab: the bar's block"
    );
    assert_eq!(
        marker.absolute_position().y,
        top,
        "focusing the bar's block scrolled the page"
    );
}

/// The element `id := Type { … }` in `text`: its type and its own property
/// lines (depth 1).
fn element_at(text: &str, id: &str) -> Option<(String, Vec<(String, String)>)> {
    let pat = format!("{id} := ");
    let start = text.find(&pat)? + pat.len();
    let rest = &text[start..];
    let ty: String = rest
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let open = rest.find('{')?;
    let mut depth = 0usize;
    let mut props = Vec::new();
    let mut line = String::new();
    for ch in rest[open..].chars() {
        match ch {
            '{' => {
                depth += 1;
                line.clear();
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
                line.clear();
            }
            ';' if depth == 1 => {
                if let Some((k, v)) = line.trim().split_once(':') {
                    props.push((k.trim().to_owned(), v.trim().to_owned()));
                }
                line.clear();
            }
            '\n' if depth == 1 && line.trim().starts_with("//") => line.clear(),
            c if depth == 1 => line.push(c),
            _ => {}
        }
    }
    Some((ty, props))
}

/// A block's look: (block, file under ui/, element id, type, font-family,
/// font-size, colour, icon, icon colour); "" where the type has none.
type Look = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);

const WARNING: &str = "\"M12 3 L22 20 H2 Z M12 9.5 V14 M12 16.8 V17.2\"";

/// The inventory's looks (plan "Selectable text inventory"; D24-E32 (4),
/// (19)): S5a's blocks, the Node form's and the status bar's, and the
/// list's heading (a Text, not a block).
const LOOKS_S5A: &[Look] = &[
    (
        "node-address",
        "round/node.slint",
        "value-block",
        "SelectableText",
        "Theme.mono",
        "Theme.body-size",
        "Theme.text",
        "",
        "",
    ),
    (
        "node-signin",
        "round/node.slint",
        "signin-value",
        "SelectableText",
        "Theme.body",
        "Theme.body-size",
        "Theme.text",
        "",
        "",
    ),
    (
        "node-network",
        "round/node.slint",
        "node-network",
        "SelectableText",
        "Theme.body",
        "Theme.body-min",
        "Theme.text-muted",
        "",
        "",
    ),
    (
        "node-first-run",
        "round/node.slint",
        "node-first-run",
        "SelectableText",
        "Theme.body",
        "Theme.body-size",
        "Theme.text",
        "",
        "",
    ),
    (
        "node-port-refusal",
        "round/node.slint",
        "node-port-refusal",
        "SelectableText",
        "Theme.body",
        "Theme.body-min",
        "Theme.text-muted",
        "",
        "",
    ),
    (
        "node-remembered-path",
        "round/node.slint",
        "node-remembered-path",
        "SelectableText",
        "Theme.mono",
        "Theme.body-min",
        "Theme.text",
        "",
        "",
    ),
    (
        "node-challenge",
        "round/node.slint",
        "node-challenge",
        "SelectableText",
        "Theme.body",
        "Theme.body-min",
        "Theme.text-muted",
        "",
        "",
    ),
    (
        "node-state",
        "round/node.slint",
        "node-state",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-size",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "node-connected",
        "round/node.slint",
        "node-connected",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-size",
        "Theme.text",
        "\"M5 12l5 5 9-10\"",
        "Theme.ice",
    ),
    (
        "bar-state",
        "shell.slint",
        "bar-state",
        "SelectableText",
        "Theme.body",
        "Theme.body-min",
        "Theme.text",
        "",
        "",
    ),
    (
        "node-remembered-heading",
        "round/node.slint",
        "node-remembered-heading",
        "Text",
        "Theme.body",
        "Theme.body-min",
        "Theme.text-muted",
        "",
        "",
    ),
];

/// The look an element at `id` gives: its own lines over its type's
/// defaults (`SelectableText`: Plex Mono, `body-min`, `text`;
/// `SelectableNotice`: Plex Sans, `body-min`, amber, the warning icon in
/// amber).
fn look_of(file: &str, id: &str) -> Result<[String; 6], String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("ui").join(file);
    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let (ty, props) = element_at(&text, id).ok_or_else(|| format!("no `{id} := ` in {file}"))?;
    let (mut family, mut size, mut color, mut icon, mut icon_color) = match ty.as_str() {
        "SelectableText" => ("Theme.mono", "Theme.body-min", "Theme.text", "", ""),
        "SelectableNotice" => (
            "Theme.body",
            "Theme.body-min",
            "Theme.amber",
            WARNING,
            "Theme.amber",
        ),
        _ => ("", "", "", "", ""),
    };
    for (k, v) in &props {
        match k.as_str() {
            "font-family" => family = v,
            "font-size" => size = v,
            "color" => color = v,
            "icon" => icon = v,
            "icon-color" => icon_color = v,
            _ => {}
        }
    }
    Ok([
        ty.clone(),
        family.into(),
        size.into(),
        color.into(),
        icon.into(),
        icon_color.into(),
    ])
}

fn check_looks(looks: &[Look]) {
    let mut failures = Vec::new();
    for (block, file, id, ty, family, size, color, icon, icon_color) in looks {
        let want = [*ty, *family, *size, *color, *icon, *icon_color].map(str::to_owned);
        match look_of(file, id) {
            Ok(got) if got == want => {}
            Ok(got) => failures.push(format!("{block} ({file} {id}): {got:?}, not {want:?}")),
            Err(e) => failures.push(format!("{block}: {e}")),
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn round_blocks_keep_their_look() {
    check_looks(LOOKS_S5A);
    check_looks(LOOKS_S5B);
}

/// A panel's blocks: each top line (an amber notice) and, with lines, its
/// lines' one block (the copy text).
fn panel_blocks(v: &mr_gui::ui::PanelView, out: &mut Vec<(&'static str, String)>) {
    use slint::Model;
    for t in v.top.iter() {
        out.push(("panel-top", t.to_string()));
    }
    if v.lines.row_count() > 0 {
        out.push(("panel-lines", v.copy_text.to_string()));
    }
}

fn each(
    m: slint::ModelRc<slint::SharedString>,
    name: &'static str,
    out: &mut Vec<(&'static str, String)>,
) {
    use slint::Model;
    for t in m.iter() {
        out.push((name, t.to_string()));
    }
}

fn some(name: &'static str, t: slint::SharedString, out: &mut Vec<(&'static str, String)>) {
    if !t.is_empty() {
        out.push((name, t.to_string()));
    }
}

/// The amber first line and the other lines' one block (R-4).
fn amber_and_rest(
    lines: slint::ModelRc<slint::SharedString>,
    amber: bool,
    out: &mut Vec<(&'static str, String)>,
) {
    let v = strings(lines);
    let skip = usize::from(amber && !v.is_empty());
    if skip == 1 {
        out.push(("lines-amber", v[0].clone()));
    }
    let rest = v[skip..].join("\n");
    if !rest.is_empty() {
        out.push(("lines-body", rest));
    }
}

/// The inventory's S rows that show on this window, by block name, each
/// with the text its screen's bridge holds (plan "Selectable text
/// inventory"; D24-E32 (7) to (18)).
fn expected_blocks(app: &AppWindow) -> Vec<(&'static str, String)> {
    use slint::Model;
    let mut out = Vec::new();
    let nb = app.global::<NodeBridge>();
    let r = app.global::<RestoreBridge>();
    let node_form =
        route(app) == Route::Node || (route(app) == Route::Restore && r.get_step() == 1);
    // The status bar's block: every state that shows Retry, but on the
    // Node form (D24-E14).
    if nb.get_show_retry() && !node_form {
        out.push(("bar-state", nb.get_state_text().to_string()));
    }
    if node_form {
        out.push(("node-address", "127.0.0.1".into()));
        out.push(("node-signin", "Cookie file".into()));
        out.push(("node-network", "Network: signet".into()));
        some("node-first-run", nb.get_first_run_line(), &mut out);
        some("node-port-refusal", nb.get_port_refusal(), &mut out);
        each(nb.get_remembered(), "node-remembered-path", &mut out);
        some("node-state", nb.get_state_text(), &mut out);
        some("node-connected", nb.get_connected_line(), &mut out);
        if nb.get_details_open() {
            some("node-challenge", nb.get_challenge(), &mut out);
        }
    }
    match route(app) {
        Route::CreateSetup => {
            let c = app.global::<CreateBridge>();
            match c.get_step() {
                2 => {
                    some("create-cleared-notice", c.get_cleared_notice(), &mut out);
                    for r in c.get_rows().iter() {
                        each(r.card_notices, "create-gate-notice", &mut out);
                        for s in r.sets.iter() {
                            each(s.notices, "create-gate-notice", &mut out);
                        }
                    }
                    for s in c.get_seats().iter() {
                        some("create-gate-notice", s.seat_notice, &mut out);
                    }
                }
                3 => {
                    if c.get_path_state() == 2 {
                        each(c.get_path_lead(), "create-path-lead", &mut out);
                    }
                    // D24-E35 (a): the warning lines above step 3's "Show
                    // details", open or closed (places 1 and 2).
                    if c.get_path_state() == 1 || c.get_path_state() == 2 {
                        for w in c.get_path_warnings().iter() {
                            out.push(("create-path-warning", w.text.to_string()));
                        }
                    }
                    // Walk-2 PR 3 [D24-E20]: the path call's panel, in
                    // state 1 as in state 2, under step 3's "Show details".
                    if (c.get_path_state() == 1 || c.get_path_state() == 2)
                        && c.get_step3_details_open()
                    {
                        panel_blocks(&c.get_path_panel(), &mut out);
                    }
                    for s in c.get_seats().iter() {
                        some("create-seat-path", s.path.clone(), &mut out);
                        some("create-key-refusal", s.key_refusal, &mut out);
                        some("create-key-cleared", s.key_cleared, &mut out);
                    }
                }
                4 => {
                    some("create-job-text", c.get_job_text(), &mut out);
                    some("create-guided-consent", c.get_guided_consent(), &mut out);
                    // Walk-2 PR 3 [D24-E26, D24-E27]: the leads, the Minted
                    // section's blocks, and each panel's while its own "Show
                    // details" is open (R-5).
                    if c.get_has_shown() {
                        some("create-mint-lead", c.get_mint_lead(), &mut out);
                        each(c.get_shown_lead(), "create-shown-lead", &mut out);
                        // D24-E35 (a), places 3 and 4.
                        for w in c.get_shown_warnings().iter() {
                            out.push(("create-shown-warning", w.text.to_string()));
                        }
                        if c.get_result_details_open() {
                            panel_blocks(&c.get_shown_panel(), &mut out);
                        }
                    }
                    if c.get_minted() {
                        out.push(("create-set-line", c.get_set_line().to_string()));
                        out.push(("create-set-id", c.get_set_id().to_string()));
                        out.push(("create-digest", c.get_digest().to_string()));
                        let card = strings(c.get_card()).join("\n");
                        if !card.is_empty() {
                            out.push(("create-card", card));
                        }
                        out.push(("create-who-can-spend", c.get_who_can_spend().to_string()));
                        each(c.get_todos(), "create-todo", &mut out);
                        for w in c.get_warnings().iter() {
                            out.push(("create-warning", w.text.to_string()));
                        }
                        some("create-saved-to", c.get_saved_to(), &mut out);
                        if c.get_minted_details_open() {
                            panel_blocks(&c.get_minted_panel(), &mut out);
                        }
                    }
                    if c.get_has_refused() {
                        some(
                            "create-refused-mint-lead",
                            c.get_refused_mint_lead(),
                            &mut out,
                        );
                        each(c.get_refused_lead(), "create-refused-lead", &mut out);
                        // D24-E35 (a), place 5.
                        for w in c.get_refused_warnings().iter() {
                            out.push(("create-refused-warning", w.text.to_string()));
                        }
                        if c.get_refused_details_open() {
                            panel_blocks(&c.get_refused_panel(), &mut out);
                        }
                    }
                }
                5 => {
                    // Walk-2 PR 3 [D24-E28]: the total, each open kit's notes
                    // (a plain kit's lines), the checklist and mr's other
                    // lines while open, and "Saved to".
                    some("create-plate-total", c.get_plates_total(), &mut out);
                    for k in c.get_kit_cards().iter() {
                        if k.plain {
                            out.push(("create-plain-kit", k.notes.to_string()));
                        } else if k.notes_open {
                            out.push(("create-kit-notes", k.notes.to_string()));
                        }
                    }
                    if c.get_checklist_open() {
                        some("create-checklist", c.get_checklist_text(), &mut out);
                    }
                    if c.get_has_other_lines() && c.get_other_lines_open() {
                        some("create-other-lines", c.get_other_lines_text(), &mut out);
                    }
                    some("create-step5-saved-to", c.get_saved_to(), &mut out);
                }
                _ => {}
            }
            if c.get_save_open() {
                some("create-save-message", c.get_save_message(), &mut out);
            }
        }
        Route::Restore => match r.get_step() {
            2 => {
                each(r.get_card_refusals(), "restore-card-refusals", &mut out);
                some("restore-digest-refusal", r.get_digest_refusal(), &mut out);
            }
            3 => {
                for e in r.get_plates().iter() {
                    some("restore-plate-refusal", e.refusal, &mut out);
                }
            }
            4 => {
                for e in r.get_seat_checks().iter() {
                    some("restore-seat-refusal", e.refusal, &mut out);
                }
            }
            5 => {
                if r.get_s5_kind() == 2 {
                    let name = if r.get_s5_amber() {
                        "restore-s5-amber"
                    } else {
                        "restore-s5-state"
                    };
                    out.push((name, r.get_s5_text().to_string()));
                }
                each(r.get_s5_lead(), "restore-s5-lead", &mut out);
                some("restore-s5-tie", r.get_s5_tie(), &mut out);
                each(r.get_s5_warnings(), "restore-s5-warning", &mut out);
                some("restore-set-id", r.get_set_id(), &mut out);
                some("restore-digest", r.get_card_digest(), &mut out);
                if r.get_has_interrupted() {
                    out.push(("restore-interrupted", r.get_interrupted_text().to_string()));
                }
                // [W3a-E2] Under "Show details".
                if r.get_details_open() {
                    for c in r.get_panels().iter() {
                        panel_blocks(&c.panel, &mut out);
                    }
                    if r.get_has_interrupted() {
                        panel_blocks(&r.get_interrupted_panel(), &mut out);
                    }
                }
            }
            6 => {
                some("restore-s6-found", r.get_s6_found(), &mut out);
                let v = strings(r.get_s6_lines());
                let skip = usize::from(r.get_s6_amber() && !v.is_empty());
                if skip == 1 {
                    out.push(("restore-s6-amber", v[0].clone()));
                }
                let rest = v[skip..].join("\n");
                if !rest.is_empty() {
                    out.push(("restore-s6-lines", rest));
                }
            }
            _ => {}
        },
        Route::Dashboard => {
            let b = app.global::<BalanceBridge>();
            some("dashboard-total", b.get_total_line(), &mut out);
            some("offer-note", b.get_offer_note(), &mut out);
            // The grid's footer blocks (GR-13.1): "All refuges" and one block per epoch cell.
            {
                use slint::Model;
                let g = app.global::<mr_gui::ui::GridBridge>();
                if g.get_shown() {
                    out.push((
                        "grid-footer-all",
                        format!("{}\n{}", g.get_footer_label(), g.get_footer_total()),
                    ));
                    for f in g.get_footer().iter() {
                        let open = if f.open.is_empty() {
                            String::new()
                        } else {
                            format!("\n{}", f.open)
                        };
                        out.push((
                            "grid-footer-cell",
                            format!("{}\n{}{}", f.label, f.sum, open),
                        ));
                    }
                }
            }
            if b.get_has_sums() {
                out.push(("balance-confirmed", b.get_confirmed().to_string()));
                out.push(("balance-unconfirmed", b.get_unconfirmed().to_string()));
                some("balance-core-line", b.get_core_line(), &mut out);
                out.push(("balance-read-line", b.get_read_line().to_string()));
            } else {
                amber_and_rest(b.get_lines(), b.get_amber(), &mut out);
            }
        }
        // The wallet screen's Receive here section (SP-9) holds what the Receive screen did.
        Route::Wallet => {
            let b = app.global::<BalanceBridge>();
            // The header's read line (SP-7), beside Recheck balance.
            if b.get_has_sums() && app.global::<ShellBridge>().get_wallet_body() {
                out.push(("wallet-read-line", b.get_read_line().to_string()));
            }
            amber_and_rest(b.get_recv_lines(), b.get_recv_amber(), &mut out);
            some("receive-address", b.get_address(), &mut out);
            each(b.get_recv_lead(), "receive-lead", &mut out);
            if b.get_has_panel() {
                panel_blocks(&b.get_panel(), &mut out);
            }
            each(b.get_amber_block(), "receive-amber", &mut out);
        }
        Route::RoundSend => {
            let b = app.global::<BalanceBridge>();
            let s = app.global::<SendBridge>();
            some("offer-note", b.get_offer_note(), &mut out);
            if s.get_enabled() {
                // D1: the lead T-SD-02 heads the screen.
                some("send-lead-text", s.get_lead_text(), &mut out);
                // [W4a] Each From item's sum, plain line and (when there is
                // no plain line) mr's label, as blocks under its tick box.
                for f in s.get_from().iter() {
                    out.push((
                        "send-from-sum",
                        format!("{}: {}", b.get_confirmed_label(), f.sum),
                    ));
                    if !f.plain.is_empty() {
                        out.push(("send-from-plain", f.plain.to_string()));
                    } else if !f.title.is_empty() {
                        out.push(("send-from-label", f.label.to_string()));
                    }
                }
                some("send-pay-to-refusal", s.get_pay_to_refusal(), &mut out);
                some("send-ismine", s.get_ismine(), &mut out);
                some("send-amount-refusal", s.get_amount_refusal(), &mut out);
                some("send-fee-refusal", s.get_fee_refusal(), &mut out);
                each(s.get_result(), "send-result", &mut out);
                each(s.get_lead(), "send-lead", &mut out);
                if s.get_has_panel() {
                    panel_blocks(&s.get_panel(), &mut out);
                }
                if s.get_has_review() {
                    out.push(("send-review", s.get_review_text().to_string()));
                    let saved = strings(s.get_saved()).join("\n");
                    if !saved.is_empty() {
                        out.push(("send-saved", saved));
                    }
                }
            } else {
                amber_and_rest(s.get_lines(), s.get_amber(), &mut out);
            }
            if s.get_save_open() {
                some("send-save-message", s.get_save_message(), &mut out);
            }
        }
        _ => {}
    }
    out
}

/// The read-only text inputs on screen, by their text, sorted.
fn screen_blocks(app: &AppWindow) -> Vec<String> {
    let mut out: Vec<String> = common::dump(app)
        .into_iter()
        .filter(|n| n.role == AccessibleRole::Text && n.type_name == "TextInput")
        .map(|n| n.value)
        .collect();
    out.sort();
    out
}

/// Check one window: its blocks are exactly the expected ones, and one full
/// Tab cycle reaches each once.
fn check_blocks(name: &str, app: &AppWindow, failures: &mut Vec<String>) {
    let want = expected_blocks(app);
    let mut want_texts: Vec<String> = want.iter().map(|(_, t)| t.clone()).collect();
    want_texts.sort();
    let got = screen_blocks(app);
    if got != want_texts {
        failures.push(format!(
            "{name}: blocks {got:#?}, the inventory's {:#?}",
            want.iter()
                .map(|(n, t)| format!("{n}: {t}"))
                .collect::<Vec<_>>()
        ));
        return;
    }
    // A modal holds the keyboard (SL-E36): the page's blocks are not Tab stops under it.
    if name.contains("dialog") || name.contains("close question") {
        return;
    }
    let n = stops(app).len();
    let mut reached: std::collections::BTreeMap<String, usize> = Default::default();
    for _ in 0..n {
        common::tab(app.window());
        pump_once();
        if let Ok(f) = focused(app)
            && f.role == AccessibleRole::Text
            && f.type_name == "TextInput"
        {
            *reached.entry(f.value).or_default() += 1;
        }
    }
    for t in &want_texts {
        let k = want_texts.iter().filter(|x| *x == t).count();
        if reached.get(t).copied().unwrap_or(0) != k {
            failures.push(format!(
                "{name}: Tab reaches {t:?} {} times in one cycle of {n} stops, not {k}",
                reached.get(t).copied().unwrap_or(0)
            ));
        }
    }
}

#[test]
fn round_screens_selectable_blocks() {
    let mut failures = Vec::new();
    tour(|name, app| check_blocks(name, app, &mut failures));
    // Restore step 6 while item 5c's rescan runs: step 6's amber line and
    // its elapsed-time lines (the tour shows no elapsed-time line).
    let (app, _sc, _clock, go) = held_run(Held::Rescan);
    assert!(
        !strings(app.global::<RestoreBridge>().get_s6_elapsed()).is_empty(),
        "the elapsed-time lines show"
    );
    check_blocks("Restore step 6, the rescan running", &app, &mut failures);
    let _ = go.send(());
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

/// S5b's blocks (plan "Selectable text inventory"): every other round
/// screen's S rows.
const LOOKS_S5B: &[Look] = &[
    (
        "field-refusal",
        "round/parts.slint",
        "field-refusal",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "panel-top",
        "round/parts.slint",
        "panel-top",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "panel-lines",
        "round/parts.slint",
        "panel-lines",
        "PanelLines",
        "",
        "",
        "",
        "",
        "",
    ),
    (
        "create-gate-notice",
        "round/create.slint",
        "create-gate-notice",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "create-cleared-notice",
        "round/create.slint",
        "create-cleared-notice",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "create-seat-path",
        "round/create.slint",
        "create-seat-path",
        "SelectableText",
        "Theme.mono",
        "Theme.body-min",
        "Theme.text",
        "",
        "",
    ),
    (
        "create-path-lead",
        "round/create.slint",
        "create-path-lead",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "create-key-refusal",
        "round/create.slint",
        "create-key-refusal",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "create-key-cleared",
        "round/create.slint",
        "create-key-cleared",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "create-job-text",
        "round/create.slint",
        "create-job-text",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-size",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "create-guided-consent",
        "round/create.slint",
        "create-guided-consent",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "create-shown-lead",
        "round/create.slint",
        "create-shown-lead",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "create-set-id",
        "round/create.slint",
        "create-set-id",
        "SelectableText",
        "Theme.mono",
        "Theme.body-min",
        "Theme.text",
        "",
        "",
    ),
    (
        "create-digest",
        "round/create.slint",
        "create-digest",
        "SelectableText",
        "Theme.mono",
        "Theme.body-min",
        "Theme.text",
        "",
        "",
    ),
    (
        "create-card",
        "round/create.slint",
        "create-card",
        "SelectableText",
        "Theme.mono",
        "Theme.body-size",
        "Theme.text",
        "",
        "",
    ),
    (
        "create-set-line",
        "round/create.slint",
        "create-set-line",
        "SelectableText",
        "Theme.body",
        "Theme.body-size",
        "Theme.text",
        "",
        "",
    ),
    (
        "create-who-can-spend",
        "round/create.slint",
        "create-who-can-spend",
        "SelectableText",
        "Theme.body",
        "Theme.body-size",
        "Theme.text",
        "",
        "",
    ),
    (
        "create-todo",
        "round/create.slint",
        "create-todo",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-size",
        "Theme.text",
        "\"M12 5a7 7 0 1 1 0 14a7 7 0 1 1 0-14z\"",
        "Theme.control-edge",
    ),
    (
        "create-warning",
        "round/create.slint",
        "create-warning",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "create-path-warning",
        "round/create.slint",
        "create-path-warning",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "create-shown-warning",
        "round/create.slint",
        "create-shown-warning",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "create-refused-warning",
        "round/create.slint",
        "create-refused-warning",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "create-mint-lead",
        "round/create.slint",
        "create-mint-lead",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "create-refused-mint-lead",
        "round/create.slint",
        "create-refused-mint-lead",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "create-saved-to",
        "round/create.slint",
        "create-saved-to",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-size",
        "Theme.text",
        "WizIcons.check",
        "Theme.ice",
    ),
    (
        "create-refused-lead",
        "round/create.slint",
        "create-refused-lead",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "create-plate-total",
        "round/create.slint",
        "create-plate-total",
        "SelectableText",
        "Theme.body",
        "Theme.body-size",
        "Theme.text",
        "",
        "",
    ),
    (
        "create-kit-notes",
        "round/create.slint",
        "create-kit-notes",
        "SelectableText",
        "Theme.mono",
        "Theme.body-min",
        "Theme.text",
        "",
        "",
    ),
    (
        "create-plain-kit",
        "round/create.slint",
        "create-plain-kit",
        "SelectableText",
        "Theme.mono",
        "Theme.body-min",
        "Theme.text",
        "",
        "",
    ),
    (
        "create-other-lines",
        "round/create.slint",
        "create-other-lines",
        "SelectableText",
        "Theme.mono",
        "Theme.body-min",
        "Theme.text",
        "",
        "",
    ),
    (
        "create-step5-saved-to",
        "round/create.slint",
        "create-step5-saved-to",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-size",
        "Theme.text",
        "WizIcons.check",
        "Theme.ice",
    ),
    (
        "create-checklist",
        "round/create.slint",
        "create-checklist",
        "SelectableText",
        "Theme.mono",
        "Theme.body-min",
        "Theme.text",
        "",
        "",
    ),
    (
        "create-save-message",
        "round/create.slint",
        "create-save-message",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "restore-card-refusals",
        "round/restore.slint",
        "restore-card-refusals",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "restore-digest-refusal",
        "round/restore.slint",
        "restore-digest-refusal",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "restore-plate-refusal",
        "round/restore.slint",
        "restore-plate-refusal",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "restore-seat-refusal",
        "round/restore.slint",
        "restore-seat-refusal",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "restore-s5-state",
        "round/restore.slint",
        "restore-s5-state",
        "SelectableText",
        "Theme.body",
        "Theme.body-size",
        "Theme.text",
        "",
        "",
    ),
    (
        "restore-s5-amber",
        "round/restore.slint",
        "restore-s5-amber",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-size",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "restore-s5-lead",
        "round/restore.slint",
        "restore-s5-lead",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "restore-set-id",
        "round/restore.slint",
        "restore-set-id",
        "SelectableText",
        "Theme.mono",
        "Theme.body-min",
        "Theme.text",
        "",
        "",
    ),
    (
        "restore-digest",
        "round/restore.slint",
        "restore-digest",
        "SelectableText",
        "Theme.mono",
        "Theme.body-min",
        "Theme.text",
        "",
        "",
    ),
    (
        "restore-interrupted",
        "round/restore.slint",
        "restore-interrupted",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-size",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "restore-s6-amber",
        "round/restore.slint",
        "restore-s6-amber",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-size",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "restore-s6-lines",
        "round/restore.slint",
        "restore-s6-lines",
        "SelectableText",
        "Theme.body",
        "Theme.body-size",
        "Theme.text",
        "",
        "",
    ),
    (
        "lines-amber (Balance, Receive)",
        "round/balance.slint",
        "lines-amber",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-size",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "lines-body (Balance, Receive)",
        "round/balance.slint",
        "lines-body",
        "SelectableText",
        "Theme.body",
        "Theme.body-size",
        "Theme.text",
        "",
        "",
    ),
    (
        "offer-note (Balance, Receive)",
        "round/balance.slint",
        "offer-note",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-size",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "balance-confirmed",
        "round/balance.slint",
        "balance-confirmed",
        "SelectableText",
        "Theme.mono",
        "Theme.body-size",
        "Theme.text",
        "",
        "",
    ),
    (
        "balance-unconfirmed",
        "round/balance.slint",
        "balance-unconfirmed",
        "SelectableText",
        "Theme.mono",
        "Theme.body-size",
        "Theme.text",
        "",
        "",
    ),
    (
        "balance-core-line",
        "round/balance.slint",
        "balance-core-line",
        "SelectableText",
        "Theme.body",
        "Theme.body-size",
        "Theme.text",
        "",
        "",
    ),
    (
        "balance-read-line",
        "round/balance.slint",
        "balance-read-line",
        "SelectableText",
        "Theme.body",
        "Theme.body-min",
        "Theme.text-muted",
        "",
        "",
    ),
    (
        "wallet-read-line",
        "wallet.slint",
        "wallet-read-line",
        "SelectableText",
        "Theme.body",
        "Theme.body-min",
        "Theme.text-muted",
        "",
        "",
    ),
    (
        "receive-address",
        "wallet.slint",
        "receive-address",
        "SelectableText",
        "Theme.mono",
        "Theme.body-size",
        "Theme.text",
        "",
        "",
    ),
    (
        "receive-lead",
        "wallet.slint",
        "receive-lead",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "receive-amber",
        "wallet.slint",
        "receive-amber",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-size",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "send-pay-to-refusal",
        "round/send.slint",
        "send-pay-to-refusal",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "send-ismine",
        "round/send.slint",
        "send-ismine",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "send-amount-refusal",
        "round/send.slint",
        "send-amount-refusal",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "send-fee-refusal",
        "round/send.slint",
        "send-fee-refusal",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "send-result",
        "round/send.slint",
        "send-result",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-size",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "send-lead",
        "round/send.slint",
        "send-lead",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "send-review",
        "round/send.slint",
        "send-review",
        "SelectableText",
        "Theme.mono",
        "Theme.body-min",
        "Theme.text",
        "",
        "",
    ),
    (
        "send-saved",
        "round/send.slint",
        "send-saved",
        "SelectableText",
        "Theme.body",
        "Theme.body-size",
        "Theme.text",
        "",
        "",
    ),
    (
        "offer-note (Send)",
        "round/send.slint",
        "offer-note",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-size",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "lines-amber (Send)",
        "round/send.slint",
        "lines-amber",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-size",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
    (
        "lines-body (Send)",
        "round/send.slint",
        "lines-body",
        "SelectableText",
        "Theme.body",
        "Theme.body-size",
        "Theme.text",
        "",
        "",
    ),
    (
        "send-save-message",
        "round/send.slint",
        "send-save-message",
        "SelectableNotice",
        "Theme.body",
        "Theme.body-min",
        "Theme.amber",
        WARNING,
        "Theme.amber",
    ),
];

// ---- No Core call on mock time -----------------------------------------------

/// A held call: the scripted Core waits until this is sent or dropped.
type Go = std::sync::mpsc::Sender<()>;

/// One case of `round_no_call_on_mock_time`: the window in its state, its
/// scripted Core, its test clock, whether the elapsed-time display shows,
/// and the held call to release at its end.
struct Case {
    app: AppWindow,
    sc: ScriptedCore,
    clock: TestClock,
    elapsed: bool,
    go: Option<Go>,
}

const ELAPSED_0: &str = "Elapsed: 0 h 00 min";
const ELAPSED_61: &str = "Elapsed: 1 h 01 min";

/// Advance the test clock, then the mock time, by 61 minutes each; push a
/// failure when a call is made or the screen changes (beyond the elapsed
/// line, where it shows).
fn no_call(name: &str, case: Case, failures: &mut Vec<String>) {
    let Case {
        app,
        sc,
        clock,
        elapsed,
        go,
    } = case;
    pump_for(Duration::from_millis(30));
    let before = screen(&app);
    let calls = sc.events();
    let shows = before.iter().any(|l| l.contains(ELAPSED_0));
    if shows != elapsed {
        failures.push(format!(
            "{name}: the elapsed-time display {} ({ELAPSED_0:?}): {before:#?}",
            if elapsed { "does not show" } else { "shows" }
        ));
    }
    clock.advance(MINUTES_61);
    pump_for(Duration::from_millis(150));
    if sc.events() != calls {
        failures.push(format!(
            "{name}: a call after the test clock moved 61 minutes: {:?}",
            &sc.events()[calls.len().min(sc.events().len())..]
        ));
    }
    i_slint_backend_testing::mock_elapsed_time(MINUTES_61);
    pump_for(Duration::from_millis(300));
    let after_calls: Vec<Event> = sc.events();
    if after_calls != calls {
        failures.push(format!(
            "{name}: a call on mock time: {:?}",
            &after_calls[calls.len().min(after_calls.len())..]
        ));
    }
    let want: Vec<String> = before
        .iter()
        .map(|l| l.replace(ELAPSED_0, ELAPSED_61))
        .collect();
    let after = screen(&app);
    if after != want {
        let gone: Vec<&String> = want.iter().filter(|l| !after.contains(l)).collect();
        let new: Vec<&String> = after.iter().filter(|l| !want.contains(l)).collect();
        failures.push(format!(
            "{name}: the screen changed on mock time: expected {gone:#?}, got {new:#?}"
        ));
    }
    drop(go);
    drop(app);
}

/// A case at rest: `then` brings the window over `sc` to its state.
fn at_rest(sc: ScriptedCore, then: impl FnOnce(&AppWindow)) -> Case {
    let clock = TestClock::default();
    let app = app_with(&sc, &clock);
    then(&app);
    pump_until(&app, "no job", idle);
    Case {
        app,
        sc,
        clock,
        elapsed: false,
        go: None,
    }
}

/// A Connect at start-up that fails at `method` so.
fn failing(method: Method, f: Failure) -> ScriptedCore {
    let sc = ScriptedCore::new();
    sc.cookie("__cookie__:aaaa");
    if method != Method::GetNetworkInfo {
        sc.reply(
            Method::GetNetworkInfo,
            json!({ "version": 310_100, "subversion": "/Satoshi:31.1.0/" }),
        );
    }
    sc.fail(method, f);
    sc
}

fn bci(fields: Value) -> Value {
    let mut v = json!({
        "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
        "mediantime": now() - 660, "initialblockdownload": false, "pruned": false,
    });
    for (k, x) in fields.as_object().unwrap() {
        v[k] = x.clone();
    }
    v
}

/// The run's start: N loaded and usable, `scanning` false.
fn add_run_start(sc: &ScriptedCore) {
    sc.reply(Method::ListWallets, json!([N]));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(Method::GetWalletInfo, usable(0));
}

/// How the run of an in-progress case is held.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Held {
    /// Item 5c's first `rescanblockchain` (every descriptor present):
    /// "Watch this Refugium" gives the offer, then "Rescan the chain" (rescan
    /// ruling 2026-10-21).
    Rescan,
    /// Item 6's `importdescriptors`.
    Import,
    /// Item 7's `rescanblockchain` after an import (`txcount` rose).
    Item7,
}

/// A window whose run is held at `held`, on step 6.
fn held_run(held: Held) -> (AppWindow, ScriptedCore, TestClock, Go) {
    let sc = ScriptedCore::new().synced(now());
    add_check(&sc);
    add_run_start(&sc);
    let present: Vec<Value> = set()
        .descriptors
        .iter()
        .map(|d| json!({ "desc": d }))
        .collect();
    let go = match held {
        Held::Rescan => {
            // The first run ends at Watching with the offer (item 5a).
            sc.reply(
                Method::ListDescriptors,
                json!({ "wallet_name": N, "descriptors": present.clone() }),
            );
            // "Rescan the chain": a run from item 2 (item 5c).
            add_run_start(&sc);
            sc.reply(
                Method::ListDescriptors,
                json!({ "wallet_name": N, "descriptors": present }),
            );
            sc.reply(Method::GetWalletInfo, usable(0));
            let go = sc.hold();
            sc.reply(
                Method::RescanBlockchain,
                json!({ "start_height": 0, "stop_height": 324_700 }),
            );
            go
        }
        Held::Import => {
            sc.reply(
                Method::ListDescriptors,
                json!({ "wallet_name": N, "descriptors": [] }),
            );
            sc.reply(Method::GetWalletInfo, usable(0));
            let go = sc.hold();
            sc.reply(Method::ImportDescriptors, imported());
            go
        }
        Held::Item7 => {
            sc.reply(
                Method::ListDescriptors,
                json!({ "wallet_name": N, "descriptors": [] }),
            );
            sc.reply(Method::GetWalletInfo, usable(0));
            sc.reply(Method::ImportDescriptors, imported());
            sc.reply(Method::GetWalletInfo, usable(2));
            let go = sc.hold();
            sc.reply(
                Method::RescanBlockchain,
                json!({ "start_height": 0, "stop_height": 324_700 }),
            );
            go
        }
    };
    sc.reply(Method::GetWalletInfo, usable(2));
    let clock = TestClock::default();
    let app = app_with(&sc, &clock);
    start_up(&app);
    checked(&app);
    press(&app, "Watch this Refugium");
    if held == Held::Rescan {
        pump_until(&app, "the rescan offer", |a| {
            has_label(a, "Rescan the chain") && !a.global::<NodeBridge>().get_job_running()
        });
        press(&app, "Rescan the chain");
    }
    let want = match held {
        Held::Import => Method::ImportDescriptors,
        _ => Method::RescanBlockchain,
    };
    let s2 = sc.clone();
    pump_until(&app, &format!("the held call ({held:?})"), move |a| {
        s2.calls().last() == Some(&want) && has_label(a, ELAPSED_0)
    });
    (app, sc, clock, go)
}

/// A job held at its first call (`getblockchaininfo`, or a Connect's
/// `getnetworkinfo`): `then` presses its button.
/// `nth` counts the held call among every call of its method the window
/// makes (the start-up try's own `getblockchaininfo` is the first).
fn held_job(
    sc: ScriptedCore,
    go: Go,
    first: Method,
    nth: usize,
    then: impl FnOnce(&AppWindow),
) -> Case {
    let clock = TestClock::default();
    let app = app_with(&sc, &clock);
    then(&app);
    let s2 = sc.clone();
    pump_until(&app, &format!("the held {first:?}"), move |a| {
        s2.calls().iter().filter(|m| **m == first).count() == nth
            && s2.calls().last() == Some(&first)
            && a.global::<NodeBridge>().get_job_running()
    });
    Case {
        app,
        sc,
        clock,
        elapsed: false,
        go: Some(go),
    }
}

/// The ScriptedCore with a Connect that gives Synced, a Check and a run to
/// Watching scripted, then `more`.
fn to_watching_script(more: impl FnOnce(&ScriptedCore)) -> ScriptedCore {
    let sc = ScriptedCore::new().synced(now());
    add_check(&sc);
    add_run_import(&sc);
    more(&sc);
    sc
}

fn at_watching(more: impl FnOnce(&ScriptedCore), then: impl FnOnce(&AppWindow)) -> Case {
    at_rest(to_watching_script(more), |a| {
        start_up(a);
        watching(a);
        then(a);
    })
}

/// A case at rest whose run ended in a state with its own button (§12.1
/// step 6): `script` scripts the run after the Check.
fn run_ended(script: fn(&ScriptedCore)) -> Case {
    let sc = ScriptedCore::new().synced(now());
    add_check(&sc);
    script(&sc);
    at_rest(sc, |a| {
        start_up(a);
        checked(a);
        press(a, "Watch this Refugium");
        pump_until(a, "the run's end", |a| {
            idle(a) && a.global::<RestoreBridge>().get_s6_kind() == 3
        });
    })
}

#[test]
fn round_no_call_on_mock_time() {
    let mut failures: Vec<String> = Vec::new();
    let mut ran: Vec<String> = Vec::new();
    let mut run = |name: String, case: Case, failures: &mut Vec<String>| {
        no_call(&name, case, failures);
        ran.push(name);
    };

    // ---- At rest: the Node screen.
    run(
        "Node screen, Synced".into(),
        at_rest(ScriptedCore::new().synced(now()), |a| {
            start_up(a);
            open_node_screen(a);
            assert_eq!(state_name(a), "Synced");
        }),
        &mut failures,
    );
    run(
        "Node screen, Not connected".into(),
        at_rest(ScriptedCore::new(), |a| {
            open_node_screen(a);
            assert_eq!(state_name(a), "Not connected");
        }),
        &mut failures,
    );
    // Node not reachable after a Connect (row N3), reasons U1 to U5.
    let connect_nr: Vec<(&str, ScriptedCore, &str)> = vec![
        ("U1", ScriptedCore::new(), "there is no cookie file at"),
        (
            "U2",
            failing(Method::GetNetworkInfo, Failure::NoReply),
            "no node answers",
        ),
        (
            "U3",
            failing(Method::GetNetworkInfo, Failure::Http { status: 503 }),
            "shutting down",
        ),
        (
            "U4",
            failing(
                Method::GetNetworkInfo,
                Failure::Rpc {
                    code: -28,
                    message: "Loading block index…".into(),
                },
            ),
            "is starting",
        ),
        (
            "U5",
            failing(Method::GetNetworkInfo, Failure::Http { status: 401 }),
            "refused the sign-in",
        ),
    ];
    for (reason, sc, text) in connect_nr {
        run(
            format!("Node screen, Node not reachable after a Connect, reason {reason}"),
            at_rest(sc, |a| {
                start_up(a);
                assert_eq!(route(a), Route::Node);
                assert_eq!(state_name(a), "Node not reachable");
                let t = a.global::<NodeBridge>().get_state_text();
                assert!(t.contains(text), "{reason}: {t}");
            }),
            &mut failures,
        );
    }
    // Node not reachable after a job's reply (row N6), reasons U1 to U7: the
    // Check's tip read.
    let job_nr: Vec<(&str, Failure, &str)> = vec![
        ("U1", Failure::CookieMissing, "there is no cookie file at"),
        ("U2", Failure::NoReply, "no node answers"),
        ("U3", Failure::Http { status: 503 }, "shutting down"),
        (
            "U4",
            Failure::Rpc {
                code: -28,
                message: "Loading banlist…".into(),
            },
            "is starting",
        ),
        ("U5", Failure::Http { status: 401 }, "refused the sign-in"),
        (
            "U6",
            Failure::Rpc {
                code: -18,
                message: "Requested wallet does not exist or is not loaded".into(),
            },
            "has not loaded",
        ),
        ("U7", Failure::CookieChanged, "has restarted since"),
    ];
    for (reason, f, text) in job_nr {
        let sc = ScriptedCore::new().synced(now());
        sc.fail(Method::GetBlockchainInfo, f);
        run(
            format!("Node screen, Node not reachable after a job's reply, reason {reason}"),
            at_rest(sc, |a| {
                start_up(a);
                restore_step5(a);
                press(a, "Check");
                pump_until(a, "the Check", idle);
                open_node_screen(a);
                assert_eq!(state_name(a), "Node not reachable");
                let t = a.global::<NodeBridge>().get_state_text();
                assert!(t.contains(text), "{reason}: {t}");
            }),
            &mut failures,
        );
    }
    run(
        "Node screen, Node error".into(),
        at_rest(
            failing(Method::GetNetworkInfo, Failure::Http { status: 500 }),
            |a| {
                start_up(a);
                assert_eq!(state_name(a), "Node error");
            },
        ),
        &mut failures,
    );
    // Checks 4 to 9 failing (row N4).
    let old = ScriptedCore::new();
    old.cookie("__cookie__:aaaa");
    old.reply(Method::GetNetworkInfo, json!({ "version": 250_200 }));
    let checks: Vec<(&str, ScriptedCore, &str)> = vec![
        ("check 4", old, "Node too old"),
        (
            "check 5",
            ScriptedCore::new().synced_but(
                now(),
                Method::GetBlockchainInfo,
                bci(json!({ "chain": "main" })),
            ),
            "Wrong network",
        ),
        (
            "check 6",
            ScriptedCore::new().synced_but(
                now(),
                Method::GetBlockchainInfo,
                bci(json!({ "blocks": 10, "headers": 20 })),
            ),
            "Syncing",
        ),
        (
            "check 7",
            ScriptedCore::new().synced_but(
                now(),
                Method::GetBlockchainInfo,
                bci(json!({ "time": now() - 7201 })),
            ),
            "Tip old",
        ),
        (
            "check 8",
            ScriptedCore::new().synced_failing(
                now(),
                Method::ListWallets,
                Failure::Rpc {
                    code: -32601,
                    message: "Method not found".into(),
                },
            ),
            "Wallets disabled",
        ),
        (
            "check 9",
            ScriptedCore::new().synced_but(
                now(),
                Method::GetBlockchainInfo,
                bci(json!({ "pruned": true })),
            ),
            "Pruned",
        ),
    ];
    for (check, sc, state) in checks {
        run(
            format!("Node screen, {check} failing ({state})"),
            at_rest(sc, |a| {
                start_up(a);
                assert_eq!(route(a), Route::Node);
                assert_eq!(state_name(a), state);
            }),
            &mut failures,
        );
    }

    // ---- At rest: Create.
    run(
        "Create step 3, its path line".into(),
        at_rest(ScriptedCore::new().synced(now()), |a| {
            start_up(a);
            create_step3(a);
            assert_eq!(a.global::<CreateBridge>().get_path_state(), 1);
        }),
        &mut failures,
    );
    run(
        "Create step 3, its not-Synced text".into(),
        at_rest(failing(Method::GetNetworkInfo, Failure::NoReply), |a| {
            start_up(a);
            create_step3(a);
            assert!(common::shows_line(
                a,
                "The path for each seat's key shows once your node is synced (Node: Node not reachable)."
            ));
        }),
        &mut failures,
    );
    let mint = |tip: Value| {
        let sc = ScriptedCore::new().synced(now());
        sc.reply(Method::GetBlockchainInfo, tip);
        sc
    };
    run(
        "Create step 4, Minted".into(),
        at_rest(mint(tip()), |a| {
            start_up(a);
            create_step4(a);
            press(a, "Mint");
            pump_until(a, "the Mint", idle);
            assert!(a.global::<CreateBridge>().get_minted());
        }),
        &mut failures,
    );
    run(
        "Create step 4, a Mint ended by row R14 (check 6)".into(),
        at_rest(mint(tip_syncing()), |a| {
            start_up(a);
            create_step4(a);
            press(a, "Mint");
            pump_until(a, "the Mint", idle);
            let t = a.global::<CreateBridge>().get_job_text();
            assert!(t.contains("Press Mint when it has caught up."), "{t}");
        }),
        &mut failures,
    );

    // ---- At rest: Restore.
    run(
        "Restore step 5, Checked".into(),
        at_rest(to_watching_script(|_| {}), |a| {
            start_up(a);
            checked(a);
        }),
        &mut failures,
    );
    let r14 = ScriptedCore::new().synced(now());
    r14.reply(Method::GetBlockchainInfo, tip_syncing());
    run(
        "Restore step 5, a Check ended by row R14 (check 6)".into(),
        at_rest(r14, |a| {
            start_up(a);
            restore_step5(a);
            press(a, "Check");
            pump_until(a, "the Check", idle);
            assert!(common::shows_line(
                a,
                "Your node is still syncing (block 10 of 20). Press Check when it has caught up."
            ));
        }),
        &mut failures,
    );
    run(
        "Restore step 6, Watching".into(),
        at_watching(|_| {}, |_| {}),
        &mut failures,
    );
    run(
        "Restore step 6, Scanning".into(),
        run_ended(|sc| {
            sc.reply(Method::ListWallets, json!([N]));
            sc.reply(Method::GetWalletInfo, usable(0));
            sc.reply(
                Method::GetWalletInfo,
                json!({ "walletname": N, "private_keys_enabled": false, "descriptors": true,
                        "scanning": { "duration": 60, "progress": 0.4271 }, "txcount": 0 }),
            );
        }),
        &mut failures,
    );
    run(
        "Restore step 6, Core refused".into(),
        run_ended(|sc| {
            add_run_start(sc);
            sc.fail(
                Method::ListDescriptors,
                Failure::Rpc {
                    code: -4,
                    message: "Wallet is currently rescanning. Abort existing rescan or wait."
                        .into(),
                },
            );
        }),
        &mut failures,
    );
    run(
        "Restore step 6, Import failed".into(),
        run_ended(|sc| {
            add_run_start(sc);
            sc.reply(
                Method::ListDescriptors,
                json!({ "wallet_name": N, "descriptors": [] }),
            );
            sc.reply(Method::GetWalletInfo, usable(0));
            let mut r: Vec<Value> = (0..DESCRIPTORS)
                .map(|_| json!({ "success": true }))
                .collect();
            r[3] = json!({ "success": false, "error": { "code": -5, "message": "Invalid descriptor" } });
            sc.reply(Method::ImportDescriptors, Value::Array(r));
        }),
        &mut failures,
    );
    run(
        "Restore step 6, Wallet unusable".into(),
        run_ended(|sc| {
            sc.reply(Method::ListWallets, json!([N]));
            sc.reply(
                Method::GetWalletInfo,
                json!({ "walletname": N, "private_keys_enabled": true, "descriptors": true,
                        "scanning": false, "txcount": 0 }),
            );
        }),
        &mut failures,
    );

    // ---- At rest: Balance (each of §12.2's items but 3 and 4, and amounts).
    run(
        "Balance, with amounts".into(),
        at_watching(add_balance_read, |a| {
            balance(a);
            assert!(a.global::<BalanceBridge>().get_has_sums());
        }),
        &mut failures,
    );
    run(
        "Balance, item 1 (Node not reachable, row N6)".into(),
        at_watching(
            |sc| {
                sc.fail(Method::GetBlockchainInfo, Failure::NoReply);
            },
            |a| {
                balance(a);
                assert_eq!(state_name(a), "Node not reachable");
            },
        ),
        &mut failures,
    );
    run(
        "Balance, item 2 (the check-again text)".into(),
        at_rest(ScriptedCore::new().synced(now()), |a| {
            start_up(a);
            a.global::<BalanceBridge>().invoke_opened();
            a.global::<ShellBridge>().invoke_navigate(Route::Dashboard);
            assert!(common::shows_line(
                a,
                "Refugium Wallet needs this Refugium checked and watched again: press Check (Restore, step 5), then 'Watch this Refugium'."
            ));
        }),
        &mut failures,
    );
    run(
        "Balance, item 5 (the latest run ended Import failed)".into(),
        {
            let sc = ScriptedCore::new().synced(now());
            add_check(&sc);
            add_run_start(&sc);
            sc.reply(
                Method::ListDescriptors,
                json!({ "wallet_name": N, "descriptors": [] }),
            );
            sc.reply(Method::GetWalletInfo, usable(0));
            let mut r: Vec<Value> = (0..DESCRIPTORS)
                .map(|_| json!({ "success": true }))
                .collect();
            r[3] = json!({ "success": false, "error": { "code": -5, "message": "Invalid descriptor" } });
            sc.reply(Method::ImportDescriptors, Value::Array(r));
            at_rest(sc, |a| {
                start_up(a);
                checked(a);
                press(a, "Watch this Refugium");
                pump_until(a, "Import failed", |a| {
                    idle(a) && a.global::<RestoreBridge>().get_s6_kind() == 3
                });
                a.global::<BalanceBridge>().invoke_opened();
                a.global::<ShellBridge>().invoke_navigate(Route::Dashboard);
                assert!(common::shows_line(a, "Open step 6 to go on."));
            })
        },
        &mut failures,
    );
    run(
        "Balance, item 6 (a read that found scanning)".into(),
        at_watching(
            |sc| {
                sc.reply(Method::GetBlockchainInfo, tip());
                sc.reply(
                    Method::GetWalletInfo,
                    json!({ "walletname": N, "private_keys_enabled": false, "descriptors": true,
                            "scanning": { "duration": 60, "progress": 0.4271 }, "txcount": 0 }),
                );
            },
            |a| {
                balance(a);
                assert!(common::shows_line(
                    a,
                    "Bitcoin Core is scanning this Refugium's wallet: 42 %. Press Recheck balance when it has finished."
                ));
            },
        ),
        &mut failures,
    );
    run(
        "Balance, item 7 (a read ended by row R14, check 6)".into(),
        at_watching(
            |sc| {
                sc.reply(Method::GetBlockchainInfo, tip_syncing());
            },
            |a| {
                balance(a);
                assert!(common::shows_line(
                    a,
                    "Your node is still syncing (block 10 of 20). Press Recheck balance when it has caught up."
                ));
            },
        ),
        &mut failures,
    );
    run(
        "Balance, item 8 (no read since the run reached Watching)".into(),
        at_watching(
            |_| {},
            |a| {
                a.global::<ShellBridge>().invoke_navigate(Route::Dashboard);
                assert!(common::shows_line(
                    a,
                    "Press Recheck balance to read this Refugium's amounts."
                ));
            },
        ),
        &mut failures,
    );

    // ---- At rest: Receive and Send.
    run(
        "Receive, Address ready".into(),
        at_watching(
            |sc| {
                add_balance_read(sc);
                add_receive_read(sc);
            },
            |a| {
                balance(a);
                press(a, "Receive");
                pump_until(a, "Receive's read", idle);
                assert_eq!(a.global::<BalanceBridge>().get_address(), set().a0.as_str());
            },
        ),
        &mut failures,
    );
    run(
        "Receive, a read ended by row R14 (check 6)".into(),
        at_watching(
            |sc| {
                add_balance_read(sc);
                sc.reply(Method::GetBlockchainInfo, tip_syncing());
            },
            |a| {
                balance(a);
                press(a, "Receive");
                pump_until(a, "Receive's read", idle);
                assert!(common::shows_line(
                    a,
                    "Your node is still syncing (block 10 of 20). Press Show the next address when it has caught up."
                ));
            },
        ),
        &mut failures,
    );
    run(
        "Send, with a Review".into(),
        at_watching(
            |sc| {
                add_balance_read(sc);
                add_build(sc);
            },
            |a| {
                balance(a);
                send_filled(a);
                press(a, "Build PSBT");
                pump_until(a, "the Build", idle);
                assert!(a.global::<SendBridge>().get_has_review());
            },
        ),
        &mut failures,
    );
    run(
        "Send, a Build ended by row R14 (check 6)".into(),
        at_watching(
            |sc| {
                add_balance_read(sc);
                sc.reply(Method::GetBlockchainInfo, tip_syncing());
            },
            |a| {
                balance(a);
                send_filled(a);
                press(a, "Build PSBT");
                pump_until(a, "the Build", idle);
                assert!(common::shows_line(
                    a,
                    "Your node is still syncing (block 10 of 20). Press Build PSBT when it has caught up."
                ));
            },
        ),
        &mut failures,
    );

    // ---- In progress: a job held at its first call.
    {
        let sc = ScriptedCore::new();
        sc.cookie("__cookie__:aaaa");
        let go = sc.hold();
        let sc = sc.synced(now());
        run(
            "in progress: a Connect from the Node screen (its getnetworkinfo)".into(),
            held_job(sc, go, Method::GetNetworkInfo, 1, |a| {
                open_node_screen(a);
                press(a, "Connect");
            }),
            &mut failures,
        );
    }
    {
        let sc = ScriptedCore::new().synced(now());
        let go = sc.hold();
        add_check(&sc);
        run(
            "in progress: a Check's getblockchaininfo".into(),
            held_job(sc, go, Method::GetBlockchainInfo, 2, |a| {
                start_up(a);
                restore_step5(a);
                press(a, "Check");
            }),
            &mut failures,
        );
    }
    {
        let sc = ScriptedCore::new().synced(now());
        let go = sc.hold();
        sc.reply(Method::GetBlockchainInfo, tip());
        run(
            "in progress: a Mint's getblockchaininfo".into(),
            held_job(sc, go, Method::GetBlockchainInfo, 2, |a| {
                start_up(a);
                create_step4(a);
                press(a, "Mint");
            }),
            &mut failures,
        );
    }
    {
        let go_slot: Rc<std::cell::RefCell<Option<Go>>> = Rc::default();
        let g = go_slot.clone();
        let sc = to_watching_script(move |sc| {
            *g.borrow_mut() = Some(sc.hold());
            add_balance_read(sc);
        });
        let go = go_slot.borrow_mut().take().unwrap();
        run(
            "in progress: a Balance read's getblockchaininfo".into(),
            held_job(sc, go, Method::GetBlockchainInfo, 3, |a| {
                start_up(a);
                watching(a);
                press(a, "Open your Refugium");
            }),
            &mut failures,
        );
    }
    {
        let go_slot: Rc<std::cell::RefCell<Option<Go>>> = Rc::default();
        let g = go_slot.clone();
        let sc = to_watching_script(move |sc| {
            add_balance_read(sc);
            *g.borrow_mut() = Some(sc.hold());
            add_receive_read(sc);
        });
        let go = go_slot.borrow_mut().take().unwrap();
        run(
            "in progress: a Receive read's getblockchaininfo".into(),
            held_job(sc, go, Method::GetBlockchainInfo, 4, |a| {
                start_up(a);
                watching(a);
                balance(a);
                press(a, "Receive");
            }),
            &mut failures,
        );
    }
    {
        let go_slot: Rc<std::cell::RefCell<Option<Go>>> = Rc::default();
        let g = go_slot.clone();
        let sc = to_watching_script(move |sc| {
            add_balance_read(sc);
            *g.borrow_mut() = Some(sc.hold());
            add_build(sc);
        });
        let go = go_slot.borrow_mut().take().unwrap();
        run(
            "in progress: a Build's getblockchaininfo".into(),
            held_job(sc, go, Method::GetBlockchainInfo, 4, |a| {
                start_up(a);
                watching(a);
                balance(a);
                send_filled(a);
                press(a, "Build PSBT");
            }),
            &mut failures,
        );
    }

    // ---- In progress: a run.
    {
        let sc = ScriptedCore::new().synced(now());
        add_check(&sc);
        sc.reply(Method::ListWallets, json!([]));
        sc.reply(Method::ListWalletDir, json!({ "wallets": [] }));
        let clock = TestClock::default();
        let app = app_with(&sc, &clock);
        start_up(&app);
        checked(&app);
        press(&app, "Watch this Refugium");
        pump_until(&app, "the wallet-file screen", |a| {
            a.global::<RestoreBridge>().get_s6_kind() == 2
        });
        run(
            "in progress: a run waiting at item 3's wallet-file screen".into(),
            Case {
                app,
                sc,
                clock,
                elapsed: false,
                go: None,
            },
            &mut failures,
        );
    }
    for (held, what) in [
        (Held::Rescan, "while item 5c's rescan runs"),
        (Held::Import, "while an import runs"),
        (Held::Item7, "during an item 7 pass after an import"),
    ] {
        let (app, sc, clock, go) = held_run(held);
        run(
            format!("in progress: Restore step 6 {what}"),
            Case {
                app,
                sc,
                clock,
                elapsed: true,
                go: Some(go),
            },
            &mut failures,
        );
    }
    // Balance, Receive and Send showing item 3's rescan text and item 4's
    // run line (the navigate hook: their screens are not reachable from step
    // 6 while a run is in progress).
    for (held, item) in [
        (Held::Rescan, "item 3's rescan text"),
        (Held::Import, "item 4's run line"),
    ] {
        for (screen_name, r) in [("Balance", Route::Dashboard), ("Send", Route::RoundSend)] {
            let (app, sc, clock, go) = held_run(held);
            let b = app.global::<BalanceBridge>();
            match r {
                Route::Dashboard => b.invoke_opened(),
                _ => b.invoke_send_opened(),
            }
            app.global::<ShellBridge>().invoke_navigate(r);
            let rescan = held == Held::Rescan;
            assert_eq!(
                common::shows_line(
                    &app,
                    "Bitcoin Core is scanning the whole chain for this Refugium's wallet again, as you asked (hours without `-blockfilterindex=1`). Amounts and addresses show when it ends."
                ),
                rescan,
                "{screen_name}, {item}"
            );
            if !rescan {
                assert!(
                    common::shows_line(&app, "Amounts show when it ends."),
                    "{screen_name}, {item}"
                );
            }
            run(
                format!("in progress: {screen_name} showing {item}"),
                Case {
                    app,
                    sc,
                    clock,
                    elapsed: true,
                    go: Some(go),
                },
                &mut failures,
            );
        }
    }

    // ---- The source scan: no timer but the round's two, and the base's.
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let four = ["thread::sleep", "recv_timeout", "slint::Timer", "Timer::"];
    // FOLLOWUPS gui-plan-d24-r2-deferred-minors tests M-4 and
    // gui-plan-d24-r1 tests N-1: a timer reached without `Timer::`, and
    // `park_timeout`, `wait_timeout` (`Condvar`), `recv_deadline`.
    let wider = |l: &str| {
        four.iter().any(|p| l.contains(p))
            || word(l, "Timer")
            || [
                "TimerMode",
                "sleep(",
                "park_timeout",
                "wait_timeout",
                "recv_deadline",
            ]
            .iter()
            .any(|p| l.contains(p))
    };
    let mut entries: Vec<PathBuf> = Vec::new();
    walk(&src, &mut entries);
    entries.sort();
    let mut found_four = Vec::new();
    let mut found_wide = Vec::new();
    for p in &entries {
        let name = p
            .strip_prefix(&src)
            .unwrap()
            .display()
            .to_string()
            .replace('\\', "/");
        let text = std::fs::read_to_string(p).unwrap();
        let n4 = text
            .lines()
            .filter(|l| four.iter().any(|f| l.contains(f)))
            .count();
        let nw = text.lines().filter(|l| wider(l)).count();
        if n4 > 0 {
            found_four.push((name.clone(), n4));
        }
        if nw > 0 {
            found_wide.push((name, nw));
        }
    }
    // `sitting_spawn.rs` 1 (W2 A4): the 20 ms poll of the `mr sit` child's `try_wait`
    // in its start watch; a real process deadline the mock clock cannot drive.
    // `picker.rs` 3: `#[cfg(test)]` rows only (rw#160 review I1 off-thread bound, M1
    // panic row); production picker code has no timer.
    // `create_round/sitting.rs` 1 (four patterns) and 4 (wider patterns) (rw#152 H-12): the
    // hand-back watch's 1 s repeating `slint::Timer` (`WATCH_EVERY`), a real-file poll the
    // mock clock cannot drive. The four patterns hit its `Timer::default()` line; the wider
    // ones also hit the `use` line, the `watch_timer` field and the `TimerMode` start line.
    let base =
        |found: &[(String, usize)], child: usize, launcher: usize, sitting: usize| -> Vec<String> {
            found
                .iter()
                .filter(|(f, _)| f != "round_timers.rs")
                .filter(|(f, n)| {
                    !((f == "child.rs" && *n == child)
                        || (f == "launcher.rs" && *n == launcher)
                        || (f == "sitting_spawn.rs" && *n == 1)
                        || (f == "create_round/sitting.rs" && *n == sitting)
                        || (f == "picker.rs" && *n == 3))
                })
                .map(|(f, n)| format!("{f}: {n} timer lines"))
                .collect()
        };
    // `child.rs` 5 and `launcher.rs` 4 at b11fae88 (`scripts/plan-d23-timers.py`).
    let extra = base(&found_four, 5, 4, 1);
    if !extra.is_empty() {
        failures.push(format!(
            "timers under crates/mr-gui/src/ outside round_timers.rs and the base's (the four patterns): {extra:?}"
        ));
    }
    // The wider patterns at b11fae88: `child.rs` 6 and `launcher.rs` 4.
    let extra = base(&found_wide, 6, 4, 4);
    if !extra.is_empty() {
        failures.push(format!(
            "timers under crates/mr-gui/src/ outside round_timers.rs and the base's (the wider patterns): {extra:?}"
        ));
    }
    let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("ui");
    let mut slints = Vec::new();
    walk(&ui, &mut slints);
    let mut help_timers = 0;
    for p in slints {
        let text = std::fs::read_to_string(&p).unwrap_or_default();
        for (i, l) in text.lines().enumerate() {
            let code = l.split("//").next().unwrap_or("");
            if let Some(at) = code.find("Timer")
                && word(code, "Timer")
                && code[at + "Timer".len()..].trim_start().starts_with('{')
            {
                // C9-10 item 3 (help.slint): the definition card's 500 ms pointer rest and the
                // 150 ms pause before it closes. Slint's own timers: `mock_elapsed_time` drives
                // them, and they make no call.
                if p.ends_with("help.slint") {
                    help_timers += 1;
                    continue;
                }
                failures.push(format!("{}:{}: a Slint Timer element", p.display(), i + 1));
            }
        }
    }

    if help_timers != 2 {
        failures.push(format!(
            "help.slint holds {help_timers} Timer elements, not 2"
        ));
    }

    // 57: C2's SP-19 dropped the two legacy Receive-screen cases (59 before).
    assert_eq!(ran.len(), 57, "the cases that ran: {ran:#?}");
    assert!(
        failures.is_empty(),
        "{} of {} cases failed:\n{}",
        failures.len(),
        ran.len(),
        failures.join("\n")
    );
}

// ---- Rows added by the implementer ---------------------------------------------

/// Added row (FOLLOWUPS `gui-plan-d23-r1-deferred-minors` tests M-1): the
/// seed rule on every field of every round screen (UI §4.6.1 "No other
/// field takes a seed"), each refused and cleared with the rule's text.
/// Secret-handling class: it never gates (operator ruling 2026-08-27).
#[test]
fn round_fields_take_seed_rule() {
    let mut failures = Vec::new();
    let mut fields: Vec<String> = Vec::new();
    tour(|name, app| {
        // Send's fields are tried at "Send"; an edit on the Review would
        // drop the PSBT the tour saves next (§12.3 Build).
        if name == "Send, a Review" {
            return;
        }
        let inputs: Vec<ElementHandle> = ElementHandle::find_by_element_type_name(app, "TextInput")
            .filter(|e| e.accessible_role() == Some(AccessibleRole::TextInput))
            .filter(|e| e.accessible_enabled() != Some(false))
            .collect();
        for e in inputs {
            let label = e.accessible_label().unwrap_or_default().to_string();
            let old = e.accessible_value().unwrap_or_default();
            e.set_accessible_value(SEED_WORDS);
            let now = e.accessible_value().unwrap_or_default();
            if !now.is_empty() {
                failures.push(format!("{name}: {label:?} kept {now:?}"));
            }
            if !has_label(app, SEED_TEXT) {
                failures.push(format!("{name}: {label:?} shows no seed-rule text"));
            }
            e.set_accessible_value(old);
            fields.push(format!("{name}: {label}"));
        }
    });
    for want in [
        "Node screen, Synced: Port",
        "Node screen, Synced: Cookie file",
        "Create step 2: Name",
        "Create, the save dialog: ",
        "Restore step 2: Refugium plate strings",
        "Restore step 3: Key plate",
        "Restore step 4: Seat check",
        "Send: ",
        "Send, the save dialog: ",
    ] {
        assert!(
            fields.iter().any(|f| f.starts_with(want)),
            "no field tried on {want:?}: {fields:#?}"
        );
    }
    assert!(
        failures.is_empty(),
        "fields that take seed words:\n{}",
        failures.join("\n")
    );
}

/// Added row (FOLLOWUPS `gui-d23-1-whole-diff-deferred-minors` M-4, which
/// names D23-8 its backstop): the panel "What mr printed" at the widget
/// (UI §4.1.1): a `mr: ` line also shows at the panel's top as an amber
/// notice with its warning icon, a `warning: ` line has the amber icon, a
/// plain line has none, and the lines are selectable text (one read-only
/// text input holding them all, not labels: walk1 I-1).
#[test]
fn mr_panel_widget_lines() {
    use mr_gui::ui::RoundPartsWindow;
    use refugium_view::mr_panel::{LegendContext, Panel};
    init();
    let w = RoundPartsWindow::new().unwrap();
    w.window().set_size(slint::LogicalSize::new(900.0, 900.0));
    mr_gui::round_fields::install(&w, Rc::new(mr_gui::clipboard::SystemClipboard::default()));
    let panel = Panel::new(
        "set id: 881b843e8775d317\n",
        "",
        "warning: key @0 alone spends now\nmr: no --keys\n",
    );
    w.set_panel(mr_gui::round_fields::panel_view(
        &panel,
        LegendContext::Default,
    ));
    w.show().unwrap();
    let boxes = |type_name: &str| -> Vec<(f32, f32, f32, f32)> {
        ElementHandle::find_by_element_type_name(&w, type_name)
            .map(|e| {
                let p = e.absolute_position();
                let s = e.size();
                (p.x, p.y, s.width, s.height)
            })
            .collect()
    };
    let inside = |outer: (f32, f32, f32, f32), inner: (f32, f32, f32, f32)| {
        inner.0 >= outer.0 - 0.5
            && inner.1 >= outer.1 - 0.5
            && inner.0 + inner.2 <= outer.0 + outer.2 + 0.5
            && inner.1 + inner.3 <= outer.1 + outer.3 + 0.5
    };
    let icons = boxes("Icon");
    let bx = |e: &ElementHandle| {
        let p = e.absolute_position();
        let s = e.size();
        (p.x, p.y, s.width, s.height)
    };
    // The lines: one selectable text, in order, verbatim.
    let lines = [
        "set id: 881b843e8775d317",
        "warning: key @0 alone spends now",
        "mr: no --keys",
    ];
    let text = lines.join("\n");
    let e = ElementHandle::find_by_accessible_label(&w, &text)
        .find(|e| e.type_name().as_deref() == Some("TextInput"))
        .expect("the lines are one selectable text");
    assert_eq!(e.accessible_read_only(), Some(true), "read-only");
    assert_eq!(e.accessible_value().as_deref(), Some(text.as_str()));
    let text_box = bx(&e);
    // The warning icon on the `warning: ` line's band only: a band per
    // line, top to bottom.
    let rows = boxes("PanelRow");
    assert_eq!(rows.len(), lines.len(), "a band per line");
    let mut line_boxes = Vec::new();
    for (line, row) in lines.iter().zip(&rows) {
        let has_icon = icons.iter().any(|i| inside(*row, *i));
        assert_eq!(
            has_icon,
            line.starts_with("warning: "),
            "{line:?}: the amber warning icon"
        );
        line_boxes.push((line, *row));
    }
    assert!(
        (rows[0].1 - text_box.1).abs() < 0.5,
        "the bands start at the text's top"
    );
    // The `mr: ` line at the panel's top: an amber notice with its icon,
    // above the panel's lines.
    let notices = boxes("SelectableNotice");
    let top = ElementHandle::find_by_accessible_label(&w, "mr: no --keys")
        .find(|e| e.type_name().as_deref() == Some("TextInput"))
        .expect("the failure line at the panel's top");
    let tb = bx(&top);
    let notice = notices
        .iter()
        .find(|n| inside(**n, tb))
        .expect("the failure line is an amber notice (SelectableNotice)");
    assert!(
        icons.iter().any(|i| inside(*notice, *i)),
        "the notice's warning icon"
    );
    let first_line = line_boxes.iter().map(|(_, b)| b.1).fold(f32::MAX, f32::min);
    assert!(tb.1 < first_line, "the notice is above the panel's lines");
}

/// Whether `word` occurs in `line` as a whole word (`\bword\b`).
fn word(line: &str, word: &str) -> bool {
    let b = line.as_bytes();
    let is_w = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut from = 0;
    while let Some(at) = line[from..].find(word) {
        let s = from + at;
        let e = s + word.len();
        let before = s == 0 || !is_w(b[s - 1]);
        let after = e >= b.len() || !is_w(b[e]);
        if before && after {
            return true;
        }
        from = e;
    }
    false
}

/// Every file under `dir`.
fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            walk(&p, out);
        } else {
            out.push(p);
        }
    }
}

// ---- walk1 I-1, M-1 to M-3: the signet walk's fixes --------------------------

/// The window sizes the walk's keyboard reach is checked at: the walk's
/// 1512 x 1230, the narrow window the keyboard-reach tests use
/// (`mr_gui::screenshot::NARROW`, tests/scroll.rs), and the AppWindow's own
/// minimum, 360 x 560 (walk1-im STOP 2; added with walk1 N-8, which stacks
/// the step rail above the page on a narrow window).
const WALK1_SIZES: [(f32, f32); 3] = [(1512.0, 1230.0), (720.0, 1080.0), (MIN_W, MIN_H)];

/// The AppWindow's minimum size (`min-width`, `min-height`, ui/shell.slint).
const MIN_W: f32 = 360.0;
const MIN_H: f32 = 560.0;

/// The scrolled content's area: below the flow's header, above the footer.
fn content_area(app: &AppWindow) -> Result<(f32, f32), String> {
    let edge = |name: &str| {
        ElementHandle::find_by_element_type_name(app, name)
            .next()
            .ok_or_else(|| format!("no {name} on {:?}", route(app)))
    };
    let h = edge("StartFlowHeader")?;
    let top = h.absolute_position().y + h.size().height;
    let bottom = edge("Footer")?.absolute_position().y;
    Ok((top, bottom))
}

/// Run the window's queued work once (a `changed` handler included).
fn pump_once() {
    slint::quit_event_loop().unwrap();
    slint::run_event_loop_until_quit().unwrap();
}

/// Tab from the window's start until the ring is on `target`. Returns the
/// labels focused, in order, ending with `target`, and each Tab whose ring
/// was not in view (inside the content area; for a stop taller than that
/// area, its top inside it).
/// The labels Tab reached, the rings found out of view, and which stops
/// were selectable blocks.
type TabWalk = (Vec<String>, Vec<String>, Vec<bool>);

fn tab_until(app: &AppWindow, target: &str, max: usize) -> Result<TabWalk, String> {
    let mut seen = Vec::new();
    let mut out_of_view = Vec::new();
    // Whether each stop is a selectable block (a read-only text input).
    let mut blocks = Vec::new();
    for _ in 0..max {
        common::tab(app.window());
        pump_once();
        pump_once();
        let n = focused(app)
            .map_err(|e| format!("after Tab {}: {e}; seen {seen:?}", seen.len() + 1))?;
        let (top, bottom) = content_area(app)?;
        let ring = common::focus_rings(app)[0];
        // The header's controls (Back to start and the header Save) never
        // scroll: they are always in view.
        let in_header_save = ElementHandle::find_by_element_id(app, "StartFlowHeader::header-save")
            .next()
            .is_some_and(|e| {
                let (p, z) = (e.absolute_position(), e.size());
                n.x >= p.x - 0.5
                    && n.y >= p.y - 0.5
                    && n.x + n.w <= p.x + z.width + 0.5
                    && n.y + n.h <= p.y + z.height + 0.5
            });
        let off = if ring.3 > bottom - top {
            ring.1 < top - 0.5 || ring.1 > bottom - 40.0
        } else {
            ring.1 < top - 0.5 || ring.1 + ring.3 > bottom + 0.5
        };
        if n.label != "Back to start" && !in_header_save && off {
            out_of_view.push(format!(
                "Tab {}: the ring on {:?} at {ring:?} is outside the content area {top}..{bottom}",
                seen.len() + 1,
                n.label
            ));
        }
        seen.push(n.label.clone());
        blocks.push(n.role == AccessibleRole::Text && n.type_name == "TextInput");
        if n.label == target {
            return Ok((seen, out_of_view, blocks));
        }
    }
    Err(format!(
        "{target:?} not reached in {max} Tabs; seen {seen:?}"
    ))
}

/// Create step 4 Minted with UI §8.3's example card, on a fresh window.
fn minted_example() -> AppWindow {
    let sc = ScriptedCore::new().synced(now());
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    create_step4(&app);
    sc.reply(Method::GetBlockchainInfo, tip());
    press(&app, "Mint");
    pump_until(&app, "the Mint", idle);
    let c = app.global::<CreateBridge>();
    assert!(c.get_minted(), "not Minted: {}", c.get_job_text());
    assert_eq!(c.get_set_id(), "881b843e8775d317", "the §8.3 example card");
    // T24 holds the keyboard (SL-E36): the page under it is reached after "Not now".
    if !app
        .global::<SaveLoadBridge>()
        .get_mint_question()
        .is_empty()
    {
        press(&app, "Not now");
    }
    app
}

/// Restore step 5 Checked with the restore set, on a fresh window.
fn checked_restore_set() -> AppWindow {
    let sc = ScriptedCore::new().synced(now());
    add_check(&sc);
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    checked(&app);
    app
}

#[test]
fn walk1_i1_save_by_tab_from_copy_all() {
    let mut failures = Vec::new();
    // Walk-2 PR 3 [D24-E27]: "Keep a copy" stands above Minted's "Show
    // details", so Tab reaches Save before any "Copy all", even with the
    // panel open.
    for (w, h) in WALK1_SIZES {
        let app = minted_example();
        app.global::<CreateBridge>()
            .invoke_toggle_details("minted".into());
        app.window().set_size(slint::LogicalSize::new(w, h));
        pump_once();
        match tab_until(&app, "Save as text file…", 400) {
            Ok((seen, out_of_view, _)) => {
                if seen.iter().any(|l| l == "Copy all") {
                    failures.push(format!(
                        "Create step 4 at {w}x{h}: \"Copy all\" before Save: {seen:?}"
                    ));
                }
                if !out_of_view.is_empty() {
                    failures.push(format!(
                        "Create step 4 at {w}x{h}: rings out of view: {out_of_view:?}"
                    ));
                }
            }
            Err(e) => failures.push(format!("Create step 4 at {w}x{h}: {e}")),
        }
    }
    assert!(
        failures.is_empty(),
        "\"Save as text file…\" by Tab from \"Copy all\" (UI §5.5, §8.3):\n{}",
        failures.join("\n")
    );
}

#[test]
fn walk1_i1_watch_by_tab_from_copy_all() {
    let mut failures = Vec::new();
    // [W3a-E2] "Watch this Refugium" stands above "Show details", so Tab
    // reaches it before any "Copy all", even with the panels open.
    for (w, h) in WALK1_SIZES {
        let app = checked_restore_set();
        app.window().set_size(slint::LogicalSize::new(w, h));
        app.global::<RestoreBridge>().set_details_open(true);
        pump_once();
        match tab_until(&app, "Watch this Refugium", 400) {
            Ok((seen, out_of_view, _)) => {
                if seen.iter().any(|l| l == "Copy all") {
                    failures.push(format!(
                        "Restore step 5 at {w}x{h}: \"Copy all\" before Watch: {seen:?}"
                    ));
                }
                if !out_of_view.is_empty() {
                    failures.push(format!(
                        "Restore step 5 at {w}x{h}: rings out of view: {out_of_view:?}"
                    ));
                }
            }
            Err(e) => failures.push(format!("Restore step 5 at {w}x{h}: {e}")),
        }
    }
    assert!(
        failures.is_empty(),
        "\"Watch this Refugium\" by Tab before any \"Copy all\" (UI §5.5, §12.1):\n{}",
        failures.join("\n")
    );
}

/// The panel's lines in one read-only text input, the warning icon on the
/// `warning: ` line's band, at that line's height (walk1 I-1).
#[test]
fn walk1_i1_panel_text_and_icons() {
    use mr_gui::ui::RoundPartsWindow;
    use refugium_view::mr_panel::{LegendContext, Panel};
    init();
    let w = RoundPartsWindow::new().unwrap();
    w.window().set_size(slint::LogicalSize::new(420.0, 900.0));
    mr_gui::round_fields::install(&w, Rc::new(mr_gui::clipboard::SystemClipboard::default()));
    // A token with no space in it, longer than the panel is wide (mr's
    // `printf` lines carry one), and a long warning line.
    let token = format!(
        "printf '%s\\n' '[{}]'",
        "{\"desc\":\"wsh(pk(tpubD6NzVbkrYhZ4X))\"},".repeat(12)
    );
    let long = "warning: key @0 alone spends now; the heir's key spends from height 1,260,000 \
                (about 2042-10-04) and every later epoch of this card";
    let panel = Panel::new(
        &format!("set id: 881b843e8775d317\ncard digest: e453a45deb8c4ca4\n{token}\n"),
        "",
        &format!("{long}\nmr: no --keys\n"),
    );
    w.set_panel(mr_gui::round_fields::panel_view(
        &panel,
        LegendContext::Default,
    ));
    w.show().unwrap();
    let all = panel.copy_all();
    // The panel's lines' block (the top line's notice holds `mr: no --keys`
    // alone, its own block).
    let inputs: Vec<ElementHandle> = ElementHandle::find_by_element_type_name(&w, "TextInput")
        .filter(|e| {
            e.accessible_read_only() == Some(true)
                && e.accessible_value().as_deref() == Some(all.as_str())
        })
        .collect();
    assert_eq!(inputs.len(), 1, "one read-only text input for the panel");
    let input = &inputs[0];
    assert_eq!(input.accessible_value().as_deref(), Some(all.as_str()));
    // Inside the window: nothing pushes the panel wider than it.
    let right = input.absolute_position().x + input.size().width;
    assert!(
        right <= 420.5,
        "the panel's text reaches x = {right}, past the window"
    );
    let bands: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(&w, "PanelRow").collect();
    assert_eq!(bands.len(), 5, "a band per line");
    // The bands stack over the text input, line by line: together exactly
    // its height, so each band's top is its line's top.
    let ip = input.absolute_position();
    let total: f32 = bands.iter().map(|b| b.size().height).sum();
    assert!(
        (total - input.size().height).abs() < 0.5,
        "the bands' heights {total} vs the text's {}",
        input.size().height
    );
    assert!((bands[0].absolute_position().y - ip.y).abs() < 0.5);
    // The token and the long warning line wrap at this width: their bands
    // are taller.
    assert!(
        bands[2].size().height > bands[0].size().height * 3.0,
        "the token wraps"
    );
    assert!(
        bands[3].size().height > bands[0].size().height * 1.5,
        "the long line wraps"
    );
    let icons: Vec<(f32, f32)> = ElementHandle::find_by_element_type_name(&w, "Icon")
        .map(|e| (e.absolute_position().y, e.size().height))
        .collect();
    for (i, b) in bands.iter().enumerate() {
        let (y, h) = (b.absolute_position().y, b.size().height);
        let has = icons
            .iter()
            .any(|(iy, ih)| *iy >= y - 0.5 && iy + ih <= y + h + 0.5);
        assert_eq!(has, i == 3, "band {i}: the amber warning icon");
    }
}

/// The stop after `n` in tree order (the Tab order on these screens).
fn stop_after(app: &AppWindow, n: &Node) -> Node {
    let all = stops(app);
    let i = all
        .iter()
        .position(|s| key_of(s) == key_of(n))
        .unwrap_or_else(|| panic!("{n:?} is not a stop"));
    all[(i + 1) % all.len()].clone()
}

#[test]
fn walk1_m1_pick_keeps_focus() {
    // Create step 2, one row: tick a role, tick a seed letter and pick the
    // heir's card, each with Space; the focus stays on that control, and
    // Tab goes on to the same row's next stop.
    let sc = ScriptedCore::new().synced(now());
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    to_start(&app);
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    let b = app.global::<CreateBridge>();
    b.invoke_choose_preset("owner-heir".into());
    assert!(b.invoke_open_step(2));
    let mut failures = Vec::new();
    for (label, role) in [
        ("Heir", AccessibleRole::Checkbox),
        ("B", AccessibleRole::Checkbox),
        ("Open", AccessibleRole::Tab),
    ] {
        let mut before = None;
        for _ in 0..200 {
            common::tab(app.window());
            match focused(&app) {
                Ok(n) if n.label == label && n.role == role => {
                    before = Some(n);
                    break;
                }
                Ok(_) => {}
                Err(e) => panic!("Tab to {label:?}: {e}"),
            }
        }
        let before = before.unwrap_or_else(|| panic!("Tab never reached {label:?}"));
        common::press(app.window(), " ");
        pump_for(Duration::from_millis(20));
        // The row's controls may move (its token appears with its role), so
        // the control is told by its label and role.
        let now = match focused(&app) {
            Ok(n) if n.label == before.label && n.role == before.role => n,
            other => {
                failures.push(format!("Space on {label:?}: the focus is now {other:?}"));
                continue;
            }
        };
        let next = stop_after(&app, &now);
        common::tab(app.window());
        match focused(&app) {
            Ok(n) if key_of(&n) == key_of(&next) => {}
            other => failures.push(format!(
                "Tab after Space on {label:?}: {other:?}, not the row's next stop {:?}",
                next.label
            )),
        }
    }
    let row = slint::Model::row_data(&b.get_rows(), 0).unwrap();
    assert!(row.is_heir, "the row took the role Heir");
    assert!(
        failures.is_empty(),
        "keyboard focus after a pick (UI §5.5, walk1 M-1):\n{}",
        failures.join("\n")
    );
}

const RUN_LINE: &str = "Bitcoin Core is setting up this Refugium's wallet. Restore's Refugium plate, key plates and seat checks can change when it ends.";
const RUN_WAITS_LINE: &str = "Refugium Wallet is waiting for your answer about Bitcoin Core's wallet file: open Restore, step 6, and press 'Create the wallet' or 'Back'. Restore's Refugium plate, key plates and seat checks can change after that.";

/// Restore at item 3's screen (the wallet file), the run waiting for the
/// holder's answer.
fn at_wallet_file(sc: &ScriptedCore) -> AppWindow {
    add_check(sc);
    sc.reply(Method::ListWallets, json!([]));
    sc.reply(Method::ListWalletDir, json!({ "wallets": [] }));
    let app = app_with(sc, &TestClock::default());
    start_up(&app);
    checked(&app);
    press(&app, "Watch this Refugium");
    pump_until(&app, "the wallet-file screen", |a| {
        a.global::<RestoreBridge>().get_s6_kind() == 2
    });
    app
}

#[test]
fn walk1_m2_wallet_file_wait_line() {
    let sc = ScriptedCore::new().synced(now());
    let app = at_wallet_file(&sc);
    let r = app.global::<RestoreBridge>();
    let mut failures = Vec::new();
    // Steps 2 to 4 (row E2): their fields disabled, with the run's waiting
    // line (D24-E5), never "Bitcoin Core is setting up …".
    for step in [2, 3, 4] {
        assert!(r.invoke_open_step(step));
        if r.get_inputs_enabled() {
            failures.push(format!("step {step}: the fields are enabled"));
        }
        if r.get_inputs_reason() != RUN_WAITS_LINE || !has_label(&app, RUN_WAITS_LINE) {
            failures.push(format!(
                "step {step}: the line is {:?}",
                r.get_inputs_reason()
            ));
        }
        if has_label(&app, RUN_LINE) {
            failures.push(format!(
                "step {step}: shows \"Bitcoin Core is setting up …\""
            ));
        }
    }
    // Step 5's Check and the Node screen's Connect: the same line.
    assert!(r.invoke_open_step(5));
    if r.get_check_reason() != RUN_WAITS_LINE {
        failures.push(format!("Check: {:?}", r.get_check_reason()));
    }
    if app.global::<NodeBridge>().get_job_line() != RUN_WAITS_LINE {
        failures.push(format!(
            "the Node screen: {:?}",
            app.global::<NodeBridge>().get_job_line()
        ));
    }
    // "Back" at the wallet-file screen (row E8): the run ends, the line goes.
    assert!(r.invoke_open_step(6));
    press(&app, "Back");
    assert_eq!(r.get_s6_kind(), 0, "Watch this Refugium again");
    assert!(r.invoke_open_step(2));
    if !r.get_inputs_enabled() || !r.get_inputs_reason().is_empty() {
        failures.push(format!(
            "after Back: enabled {}, line {:?}",
            r.get_inputs_enabled(),
            r.get_inputs_reason()
        ));
    }
    assert!(
        failures.is_empty(),
        "a run waiting at the wallet-file screen (walk1 M-2, D24-E5):\n{}",
        failures.join("\n")
    );
}

#[test]
fn walk1_m3_disabled_buttons_accessible_state() {
    // Each button the walk found, disabled and then enabled; the testing
    // backend reads what Slint puts in its AccessKit tree
    // (tests/atspi_state.rs checks the AT-SPI side).
    let sc = ScriptedCore::new().synced(now());
    add_check(&sc);
    sc.reply(Method::ListWallets, json!([]));
    sc.reply(Method::ListWalletDir, json!({ "wallets": [] }));
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    let mut failures = Vec::new();
    let mut want = |app: &AppWindow, label: &str, enabled: bool, when: &str| match by_role(
        app,
        AccessibleRole::Button,
        label,
    ) {
        Some(e) if e.accessible_enabled() == Some(enabled) => {}
        Some(e) => failures.push(format!(
            "{label:?} {when}: accessible enabled {:?}, want {enabled}",
            e.accessible_enabled()
        )),
        None => failures.push(format!("{label:?} {when}: no such button")),
    };
    create_step4(&app);
    want(&app, "Mint", true, "with the keys given");
    restore_step5(&app);
    want(&app, "Watch this Refugium", false, "before a Check");
    want(&app, "Check", true, "before a Check");
    press(&app, "Check");
    pump_until(&app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_watch_enabled()
    });
    want(&app, "Watch this Refugium", true, "after a Check");
    press(&app, "Watch this Refugium");
    pump_until(&app, "the wallet-file screen", |a| {
        a.global::<RestoreBridge>().get_s6_kind() == 2
    });
    let r = app.global::<RestoreBridge>();
    assert!(r.invoke_open_step(5));
    want(&app, "Check", false, "while the run waits");
    // FIX file workflow D2: one work per window, so Create cannot be filled while the Restore
    // run waits; the New question's "Close without saving" discards the waiting run and gives
    // back its node job lock (review rw#149 I-1), so Restore's Check works again and Create's
    // Mint is enabled once Create is filled.
    restore_step5(&app);
    want(&app, "Check", true, "after the waiting run was discarded");
    create_step4(&app);
    let c = app.global::<CreateBridge>();
    want(&app, "Mint", true, "after the run ended");
    sc.reply(Method::GetBlockchainInfo, tip());
    press(&app, "Mint");
    pump_until(&app, "the Mint", idle);
    assert!(c.get_minted(), "not Minted: {}", c.get_job_text());
    want(&app, "Print…", false, "on a Minted card");
    want(&app, "Save as text file…", true, "on a Minted card");
    assert!(
        failures.is_empty(),
        "disabled buttons report disabled (UI §5.5, walk1 M-3):\n{}",
        failures.join("\n")
    );
}

// ---- walk1 N-1 to N-8: the signet walk's Nits ----------------------------------

/// The open step's heading (`Section`): exactly one on screen.
fn step_heading(app: &AppWindow) -> Result<ElementHandle, String> {
    let mut found: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(app, "PageTitle").collect();
    if found.len() != 1 {
        return Err(format!(
            "{} step headings in view (none: the page is scrolled past it)",
            found.len()
        ));
    }
    Ok(found.remove(0))
}

/// The open step's heading is `title`, at the top of the page: inside the
/// content area, within 40 px of its top (the page's padding).
fn opens_at_top(app: &AppWindow, title: &str) -> Result<(), String> {
    // The window runs its change handlers (a step's `changed`) once per
    // event loop turn; the testing backend's mock time runs them here.
    i_slint_backend_testing::mock_elapsed_time(Duration::ZERO);
    pump_once();
    let h = step_heading(app)?;
    let label = h.accessible_label().unwrap_or_default().to_string();
    if label != title {
        return Err(format!("the step heading is {label:?}, not {title:?}"));
    }
    let kickers: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(app, "StepKicker").collect();
    if kickers.len() != 1 {
        return Err(format!("{} step kickers in view", kickers.len()));
    }
    let (top, _) = content_area(app)?;
    let y = kickers[0].absolute_position().y;
    if y < top - 0.5 || y > top + 40.0 {
        return Err(format!(
            "{title:?} opens with its kicker at y {y}, the page's top at {top}"
        ));
    }
    Ok(())
}

/// Tab to `label`, scrolling the page to it (the walk's way to the bottom
/// of a long step).
fn tab_to(app: &AppWindow, label: &str) -> Result<(), String> {
    tab_until(app, label, 400).map(|_| ())
}

/// The window sizes the walk's Nits are checked at: a short window, so a
/// long step scrolls; a mid width, where amber notices measured a line short
/// left Create step 4 Minted's "Continue" out of reach (walk1 N-8); and the
/// AppWindow's minimum size.
const N_SIZES: [(f32, f32); 3] = [(1512.0, 700.0), (1000.0, 700.0), (MIN_W, MIN_H)];

#[test]
fn walk1_n1_steps_open_at_top() {
    // walk1 N-1: Create step 5 opened at step 4's scroll position. Every
    // step of Create and Restore opens with its first line at the page's
    // top, whether opened by Continue (pressed with Space after Tab, as in
    // the walk) or by the step rail (`open-step`, which the rail calls).
    let mut failures = Vec::new();
    for (w, h) in N_SIZES {
        let at = format!("{w}x{h}");
        let app = minted_example();
        app.window().set_size(slint::LogicalSize::new(w, h));
        let c = app.global::<CreateBridge>();
        let r = (|| {
            tab_to(&app, "Continue to Plate plan")?;
            common::press(app.window(), " ");
            opens_at_top(&app, "What each kit gets")
                .map_err(|e| format!("Continue to step 5: {e}"))?;
            assert!(c.invoke_open_step(4));
            tab_to(&app, "Continue to Plate plan")?;
            assert!(c.invoke_open_step(2));
            opens_at_top(&app, "Who holds each seat?").map_err(|e| format!("rail to step 2: {e}"))
        })();
        if let Err(e) = r {
            failures.push(format!("Create at {at}: {e}"));
        }

        let app = checked_restore_set();
        app.window().set_size(slint::LogicalSize::new(w, h));
        // [W3a-E2] With mr's panels folded step 5 does not scroll here.
        app.global::<RestoreBridge>().set_details_open(true);
        pump_once();
        let rb = app.global::<RestoreBridge>();
        let r = (|| {
            tab_to(&app, "Back")?;
            assert!(rb.invoke_open_step(3));
            opens_at_top(&app, "Key plates").map_err(|e| format!("rail to step 3: {e}"))?;
            assert!(rb.invoke_open_step(4));
            tab_to(&app, "Continue")?;
            common::press(app.window(), " ");
            opens_at_top(&app, "Check").map_err(|e| format!("Continue to step 5: {e}"))
        })();
        if let Err(e) = r {
            failures.push(format!("Restore at {at}: {e}"));
        }
    }

    // First open (whole-diff r1 I-1): a screen is created with its step
    // already set (Create at 1; Restore at 2 when Synced), so no step change
    // runs. The window is sized first, then the screen opened from the start
    // screen. Tab then reaches the step's first control with every ring in
    // view, clear of the status bar.
    for (w, h) in NARROW_SIZES {
        let at = format!("{w}x{h}");
        let sc = ScriptedCore::new().synced(now());
        let app = app_with(&sc, &TestClock::default());
        start_up(&app);
        app.window().set_size(slint::LogicalSize::new(w, h));
        to_start(&app);
        by_label(&app, "Create a Refugium").invoke_accessible_default_action();
        assert_eq!(app.global::<CreateBridge>().get_step(), 1, "Create at {at}");
        let r = opens_at_top(&app, "Who can spend, and when?")
            .map_err(|e| format!("first open: {e}"))
            .and_then(|()| tab_in_view(&app, "Guided"));
        if let Err(e) = r {
            failures.push(format!("Create at {at}: {e}"));
        }
        to_start(&app);
        by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
        assert_eq!(
            app.global::<RestoreBridge>().get_step(),
            2,
            "Restore at {at}"
        );
        let r = opens_at_top(&app, "Refugium plate")
            .map_err(|e| format!("first open: {e}"))
            .and_then(|()| tab_in_view(&app, refugium_view::restore::texts::CARD_LABEL));
        if let Err(e) = r {
            failures.push(format!("Restore at {at}: {e}"));
        }
    }

    // Crossing the narrow threshold on an open, scrolled step (whole-diff r1
    // I-1): from 1512 x 700 to each narrow size, and back.
    for (w, h) in NARROW_SIZES {
        let at = format!("{w}x{h}");
        let app = minted_example();
        if let Err(e) = crossings(&app, (w, h), "Check, then mint the Refugium") {
            failures.push(format!("Create, 1512x700 and {at}: {e}"));
        }
        let app = checked_restore_set();
        // [W3a-E2] With mr's panels folded step 5 does not scroll at 1512x700.
        app.global::<RestoreBridge>().set_details_open(true);
        pump_once();
        if let Err(e) = crossings(&app, (w, h), "Check") {
            failures.push(format!("Restore, 1512x700 and {at}: {e}"));
        }
    }
    // A step the holder has scrolled stays scrolled when the window resizes
    // without crossing the threshold, though the stacked rail rewraps and
    // the step's top moves.
    let app = minted_example();
    app.window().set_size(slint::LogicalSize::new(959.0, 625.0));
    let r = opens_at_top(&app, "Check, then mint the Refugium")
        .and_then(|()| scroll_down(&app, (959.0, 625.0), "Check, then mint the Refugium"))
        .and_then(|()| {
            app.window().set_size(slint::LogicalSize::new(MIN_W, MIN_H));
            match opens_at_top(&app, "Check, then mint the Refugium") {
                Ok(()) => Err("the scrolled step jumped back to its top".to_owned()),
                Err(_) => Ok(()),
            }
        });
    if let Err(e) = r {
        failures.push(format!("Create, scrolled at 959x625, then 360x560: {e}"));
    }
    assert!(
        failures.is_empty(),
        "each step opens at its top (walk1 N-1):\n{}",
        failures.join("\n")
    );
}

/// Narrow windows (under `Theme.narrow-below`, 960 px, where the step rail
/// stacks above the step): the AppWindow's minimum, and the widest narrow
/// width at a short height.
const NARROW_SIZES: [(f32, f32); 2] = [(MIN_W, MIN_H), (959.0, 625.0)];

/// The wide window the threshold crossings start from.
const WIDE: (f32, f32) = (1512.0, 700.0);

/// Tab to `label` with every ring on the way in view (inside the content
/// area, clear of the status bar).
fn tab_in_view(app: &AppWindow, label: &str) -> Result<(), String> {
    let (_, out_of_view, _) = tab_until(app, label, 400)?;
    if out_of_view.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "Tab to {label:?}: rings out of view: {out_of_view:?}"
        ))
    }
}

/// Scroll the page down with the wheel at a window of `size`, so the open
/// step's heading leaves the page's top.
fn scroll_down(app: &AppWindow, size: (f32, f32), title: &str) -> Result<(), String> {
    let at = slint::LogicalPosition::new(size.0 - 40.0, size.1 / 2.0);
    for _ in 0..10 {
        app.window().dispatch_event(WindowEvent::PointerScrolled {
            position: at,
            delta_x: 0.0,
            delta_y: -600.0,
        });
    }
    match opens_at_top(app, title) {
        Ok(()) => Err(format!(
            "{title:?} still at the page's top after scrolling down"
        )),
        Err(_) => Ok(()),
    }
}

/// The open step, scrolled down at 1512 x 700, opens at its top when the
/// window narrows to `narrow`; scrolled down again, it opens at its top when
/// the window widens back.
fn crossings(app: &AppWindow, narrow: (f32, f32), title: &str) -> Result<(), String> {
    app.window()
        .set_size(slint::LogicalSize::new(WIDE.0, WIDE.1));
    scroll_down(app, WIDE, title)?;
    app.window()
        .set_size(slint::LogicalSize::new(narrow.0, narrow.1));
    opens_at_top(app, title).map_err(|e| format!("narrowed: {e}"))?;
    scroll_down(app, narrow, title)?;
    app.window()
        .set_size(slint::LogicalSize::new(WIDE.0, WIDE.1));
    opens_at_top(app, title).map_err(|e| format!("widened: {e}"))
}

/// The page's nodes: every accessible node between the flow's header and
/// the status bar.
fn page_nodes(app: &AppWindow) -> Vec<Node> {
    let edge = |name: &str| ElementHandle::find_by_element_type_name(app, name).next();
    let top = edge("StartFlowHeader").map_or(0.0, |h| h.absolute_position().y + h.size().height);
    let bottom = edge("Footer").map_or(f32::MAX, |f| f.absolute_position().y);
    // Each node a round page holds, with that page's top and bottom: a page
    // (a `Flickable`) draws only what lies inside it (walk-2 PR 2, STOP 3).
    let mut held: Vec<(common::Node, f32, f32)> = Vec::new();
    for p in ElementHandle::find_by_element_type_name(app, "RoundPage") {
        let (py, ph) = (p.absolute_position().y, p.size().height);
        p.visit_descendants(|e| {
            if let Some(role) = e.accessible_role()
                && role != AccessibleRole::None
            {
                let (pos, size) = (e.absolute_position(), e.size());
                let n = common::Node {
                    role,
                    label: e.accessible_label().unwrap_or_default().to_string(),
                    value: String::new(),
                    description: String::new(),
                    x: pos.x,
                    y: pos.y,
                    w: size.width,
                    h: size.height,
                    type_name: String::new(),
                };
                held.push((n, py, py + ph));
            }
            std::ops::ControlFlow::<()>::Continue(())
        });
    }
    let same = |a: &common::Node, b: &common::Node| {
        a.role == b.role
            && a.label == b.label
            && (a.x - b.x).abs() < 0.01
            && (a.y - b.y).abs() < 0.01
            && (a.w - b.w).abs() < 0.01
            && (a.h - b.h).abs() < 0.01
    };
    common::dump(app)
        .into_iter()
        .filter(|n| {
            let (lo, hi) = held
                .iter()
                .find(|(h, _, _)| same(h, n))
                .map_or((top, bottom), |(_, pt, pb)| (top.max(*pt), bottom.min(*pb)));
            n.y >= lo - 0.5 && n.y + n.h <= hi + 0.5
        })
        .collect()
}

#[test]
fn walk1_n2_not_reachable_text_once_on_the_page() {
    // walk1 N-2: Node not reachable's text showed three times on Balance and
    // Receive. §4.2.1 puts it in place of every amount and address, and on
    // the status bar (ruling B), each with "Retry"; §12.2 has Refresh
    // "disabled with the text above", which is that same text, shown just
    // under it. So the page shows it once (in place of the amounts or the
    // address), Refresh carries it as its reason, and the status bar shows
    // it once; one Retry on the page and one on the status bar (both
    // required).
    let mut failures = Vec::new();
    let cases: [(&str, Then); 1] = [("Balance", lost_on_balance)];
    for (case, then) in cases {
        let (_sc, app) = watching_then(then);
        assert_eq!(state_name(&app), "Node not reachable", "{case}");
        let text = app.global::<NodeBridge>().get_state_text().to_string();
        let page = page_nodes(&app);
        let on_page = page
            .iter()
            .filter(|n| n.role == AccessibleRole::Text && n.label == text)
            .count();
        if on_page != 1 {
            failures.push(format!("{case}: the text {on_page} times on the page"));
        }
        let on_bar = bar_texts(&app).iter().filter(|t| **t == text).count();
        if on_bar != 1 {
            failures.push(format!("{case}: the text {on_bar} times on the status bar"));
        }
        match page
            .iter()
            .find(|n| n.role == AccessibleRole::Button && n.label == "Recheck balance")
        {
            Some(n) if n.description == text => {}
            other => failures.push(format!(
                "{case}: Refresh is not disabled with the text: {other:?}"
            )),
        }
        let retries = page
            .iter()
            .filter(|n| n.role == AccessibleRole::Button && n.label == "Retry")
            .count();
        if retries != 1 || bar_retry(&app).is_none() {
            failures.push(format!(
                "{case}: {retries} Retry on the page, {} on the status bar",
                usize::from(bar_retry(&app).is_some())
            ));
        }
    }

    // A held job (whole-diff r1 I-2): §12.2 "While another job runs, opening
    // reads nothing and Refresh is disabled with that job's line". That line
    // is not the text in place of the amounts or the address, so Refresh's
    // reason line stays on the page, once, beside Refresh's description.
    // (The Receive case went with the Receive screen: SP-19; the hand-out's held job is
    // screens_plan's C2 rows.)
    #[allow(clippy::single_element_loop)] // the loop body still serves a second job kind
    for (case, job) in [("Balance", JobKind::BalanceRead)] {
        let go_slot: Rc<std::cell::RefCell<Option<Go>>> = Rc::default();
        let g = go_slot.clone();
        let sc = to_watching_script(move |sc| {
            add_balance_read(sc);
            if job == JobKind::ReceiveRead {
                add_receive_read(sc);
            }
            *g.borrow_mut() = Some(sc.hold());
            add_balance_read(sc);
            add_receive_read(sc);
        });
        let go = go_slot.borrow_mut().take().unwrap();
        let app = app_with(&sc, &TestClock::default());
        start_up(&app);
        watching(&app);
        balance(&app);
        let nth = if job == JobKind::ReceiveRead {
            press(&app, "Receive");
            pump_until(&app, "Receive's read", idle);
            5
        } else {
            4
        };
        press(&app, "Recheck balance");
        let s2 = sc.clone();
        pump_until(&app, &format!("{case}: the held Refresh"), move |a| {
            s2.calls()
                .iter()
                .filter(|m| **m == Method::GetBlockchainInfo)
                .count()
                == nth
                && a.global::<NodeBridge>().get_job_running()
        });
        let line = job.line();
        let b = app.global::<BalanceBridge>();
        let in_place: Vec<String> = if job == JobKind::ReceiveRead {
            strings(b.get_recv_lines())
        } else {
            strings(b.get_lines())
        };
        assert_ne!(in_place.join("\n"), line, "{case}: the in-place text");
        let page = page_nodes(&app);
        match page
            .iter()
            .find(|n| n.role == AccessibleRole::Button && n.label == "Recheck balance")
        {
            Some(n) if n.description == line => {}
            other => failures.push(format!(
                "{case}, a held job: Refresh is not disabled with the job's line: {other:?}"
            )),
        }
        let shown = page
            .iter()
            .filter(|n| n.role == AccessibleRole::Text && n.label == line)
            .count();
        // SP-7: while its own read runs the button dims with no other text.
        let want = usize::from(job != JobKind::BalanceRead);
        if shown != want {
            failures.push(format!(
                "{case}, a held job: Recheck balance's reason line {line:?} {shown} times on the page"
            ));
        }
        drop(go);
        drop(app);
    }
    assert!(
        failures.is_empty(),
        "Node not reachable's text once on the page (walk1 N-2):\n{}",
        failures.join("\n")
    );
}

/// Pairs of the page's texts and controls that overlap (a wrapping text
/// measured short draws over what follows it). Nodes nested in one another
/// are not a pair.
fn page_overlaps(app: &AppWindow) -> Vec<String> {
    let nodes: Vec<Node> = page_nodes(app)
        .into_iter()
        .filter(|n| {
            (n.role == AccessibleRole::Text || INTERACTIVE.contains(&n.role))
                && n.w > 0.5
                && n.h > 0.5
        })
        .collect();
    let inside = |a: &Node, b: &Node| {
        a.x >= b.x - 0.5
            && a.y >= b.y - 0.5
            && a.x + a.w <= b.x + b.w + 0.5
            && a.y + a.h <= b.y + b.h + 0.5
    };
    let mut out = Vec::new();
    for (i, a) in nodes.iter().enumerate() {
        for b in &nodes[i + 1..] {
            if inside(a, b) || inside(b, a) {
                continue;
            }
            let dx = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x);
            let dy = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
            if dx > 0.5 && dy > 0.5 {
                out.push(format!(
                    "{:?} {:?} at ({}, {}) {}x{} overlaps {:?} {:?} at ({}, {}) {}x{}",
                    a.role,
                    a.label.chars().take(40).collect::<String>(),
                    a.x,
                    a.y,
                    a.w,
                    a.h,
                    b.role,
                    b.label.chars().take(40).collect::<String>(),
                    b.x,
                    b.y,
                    b.w,
                    b.h
                ));
            }
        }
    }
    out
}

#[test]
fn walk1_n3_text_clear_of_buttons() {
    // walk1 N-3: on Receive in U1, the text in place of the address drew over
    // its Retry and "Connect to your node". Balance, Receive and Send with
    // the node lost, at a wide and a narrow window, then every screen of the
    // tour (but its dialogs, which lie over the page): no text or control
    // overlaps another.
    let mut failures = Vec::new();
    let cases: [(&str, Then); 2] = [("Balance", lost_on_balance), ("Send", lost_on_send)];
    for (case, then) in cases {
        let (_sc, app) = watching_then(then);
        for (w, h) in [(1512.0, 1230.0), (600.0, 1230.0)] {
            app.window().set_size(slint::LogicalSize::new(w, h));
            pump_once();
            for o in page_overlaps(&app) {
                failures.push(format!("{case}, node lost, at {w}x{h}: {o}"));
            }
        }
    }
    tour(|name, app| {
        if name.contains("dialog") || name.contains("close question") {
            return;
        }
        for (w, h) in [(1512.0, 1230.0), (720.0, 1080.0)] {
            app.window().set_size(slint::LogicalSize::new(w, h));
            pump_once();
            for o in page_overlaps(app) {
                failures.push(format!("{name} at {w}x{h}: {o}"));
            }
        }
        app.window()
            .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    });
    assert!(
        failures.is_empty(),
        "texts and controls clear of each other (walk1 N-3):\n{}",
        failures.join("\n")
    );
}

/// The save dialog's path field fills the dialog: the dialog is 720 px wide,
/// or the window less 16 px each side when narrower, and the field is its
/// width less the dialog's padding (24 px each side) and the field's inset
/// (12 px each side). The field lies inside the window.
fn path_field_fills(app: &AppWindow, label: &str) -> Result<(), String> {
    pump_once();
    let win = app.window().size().to_logical(app.window().scale_factor());
    let f = by_role(app, AccessibleRole::TextInput, label)
        .ok_or_else(|| format!("no field {label:?}"))?;
    let (p, s) = (f.absolute_position(), f.size());
    let want = 720f32.min(win.width - 32.0) - 48.0 - 24.0;
    if s.width < want - 1.0 {
        return Err(format!(
            "the path field is {} px wide in a {}x{} window, not {want}",
            s.width, win.width, win.height
        ));
    }
    if p.x < -0.5 || p.x + s.width > win.width + 0.5 {
        return Err(format!(
            "the path field at x {}..{} leaves the window",
            p.x,
            p.x + s.width
        ));
    }
    Ok(())
}

#[test]
fn walk1_n4_save_dialog_path_field_fills() {
    // walk1 N-4: the save dialog's path field was about 200 px wide and cut
    // the default path off. Create's and Send's save dialogs (one Modal).
    let mut failures = Vec::new();
    for (w, h) in [(1512.0, 1230.0), (MIN_W, MIN_H)] {
        let app = minted_example();
        press(&app, "Save as text file…");
        let c = app.global::<CreateBridge>();
        assert!(c.get_save_open());
        app.window().set_size(slint::LogicalSize::new(w, h));
        if let Err(e) = path_field_fills(&app, c.get_save_field_label().as_str()) {
            failures.push(format!("Create at {w}x{h}: {e}"));
        }

        let (_sc, app) = watching_then(|sc, a| {
            add_balance_read(sc);
            balance(a);
            add_build(sc);
            send_filled(a);
            press(a, "Build PSBT");
            pump_until(a, "the Build", |a| {
                idle(a) && a.global::<SendBridge>().get_has_review()
            });
            press(a, "Save unsigned PSBT…");
        });
        let s = app.global::<SendBridge>();
        assert!(s.get_save_open());
        app.window().set_size(slint::LogicalSize::new(w, h));
        if let Err(e) = path_field_fills(&app, s.get_save_field_label().as_str()) {
            failures.push(format!("Send at {w}x{h}: {e}"));
        }
    }
    assert!(
        failures.is_empty(),
        "the save dialog's path field fills the dialog (walk1 N-4):\n{}",
        failures.join("\n")
    );
}

#[test]
fn walk1_n7_mint_reason_names_restores_card() {
    // walk1 N-7: during a Restore run, Create step 4's Mint is disabled with
    // the Run's line, whose "The card, plates and seat checks" read as the
    // card being minted. Erratum D24-E9: it names Restore's card.
    let (app, _sc, _clock, go) = held_run(Held::Import);
    create_steps_1_and_2(&app);
    let c = app.global::<CreateBridge>();
    assert!(c.invoke_open_step(3));
    c.invoke_edit_key(0, REC0.into());
    c.invoke_edit_key(1, REC1.into());
    assert!(c.invoke_open_step(4));
    pump_once();
    assert!(!c.get_mint_enabled(), "Mint during a run");
    assert_eq!(c.get_mint_reason().as_str(), RUN_LINE, "Mint's reason");
    let mint = by_role(&app, AccessibleRole::Button, "Mint").expect("Mint");
    assert_eq!(
        mint.accessible_description().unwrap_or_default().as_str(),
        RUN_LINE
    );
    assert!(RUN_LINE.contains("Restore's Refugium plate, key plates and seat checks"));
    drop(go);
}

#[test]
fn walk1_n8_every_screen_fits_minimum_window() {
    // walk1 N-8: at a tiled 1176 x 625 window Create step 1 pushed the status
    // bar off the window, and at the AppWindow's minimum (360 x 560) the
    // 280 px step rail left the page 80 px. Every screen of the tour, at both
    // sizes: the whole status bar in the window, nothing clipped in it; and,
    // at the same width in a window tall enough to show the whole page,
    // every control inside the window's width.
    let mut failures = Vec::new();
    tour(|name, app| {
        for (w, h) in [(MIN_W, MIN_H), (1176.0, 625.0)] {
            app.window().set_size(slint::LogicalSize::new(w, h));
            pump_once();
            if let Some(e) = bar_outside_window(app) {
                failures.push(format!("{name} at {w}x{h}: {e}"));
            } else {
                for c in bar_clipped(app) {
                    failures.push(format!("{name} at {w}x{h}: the bar clips {c}"));
                }
            }
            app.window().set_size(slint::LogicalSize::new(w, 40000.0));
            pump_once();
            for n in interactive(app) {
                if n.x < -0.5 || n.x + n.w > w + 0.5 {
                    failures.push(format!(
                        "{name} at width {w}: {:?} {:?} at x {}..{} leaves the window",
                        n.role,
                        n.label,
                        n.x,
                        n.x + n.w
                    ));
                }
            }
        }
        app.window()
            .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    });
    assert!(
        failures.is_empty(),
        "every screen fits the minimum window (walk1 N-8):\n{}",
        failures.join("\n")
    );
}

// ---- Walk-2 PR 2, S4: numerals, kickers, heads, type roles (D24-E18, D24-E19) ---

const C_TEXT: Color = Color::from_rgb_u8(0xE8, 0xF3, 0xFF);
const C_MUTED: Color = Color::from_rgb_u8(0xB7, 0xCB, 0xE4);
const C_CAPTION: Color = Color::from_rgb_u8(0x8F, 0xA8, 0xC8);
const C_AMBER: Color = Color::from_rgb_u8(0xF2, 0xB3, 0x5B);
const C_ON_FROST: Color = Color::from_rgb_u8(0x05, 0x21, 0x3F);
const SANS: &str = "IBM Plex Sans";
const MONO: &str = "IBM Plex Mono";
const CINZEL: &str = "Cinzel";
const ROMAN: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];

/// The flow and step of a tour window named "Create step N…" or "Restore
/// step N…".
fn step_of(name: &str) -> Option<(&'static str, u8)> {
    for flow in ["Create", "Restore"] {
        if let Some(rest) = name
            .strip_prefix(flow)
            .and_then(|r| r.strip_prefix(" step "))
        {
            let n = rest.chars().next()?.to_digit(10)?;
            return Some((flow, u8::try_from(n).ok()?));
        }
    }
    None
}

/// A text item's look: family, weight, pixel size, letter spacing, colour.
fn look_is(
    t: &common::TextItem,
    family: &str,
    weight: i32,
    size: f32,
    spacing: f32,
    color: Option<Color>,
) -> bool {
    t.family.as_deref() == Some(family)
        && t.weight.unwrap_or(400) == weight
        && (t.size.unwrap_or(0.0) - size).abs() < 0.01
        && (t.letter_spacing.unwrap_or(0.0) - spacing).abs() < 0.01
        && color.is_none_or(|c| c == t.color)
}

fn describe(t: &common::TextItem) -> String {
    format!(
        "{:?}: {:?} {:?} {:?} ls {:?} {:?} in {:?}",
        t.text, t.family, t.weight, t.size, t.letter_spacing, t.color, t.types
    )
}

/// The texts of the elements of type `ty` (own or inherited).
fn texts_of(items: &[common::TextItem], ty: &str) -> Vec<common::TextItem> {
    items.iter().filter(|t| t.within(ty)).cloned().collect()
}

#[test]
fn round_rail_roman_discs() {
    let mut failures = Vec::new();
    tour(|name, app| {
        let (titles, n): (&[&str], usize) = match name {
            "Create step 2" => (&refugium_view::create::STEP_TITLES, 9),
            "Restore step 2" => (&refugium_view::restore::texts::STEP_TITLES, 6),
            _ => return,
        };
        let mut discs = texts_of(&common::text_items(app.window()), "Disc");
        discs.sort_by(|a, b| a.rect.1.total_cmp(&b.rect.1));
        let got: Vec<&str> = discs.iter().map(|t| t.text.as_str()).collect();
        if got != ROMAN[..n] {
            failures.push(format!("{name}: the discs read {got:?}"));
        }
        let mut labels = Vec::new();
        app.root_element().visit_descendants(|e| {
            if let Some(l) = e.accessible_label()
                && l.starts_with("Step ")
                && l.contains(", ")
            {
                labels.push(l.to_string());
            }
            std::ops::ControlFlow::<()>::Continue(())
        });
        for (i, title) in titles.iter().enumerate().take(n) {
            let head = format!("Step {}, {title}, ", i + 1);
            if !labels.iter().any(|l| l.starts_with(&head)) {
                failures.push(format!(
                    "{name}: no rail step spoken {head:?}… in {labels:?}"
                ));
            }
        }
        let current = format!("Step 2, {}, current step", titles[1]);
        if !labels.iter().any(|l| l.starts_with(&current)) {
            failures.push(format!("{name}: no {current:?} in {labels:?}"));
        }
    });
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn round_step_kickers() {
    use refugium_view::create;
    use refugium_view::restore::texts as rtexts;
    let mut failures = Vec::new();
    let mut seen = 0;
    tour(|name, app| {
        let kickers: Vec<ElementHandle> =
            ElementHandle::find_by_element_type_name(app, "StepKicker").collect();
        let Some((flow, n)) = step_of(name) else {
            if (name.starts_with("Node screen")
                || name.starts_with("Balance")
                || name.starts_with("Receive")
                || name.starts_with("Send"))
                && !kickers.is_empty()
            {
                failures.push(format!("{name}: a step kicker"));
            }
            return;
        };
        seen += 1;
        if kickers.len() != 1 {
            failures.push(format!("{name}: {} step kickers", kickers.len()));
            return;
        }
        let (text, spoken) = if flow == "Create" {
            (create::kicker(n), create::kicker_spoken(n))
        } else {
            (rtexts::kicker(n), rtexts::kicker_spoken(n))
        };
        let items = common::text_items(app.window());
        let k = texts_of(&items, "StepKicker");
        if k.len() != 1 || k[0].text != text {
            failures.push(format!("{name}: the kicker reads {k:?}, not {text:?}"));
            return;
        }
        let label = kickers[0].accessible_label().unwrap_or_default();
        if label != spoken.as_str() {
            failures.push(format!(
                "{name}: the kicker spoken {label:?}, not {spoken:?}"
            ));
        }
        let titles = texts_of(&items, "PageTitle");
        if titles.len() != 1 || titles[0].rect.1 <= k[0].rect.1 {
            failures.push(format!(
                "{name}: the page title {titles:?} not under the kicker"
            ));
        }
        if name == "Restore step 1" && titles.first().is_none_or(|t| t.text != "Node") {
            failures.push(format!("{name}: the title {titles:?}, not \"Node\""));
        }
        for t in items
            .iter()
            .filter(|t| t.within("RoundPage") && !t.within("StepKicker"))
        {
            if t.rect.1 < k[0].rect.1 - 0.5 && t.color.alpha() > 0 {
                failures.push(format!("{name}: {:?} above the kicker", t.text));
            }
        }
    });
    assert!(seen >= 11, "only {seen} step windows");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The top of the first element in `page` below `y` that a reader sees: a
/// text, a text input, or an element with an accessible role.
fn next_top(page: &ElementHandle, y: f32) -> Option<f32> {
    let mut best: Option<f32> = None;
    page.visit_descendants(|e| {
        let ty = e.type_name().unwrap_or_default();
        // A text, or a drawn box (a card's frame starts above its texts).
        let drawn = ["Text", "TextInput", "Rectangle"];
        let texty = drawn.contains(&ty.as_str())
            || e.bases()
                .is_some_and(|mut b| b.any(|n| drawn.contains(&n.as_str())));
        let role = e
            .accessible_role()
            .is_some_and(|r| r != AccessibleRole::None);
        let top = e.absolute_position().y;
        if (texty || role) && e.size().height > 0.0 && top > y + 0.25 {
            best = Some(best.map_or(top, |b: f32| b.min(top)));
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    best
}

fn one(app: &AppWindow, ty: &str) -> Result<ElementHandle, String> {
    let v: Vec<ElementHandle> = ElementHandle::find_by_element_type_name(app, ty).collect();
    match v.len() {
        1 => Ok(v.into_iter().next().unwrap()),
        n => Err(format!("{n} {ty}")),
    }
}

fn bottom(e: &ElementHandle) -> f32 {
    e.absolute_position().y + e.size().height
}

#[test]
fn create_page_heads_on_screen() {
    use refugium_view::create::{CreateModel, texts::STEP_TITLES};
    let m = CreateModel::new();
    let mut failures = Vec::new();
    let mut seen = 0;
    tour(|name, app| {
        app.window()
            .set_size(slint::LogicalSize::new(1890.0, 1400.0));
        pump_once();
        let r = (|| -> Result<(), String> {
            let near = |got: f32, want: f32, what: &str| {
                if (got - want).abs() > 0.5 {
                    Err(format!("{what}: {got}, not {want}"))
                } else {
                    Ok(())
                }
            };
            let items = common::text_items(app.window());
            let text = |ty: &str| texts_of(&items, ty).first().map(|t| t.text.clone());
            if name.starts_with("Node screen") {
                let title = one(app, "PageTitle")?;
                let page = one(app, "NodeScreen")?;
                let next = next_top(&page, bottom(&title)).ok_or("nothing under the title")?;
                return near(next - bottom(&title), 20.0, "under the Node screen's title");
            }
            let Some((flow, n)) = step_of(name) else {
                return Ok(());
            };
            seen += 1;
            let kicker = one(app, "StepKicker")?;
            let title = one(app, "PageTitle")?;
            let page = ElementHandle::find_by_element_type_name(app, "RoundPage")
                .find(|p| {
                    let (y, h) = (p.absolute_position().y, p.size().height);
                    title.absolute_position().y >= y && title.absolute_position().y < y + h
                })
                .ok_or("no page")?;
            near(
                title.absolute_position().y - bottom(&kicker),
                8.0,
                "kicker to title",
            )?;
            if flow == "Create" {
                let want_title = m.page_title(n);
                if text("PageTitle").as_deref() != Some(want_title) {
                    return Err(format!("the title {:?}", text("PageTitle")));
                }
                if text("PageIntro").as_deref() != Some(m.page_intro(n)) {
                    return Err(format!("the intro {:?}", text("PageIntro")));
                }
                let intro = one(app, "PageIntro")?;
                near(
                    intro.absolute_position().y - bottom(&title),
                    8.0,
                    "title to intro",
                )?;
                let next = next_top(&page, bottom(&intro)).ok_or("nothing under the intro")?;
                near(next - bottom(&intro), 26.0, "under the intro")?;
                if intro.size().width > 680.5 {
                    return Err(format!("the intro {} px wide", intro.size().width));
                }
                let f = texts_of(&items, "PageIntro")[0]
                    .line_height_factor
                    .unwrap_or(1.0);
                if (f - 1.55 / 1.3).abs() > 0.001 {
                    return Err(format!("the intro's line-height-factor {f}"));
                }
            } else {
                let want = if n == 1 {
                    "Node"
                } else {
                    refugium_view::restore::texts::STEP_TITLES[usize::from(n - 1)]
                };
                if text("PageTitle").as_deref() != Some(want) {
                    return Err(format!("the title {:?}, not {want:?}", text("PageTitle")));
                }
                if n == 4 || n == 6 {
                    let want_intro = if n == 4 {
                        refugium_view::restore::SEAT_CHECK_INTRO
                    } else {
                        refugium_view::restore::STEP6_INTRO
                    };
                    if text("PageIntro").as_deref() != Some(want_intro) {
                        return Err(format!("the intro {:?}", text("PageIntro")));
                    }
                    let intro = one(app, "PageIntro")?;
                    near(
                        intro.absolute_position().y - bottom(&title),
                        8.0,
                        "title to intro",
                    )?;
                    let next = next_top(&page, bottom(&intro)).ok_or("nothing under the intro")?;
                    near(next - bottom(&intro), 26.0, "under the intro")?;
                } else {
                    if ElementHandle::find_by_element_type_name(app, "PageIntro")
                        .next()
                        .is_some()
                    {
                        return Err("an intro".to_owned());
                    }
                    let next = next_top(&page, bottom(&title)).ok_or("nothing under the title")?;
                    near(next - bottom(&title), 26.0, "under the title")?;
                }
            }
            let _ = STEP_TITLES;
            Ok(())
        })();
        if let Err(e) = r {
            failures.push(format!("{name}: {e}"));
        }
        // Back to the tour's own size (every control in view).
        app.window()
            .set_size(slint::LogicalSize::new(1440.0, 40000.0));
        pump_once();
    });
    assert!(seen >= 11, "only {seen} step windows");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A Create step 4 with a card kept and a re-Mint refused below it ("This
/// Mint was refused"): the `--same-seed` fixture minted under its consent,
/// the consent unticked (the card stays, STOP 2), Mint pressed again.
fn refused_remint() -> AppWindow {
    refused_remint_on(ScriptedCore::new().synced(now()), tip)
}

/// `refused_remint()` on the Core `sc`, each Mint's tip read `mint_tip()`.
fn refused_remint_on(sc: ScriptedCore, mint_tip: fn() -> Value) -> AppWindow {
    const SS1: &str = "@1=[9a6a2580/270028h/1h/1h]tpubDCCa6we38HRkbQDvVVhC9dmXUnkV1W2NUrLw6otfULi1m1QmtPrrTDQbqUhLXc1DPBWZB8tzUJ6CeSCchtkvMNSnc2RrYBKrXCRmxVSTmkn";
    const SS2: &str = "@2=[8c7e2500/270028h/1h/2h]tpubDCMDpeEUw9snGqp9eGbtRkCX88y2TYPJRJsRusqSMPMpA2HBWqZSXL1QUJVi8C5ifeNPTid625WdoHXcUnsfY7P31t8SA7eUkRQydUaNdAG";
    const SS3: &str = "@3=[5d388376/270028h/1h/3h]tpubDCNt3mHoq5qgbtSseWrgu9NZQugzxD6ptgjnvxQBhuMuE9RwxYurwnNPVeSKgR7ua28eH1cm2XmcmFff9QCtsKKHwBGJBdzk5zenfY52vaK";
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    to_start(&app);
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    let b = app.global::<CreateBridge>();
    b.invoke_set_advanced(true);
    common::bare_preset(&b, "2of3-heir");
    b.invoke_choose_slot("none".into());
    assert!(b.invoke_open_step(2));
    for (i, (role, letter)) in [("creator", "B"), ("cosigner", "F"), ("heir", "P")]
        .into_iter()
        .enumerate()
    {
        let r = if i == 0 {
            slint::Model::row_data(&b.get_rows(), 0).unwrap().id
        } else {
            b.invoke_add_participant()
        };
        b.invoke_tick_row_role(r, common::role_index(role), true);
        b.invoke_toggle_row_letter(r, common::role_index(role), letter.into());
    }
    for (seat, l) in ["B", "B", "F", "P"].iter().enumerate() {
        b.invoke_choose_seed(seat as i32, (*l).into());
    }
    b.invoke_set_sibling(true);
    let words: Vec<_> = slint::Model::iter(&b.get_first_words()).collect();
    for w in words {
        b.invoke_toggle_first_word(w.letter);
    }
    assert!(b.invoke_open_step(3));
    pump_until(&app, "step 3's path call", idle);
    for (seat, k) in [REC0, SS1, SS2, SS3].iter().enumerate() {
        b.invoke_edit_key(seat as i32, (*k).into());
    }
    assert!(b.invoke_open_step(4));
    let tick = || {
        by_role(&app, AccessibleRole::Checkbox, "--same-seed")
            .expect("the --same-seed tick")
            .invoke_accessible_default_action();
    };
    sc.reply(Method::GetBlockchainInfo, mint_tip());
    press(&app, "Mint");
    pump_until(&app, "the Mint", idle);
    sc.reply(Method::GetBlockchainInfo, mint_tip());
    tick();
    pump_until(&app, "the consent's Mint", idle);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    tick();
    sc.reply(Method::GetBlockchainInfo, mint_tip());
    press(&app, "Mint");
    pump_until(&app, "the re-Mint", idle);
    assert!(b.get_minted() && b.get_has_refused(), "no refused re-Mint");
    // T24 holds the keyboard (SL-E36): the page under it is reached after "Not now".
    if !app
        .global::<SaveLoadBridge>()
        .get_mint_question()
        .is_empty()
    {
        press(&app, "Not now");
    }
    app
}

#[test]
fn round_type_roles() {
    let mut failures = Vec::new();
    let mut sections: BTreeSet<(String, String)> = BTreeSet::new();
    let mut found = BTreeSet::new();
    let section_texts = [
        "What mr printed",
        "This Mint was refused",
        "What Mint makes",
        "Refugium minted",
        "Who can spend, and when",
        "To do before the first deposit",
        "Keep a copy",
        "Ann's kit",
    ];
    let mut check = |name: &str, app: &AppWindow| {
        let items = common::text_items(app.window());
        let fail = |failures: &mut Vec<String>, what: &str, t: &common::TextItem| {
            failures.push(format!("{name}: {what}: {}", describe(t)));
        };
        for t in texts_of(&items, "StepKicker") {
            if !look_is(&t, SANS, 400, 12.0, 2.16, Some(C_CAPTION)) {
                fail(&mut failures, "the kicker", &t);
            }
        }
        for t in texts_of(&items, "PageTitle") {
            if !look_is(&t, CINZEL, 600, 34.0, 1.36, Some(C_TEXT)) {
                fail(&mut failures, "a page title", &t);
            }
        }
        for t in texts_of(&items, "PageIntro") {
            if !look_is(&t, SANS, 400, 15.0, 0.0, Some(C_MUTED)) {
                fail(&mut failures, "a page intro", &t);
            }
        }
        if step_of(name).is_some() && texts_of(&items, "PageTitle").len() != 1 {
            failures.push(format!("{name}: not one page title"));
        }
        for t in items
            .iter()
            .filter(|t| !t.input && section_texts.contains(&t.text.as_str()))
        {
            sections.insert((
                name.split([' ', ',']).next().unwrap_or_default().to_owned(),
                t.text.clone(),
            ));
            if !look_is(t, CINZEL, 600, 19.0, 0.57, Some(C_TEXT)) {
                fail(&mut failures, "a section title", t);
            }
        }
        // The status bar's state name.
        let state = state_name(app);
        for t in items
            .iter()
            .filter(|t| t.within("Footer") && !t.input && t.text == state)
        {
            found.insert("state name");
            if !look_is(t, SANS, 500, 14.0, 0.0, Some(C_TEXT)) {
                fail(&mut failures, "the status bar's state name", t);
            }
        }
        let c = app.global::<CreateBridge>();
        if name == "Create step 4, Minted" {
            let card = c.get_card_text().to_string();
            for t in items.iter().filter(|t| t.input && t.text == card) {
                found.insert("card strings");
                if !look_is(t, MONO, 400, 15.0, 0.0, Some(C_TEXT)) {
                    fail(&mut failures, "the card strings", t);
                }
            }
        }
        if name == "Create step 3"
            && items
                .iter()
                .any(|t| !t.input && t.text == "What mr printed")
        {
            // F-2: step 3's details open show its panel.
            found.insert("step 3's panel");
        }
        if name == "Create step 2" {
            for t in items.iter().filter(|t| t.input && t.text == "Ann") {
                found.insert("name field");
                if t.family.as_deref() != Some(SANS) {
                    fail(&mut failures, "the Name field", t);
                }
            }
        }
        if name == "Restore step 2" {
            app.global::<RestoreBridge>().invoke_edit_card(CARD.into());
            pump_once();
            for t in common::text_items(app.window())
                .iter()
                .filter(|t| t.input && t.text == CARD && t.within("GuardedField"))
            {
                found.insert("card strings field");
                if !look_is(t, MONO, 400, 14.0, 0.0, Some(C_TEXT)) {
                    fail(&mut failures, "Restore's Refugium plate strings field", t);
                }
            }
        }
        if name.starts_with("Node screen") {
            for t in items.iter().filter(|t| t.input && t.text == "Cookie file") {
                found.insert("sign in with");
                if !look_is(t, SANS, 400, 15.0, 0.0, Some(C_TEXT)) {
                    fail(&mut failures, "Sign in with's value", t);
                }
            }
        }
        // Every text of Create and Restore (but the Node form on Restore
        // step 1, R-4): a look of §5.2's table or §8.3, or one of the parts
        // that keep theirs.
        let listed = name.starts_with("Create") || name.starts_with("Restore");
        if !listed {
            return;
        }
        let current_title: Option<String> = {
            let r = if name.starts_with("Create") {
                c.get_rail()
            } else {
                app.global::<RestoreBridge>().get_rail()
            };
            slint::Model::iter(&r)
                .find(|x| x.current)
                .map(|x| x.title.to_string())
        };
        for t in &items {
            if t.color.alpha() == 0
                || t.within("StartFlowHeader")
                || t.within("Footer")
                || (name == "Restore step 1" && t.within("NodeForm"))
                || t.ancestor_roles
                    .contains(&i_slint_core::items::AccessibleRole::Button)
            {
                continue;
            }
            if t.within("RailStep") {
                let ok = if t.within("Disc") {
                    look_is(t, CINZEL, 700, 12.0, 0.0, None)
                } else if current_title.as_deref() == Some(t.text.as_str()) {
                    look_is(t, SANS, 600, 14.0, 0.0, Some(C_TEXT))
                } else {
                    // A done step's title is ice (R4, Brian walk D8b 2026-11-18).
                    look_is(t, SANS, 400, 14.0, 0.0, Some(C_TEXT))
                        || look_is(t, SANS, 400, 14.0, 0.0, Some(C_MUTED))
                        || look_is(t, SANS, 400, 14.0, 0.0, Some(C_ICE))
                };
                if !ok {
                    fail(&mut failures, "a rail step", t);
                }
                continue;
            }
            if t.within("TickBox") && t.text == "✓" {
                if !look_is(t, SANS, 400, 14.0, 0.0, Some(C_ON_FROST)) {
                    fail(&mut failures, "a tick's check mark", t);
                }
                continue;
            }
            let any = |c: Color| Some(c);
            let ok = look_is(t, SANS, 400, 12.0, 2.16, any(C_CAPTION))
                || look_is(t, CINZEL, 600, 34.0, 1.36, any(C_TEXT))
                || look_is(t, SANS, 400, 15.0, 0.0, any(C_MUTED))
                || look_is(t, CINZEL, 600, 19.0, 0.57, any(C_TEXT))
                || look_is(t, SANS, 400, 15.0, 0.0, any(C_TEXT))
                || look_is(t, SANS, 600, 15.0, 0.0, any(C_TEXT))
                || look_is(t, SANS, 400, 14.0, 0.0, any(C_MUTED))
                || look_is(t, SANS, 500, 14.0, 0.0, None)
                || look_is(t, SANS, 600, 15.0, 0.0, None)
                || look_is(t, SANS, 500, 15.0, 0.0, None)
                || look_is(t, MONO, 400, 14.0, 0.0, any(C_TEXT))
                || look_is(t, MONO, 400, 15.0, 0.0, any(C_TEXT))
                || look_is(t, SANS, 600, 12.0, 0.72, any(C_ON_FROST))
                || (look_is(t, SANS, 400, 12.0, 1.44, any(C_CAPTION))
                    || look_is(t, SANS, 600, 12.0, 1.44, any(C_CAPTION)))
                || look_is(t, SANS, 400, 14.0, 0.0, any(C_TEXT))
                || look_is(t, SANS, 400, 14.0, 0.0, any(C_AMBER))
                || look_is(t, SANS, 400, 15.0, 0.0, any(C_AMBER))
                // Walk-2 PR 3 [D24-E28]: a plate tile's kind and mark, and the
                // bag's tag (D24-E34 (8)).
                || look_is(t, MONO, 400, 12.0, 0.96, any(Color::from_rgb_u8(0x1D, 0x2A, 0x3C)))
                || look_is(t, CINZEL, 700, 20.0, 0.0, any(Color::from_rgb_u8(0x1D, 0x2A, 0x3C)))
                || look_is(t, SANS, 600, 12.0, 0.72, any(Color::from_rgb_u8(0xC9, 0xB6, 0xF2)));
            if !ok {
                fail(&mut failures, "not a type role", t);
            }
        }
    };
    tour(&mut check);
    let refused = refused_remint();
    check("Create step 4, a re-Mint refused", &refused);
    // The stand-in shell keeps its status bar (D24-E33 (1)): the shot
    // `dashboard-overview-signet`, set up as `screenshot::render_all_with`
    // sets it up (that function installs its own platform, which this
    // process, on the testing backend, cannot).
    let shot = mr_gui::dashboard::SHOTS
        .iter()
        .find(|s| s.name == "dashboard-overview-signet")
        .expect("the shot");
    let app = AppWindow::new().unwrap();
    common::quiet_settings();
    let view = shell::install(
        &app,
        fixtures::profiles(),
        Box::new(ScriptedCore::new().factory()),
        Rc::new(mr_gui::clock::InstantClock::new()),
    );
    (shot.set)(&view, &app);
    app.window().set_size(slint::LogicalSize::new(
        shot.size.0 as f32,
        shot.size.1 as f32,
    ));
    app.show().unwrap();
    pump_once();
    let tagline = refugium_view::texts::FOOTER_TAGLINE;
    for t in common::text_items(app.window())
        .iter()
        .filter(|t| t.within("Footer") && !t.within("NetworkBand") && t.text != tagline)
    {
        found.insert("stand-in footer");
        if !look_is(t, MONO, 400, 14.0, 0.0, None) {
            failures.push(format!(
                "{}: the footer's label: {}",
                shot.name,
                describe(t)
            ));
        }
    }
    for want in [
        "state name",
        "card strings",
        "name field",
        "card strings field",
        "sign in with",
        "stand-in footer",
        "step 3's panel",
    ] {
        assert!(found.contains(want), "no {want} found");
    }
    // "What mr printed" is one component's title (`MrPanel`) on every
    // screen; the tour shows it on Create, Restore and Receive (Balance has
    // no panel; Send shows one only after a refused Build).
    for (flow, t) in [
        ("Create", "What mr printed"),
        ("Restore", "What mr printed"),
        ("Receive", "What mr printed"),
        ("Create", "This Mint was refused"),
        ("Create", "Refugium minted"),
        ("Create", "What Mint makes"),
        ("Create", "Ann's kit"),
    ] {
        assert!(
            sections.contains(&(flow.to_owned(), t.to_owned())),
            "{t:?} not seen on {flow}: {sections:?}"
        );
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn round_screens_fonts() {
    let faces = common::faces();
    let mut failures = BTreeSet::new();
    let mut checked = 0usize;
    tour(|name, app| {
        for (text, family, weight) in common::texts(app.window()) {
            checked += 1;
            let Some(family) = family else {
                failures.insert(format!("{name}: {text:?} has no font family"));
                continue;
            };
            let Some(face) = common::face_for(&faces, &family, weight.unwrap_or(400)) else {
                failures.insert(format!(
                    "{name}: {text:?} asks for {family:?}, which the app does not ship"
                ));
                continue;
            };
            let missing: BTreeSet<char> = text
                .chars()
                .filter(|c| common::needs_glyph(*c) && !face.chars.contains(c))
                .collect();
            if !missing.is_empty() {
                failures.insert(format!(
                    "{name}: {text:?} in {} lacks {missing:?}",
                    face.file
                ));
            }
        }
    });
    assert!(checked > 500, "only {checked} text items walked");
    assert!(
        failures.is_empty(),
        "fallback faces would be used (G-18):\n{}",
        failures.into_iter().collect::<Vec<_>>().join("\n")
    );
}

// ---- Walk-2 PR 2, S5: the action bar and the rail (D24-E21) ------------------

const C_PANEL: Color = Color::from_rgb_u8(0x0B, 0x16, 0x28);
const C_ICE: Color = Color::from_rgb_u8(0x7C, 0xC4, 0xFF);

/// The buttons inside the one action bar: (label, x, y, width, height).
fn bar_buttons(app: &AppWindow) -> Vec<(String, f32, f32, f32, f32)> {
    let Some(bar) = ElementHandle::find_by_element_type_name(app, "ActionBar").next() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    bar.visit_descendants(|e| {
        if e.accessible_role() == Some(AccessibleRole::Button) {
            let (p, s) = (e.absolute_position(), e.size());
            out.push((
                e.accessible_label().unwrap_or_default().to_string(),
                p.x,
                p.y,
                s.width,
                s.height,
            ));
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    out.sort_by(|a, b| a.1.total_cmp(&b.1));
    out
}

/// The buttons inside the page's `RoundPage`.
fn page_buttons(app: &AppWindow) -> Vec<String> {
    let mut out = Vec::new();
    for page in ElementHandle::find_by_element_type_name(app, "RoundPage") {
        page.visit_descendants(|e| {
            if e.accessible_role() == Some(AccessibleRole::Button) {
                out.push(e.accessible_label().unwrap_or_default().to_string());
            }
            std::ops::ControlFlow::<()>::Continue(())
        });
    }
    out
}

fn bar_rect(app: &AppWindow) -> Result<(f32, f32, f32, f32), String> {
    let v: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(app, "ActionBar").collect();
    if v.len() != 1 {
        return Err(format!("{} action bars", v.len()));
    }
    let (p, s) = (v[0].absolute_position(), v[0].size());
    Ok((p.x, p.y, s.width, s.height))
}

#[test]
fn create_action_bar_on_screen() {
    let mut failures = Vec::new();
    let sc = ScriptedCore::new().synced(now());
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 700.0));
    to_start(&app);
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    let c = app.global::<CreateBridge>();
    c.invoke_choose_preset("owner-heir".into());
    assert!(c.invoke_open_step(2));
    for _ in 0..7 {
        c.invoke_add_participant();
    }
    pump_once();
    let reason = "Pick a role for New participant.";
    let r = (|| -> Result<f32, String> {
        let (bx, by, bw, bh) = bar_rect(&app)?;
        let page = ElementHandle::find_by_element_type_name(&app, "RoundPage")
            .next()
            .ok_or("no page")?;
        let over = slint::LogicalPosition::new(
            page.absolute_position().x + 40.0,
            page.absolute_position().y + page.size().height / 2.0,
        );
        app.window().dispatch_event(WindowEvent::PointerScrolled {
            position: over,
            delta_x: 0.0,
            delta_y: -400.0,
        });
        pump_once();
        if (bar_rect(&app)?.1 - by).abs() > 0.5 {
            return Err("the bar moved with the page".to_owned());
        }
        let footer = ElementHandle::find_by_element_type_name(&app, "Footer")
            .next()
            .ok_or("no status bar")?;
        if (by + bh - footer.absolute_position().y).abs() > 0.5 {
            return Err(format!(
                "the bar's bottom {} is not the status bar's top {}",
                by + bh,
                footer.absolute_position().y
            ));
        }
        if (bx - page.absolute_position().x).abs() > 0.5 || (bx + bw - 1440.0).abs() > 0.5 {
            return Err(format!(
                "the bar spans {bx} to {}, not the page's column {} to 1440",
                bx + bw,
                page.absolute_position().x
            ));
        }
        if bh < 72.0 {
            return Err(format!("the bar is {bh} px high"));
        }
        let ground = common::boxes(app.window())
            .into_iter()
            .find(|b| b.types.iter().any(|t| t == "ActionBar"))
            .ok_or("no ground")?;
        if ground.background != C_PANEL {
            return Err(format!("the bar's ground {:?}", ground.background));
        }
        let buttons = bar_buttons(&app);
        let labels: Vec<&str> = buttons.iter().map(|b| b.0.as_str()).collect();
        if labels != ["Back to step 1: Start", "Continue to Seeds and keys"] {
            return Err(format!("the bar's buttons {labels:?}"));
        }
        let (back, cont) = (&buttons[0], &buttons[1]);
        if (back.1 - bx - 20.0).abs() > 0.5 || (bx + bw - (cont.1 + cont.3) - 20.0).abs() > 0.5 {
            return Err(format!("the buttons not 20 px in: {buttons:?}"));
        }
        let items = common::text_items(app.window());
        let why = items
            .iter()
            .find(|t| t.within("ActionBar") && t.text == reason)
            .ok_or("no reason in the bar")?;
        if why.rect.0 < back.1 + back.3 || why.rect.0 + why.rect.2 > cont.1 {
            return Err(format!(
                "the reason not between the buttons: {:?}",
                why.rect
            ));
        }
        Ok(bh)
    })();
    let wide_h = match r {
        Ok(h) => h,
        Err(e) => {
            failures.push(format!("1440 x 700: {e}"));
            0.0
        }
    };
    app.window().set_size(slint::LogicalSize::new(959.0, 625.0));
    pump_once();
    match bar_rect(&app) {
        Ok((x, _, w, _)) if x.abs() < 0.5 && (w - 959.0).abs() < 0.5 => {}
        other => failures.push(format!(
            "959 x 625: the bar {other:?}, not the window's width"
        )),
    }
    app.window().set_size(slint::LogicalSize::new(MIN_W, MIN_H));
    pump_once();
    let r = (|| -> Result<(), String> {
        let (_, _, _, h) = bar_rect(&app)?;
        let items = common::text_items(app.window());
        let why = items
            .iter()
            .find(|t| t.within("ActionBar") && t.text == reason)
            .ok_or("no reason in the bar")?;
        let top = bar_buttons(&app)
            .iter()
            .map(|b| b.2)
            .fold(f32::MAX, f32::min);
        if why.rect.1 + why.rect.3 > top + 0.5 {
            return Err(format!(
                "the reason not above the buttons: {:?}, buttons at {top}",
                why.rect
            ));
        }
        if h <= wide_h {
            return Err(format!("the bar {h} px high, at 1440 {wide_h}"));
        }
        Ok(())
    })();
    if let Err(e) = r {
        failures.push(format!("360 x 560: {e}"));
    }
    // Step 4 Minted: Mint left of "Continue to Plate plan"; step 5: Back, Save, then
    // "Continue to Engrave" (C9-16 row 11).
    let app = minted_example();
    let labels: Vec<String> = bar_buttons(&app).into_iter().map(|b| b.0).collect();
    if labels != ["Back to Seeds and keys", "Minted", "Continue to Plate plan"] {
        failures.push(format!("step 4 Minted: the bar's buttons {labels:?}"));
    }
    assert!(app.global::<CreateBridge>().invoke_open_step(5));
    pump_once();
    let labels: Vec<String> = bar_buttons(&app).into_iter().map(|b| b.0).collect();
    if labels
        != [
            "Back to Check and mint",
            "Save as text file…",
            "Continue to Engrave",
        ]
    {
        failures.push(format!("step 5: the bar's buttons {labels:?}"));
    }
    // No in-page Continue or Mint; no bar on Restore.
    tour(|name, app| {
        let Some((flow, _)) = step_of(name) else {
            return;
        };
        if flow == "Create" {
            let inside = page_buttons(app);
            if inside.iter().any(|l| l == "Continue" || l == "Mint") {
                failures.push(format!("{name}: {inside:?} in the page"));
            }
        } else if ElementHandle::find_by_element_type_name(app, "ActionBar")
            .next()
            .is_some()
        {
            failures.push(format!("{name}: an action bar"));
        }
    });
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_action_bar_keyboard() {
    let app = minted_example();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 700.0));
    pump_once();
    let (seen, _, _) = tab_until(&app, "Back to Seeds and keys", 400).unwrap();
    let last = seen
        .iter()
        .rev()
        .nth(1)
        .cloned()
        .expect("a page stop before Back");
    let mut order = Vec::new();
    for _ in 0..2 {
        common::tab(app.window());
        pump_once();
        order.push(focused(&app).map(|n| n.label).unwrap_or_default());
    }
    assert_eq!(order, ["Minted", "Continue to Plate plan"]);
    for _ in 0..2 {
        common::press(app.window(), slint::platform::Key::Backtab);
        pump_once();
    }
    assert_eq!(
        focused(&app).map(|n| n.label).unwrap_or_default(),
        "Back to Seeds and keys"
    );
    common::press(app.window(), slint::platform::Key::Backtab);
    pump_once();
    let back_from = focused(&app).expect("Shift+Tab from Back focuses");
    assert_eq!(back_from.label, last, "Shift+Tab from Back");
    // That stop is the page's: inside the page's column (the page's
    // controls come first, then the bar's).
    let page = ElementHandle::find_by_element_type_name(&app, "RoundPage")
        .next()
        .expect("the page");
    let (px, pw) = (page.absolute_position().x, page.size().width);
    assert!(
        back_from.x >= px - 0.5 && back_from.x + back_from.w <= px + pw + 0.5,
        "the stop before Back, {:?} at x {}, is not the page's ({px}..{})",
        back_from.label,
        back_from.x,
        px + pw
    );
    // Step 2, the gate failing: the reason is Continue's description, and no
    // Tab stop.
    let sc = ScriptedCore::new().synced(now());
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    to_start(&app);
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    let c = app.global::<CreateBridge>();
    c.invoke_choose_preset("owner-heir".into());
    assert!(c.invoke_open_step(2));
    pump_once();
    let reason = "Tick the seeds Creator keeps, or remove them.";
    let cont = by_role(&app, AccessibleRole::Button, "Continue to Seeds and keys")
        .expect("Continue to Seeds and keys");
    assert_eq!(
        cont.accessible_description().unwrap_or_default().as_str(),
        reason
    );
    let (seen, _, _) = tab_until(&app, "Continue to Seeds and keys", 400).unwrap();
    // The bar's reason is no Tab stop. (Step 2's gate notice with the same
    // text, under the row's ticks, is a selectable block in the page, and
    // so a stop: D24-E32 (7).)
    let mut in_bar = Vec::new();
    if let Some(bar) = ElementHandle::find_by_element_type_name(&app, "ActionBar").next() {
        bar.visit_descendants(|e| {
            if e.accessible_label().as_deref() == Some(reason)
                && e.accessible_role().is_some_and(|r| {
                    common::INTERACTIVE.contains(&r)
                        || r == AccessibleRole::Text
                            && e.type_name().as_deref() == Some("TextInput")
                })
            {
                in_bar.push(e.clone());
            }
            std::ops::ControlFlow::<()>::Continue(())
        });
    }
    assert!(
        seen.iter().any(|l| l == "Continue to Seeds and keys"),
        "{seen:?}"
    );
    assert!(
        in_bar.is_empty(),
        "the bar's reason is a Tab stop: {seen:?}"
    );
    assert_eq!(
        seen.iter().filter(|l| *l == reason).count(),
        1,
        "the reason's Tab stops (the gate notice's alone): {seen:?}"
    );
}

#[test]
fn create_rail_on_screen() {
    use refugium_view::create::RAIL_NOTE;
    let sc = ScriptedCore::new().synced(now());
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    create_steps_1_and_2(&app);
    pump_once();
    let mut failures = Vec::new();
    let row = |app: &AppWindow, n: u32| -> Option<ElementHandle> {
        let head = format!("Step {n}, ");
        let mut found = None;
        app.root_element().visit_descendants(|e| {
            if found.is_none()
                && e.accessible_label().is_some_and(|l| l.starts_with(&head))
                && matches!(
                    e.accessible_role(),
                    Some(AccessibleRole::Tab | AccessibleRole::Text)
                )
            {
                found = Some(e.clone());
            }
            std::ops::ControlFlow::<()>::Continue(())
        });
        found
    };
    let icon_in = |app: &AppWindow, n: u32| -> Option<common::PathItem> {
        let r = row(app, n)?;
        let (p, s) = (r.absolute_position(), r.size());
        common::paths(app.window()).into_iter().find(|i| {
            i.within("RailStep")
                && i.rect.1 >= p.y
                && i.rect.1 + i.rect.3 <= p.y + s.height
                && i.rect.0 >= p.x
                && i.rect.0 < p.x + s.width
        })
    };
    let check = "M5 12l5 5 9-10";
    let warning = "M12 3l10 18H2z M12 10v5 M12 18v.5";
    let want_icon = |failures: &mut Vec<String>,
                     app: &AppWindow,
                     n: u32,
                     label: &str,
                     d: &str,
                     color: Color| {
        let l = row(app, n).and_then(|r| r.accessible_label());
        if l.as_deref() != Some(label) {
            failures.push(format!("step {n} spoken {l:?}, not {label:?}"));
        }
        match icon_in(app, n) {
            Some(i)
                if i.commands == d
                    && i.stroke == color
                    && (i.rect.2 - 16.0).abs() < 0.5
                    && (i.rect.3 - 16.0).abs() < 0.5 => {}
            other => failures.push(format!("step {n}: the icon {other:?}")),
        }
    };
    want_icon(
        &mut failures,
        &app,
        1,
        "Step 1, Start, reached, done",
        check,
        C_ICE,
    );
    want_icon(
        &mut failures,
        &app,
        2,
        "Step 2, People and roles, current step, done",
        check,
        C_ICE,
    );
    // The rail's note under the steps' reason line (C9-16 row 4: T-CE-40; steps 1 and 2 are
    // filled, so step 3 is the first not done).
    let items = common::text_items(app.window());
    let reason = items
        .iter()
        .find(|t| t.text == "Finish Seeds and keys first." && !t.within("ActionBar"));
    let note = items.iter().find(|t| t.text == RAIL_NOTE);
    match (reason, note) {
        (Some(r), Some(n)) => {
            if n.rect.1 < r.rect.1 + r.rect.3 {
                failures.push("the note not under the reason line".to_owned());
            }
            if !look_is(n, SANS, 400, 14.0, 0.0, Some(C_MUTED)) || n.input {
                failures.push(format!("the note's look: {}", describe(n)));
            }
        }
        other => failures.push(format!("the reason line and the note: {other:?}")),
    }
    // A cleared key record: step 3 needs attention.
    let c = app.global::<CreateBridge>();
    assert!(c.invoke_open_step(3));
    pump_until(&app, "step 3's path call", idle);
    c.invoke_edit_key(0, REC0.into());
    c.invoke_edit_key(1, REC1.into());
    assert!(c.invoke_open_step(2));
    let ben = slint::Model::row_data(&c.get_rows(), 1).unwrap().id;
    c.invoke_toggle_row_letter(ben, common::role_index("heir"), "O".into());
    c.invoke_choose_seed(1, "O".into());
    c.invoke_toggle_row_letter(ben, common::role_index("heir"), "P".into());
    pump_once();
    want_icon(
        &mut failures,
        &app,
        3,
        "Step 3, Seeds and keys, reached, needs attention",
        warning,
        C_AMBER,
    );
    let mut discs = texts_of(&common::text_items(app.window()), "Disc");
    discs.sort_by(|a, b| a.rect.1.total_cmp(&b.rect.1));
    let got: Vec<&str> = discs.iter().map(|t| t.text.as_str()).collect();
    if got != ROMAN {
        failures.push(format!("the discs read {got:?}"));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// rw#170-review G5-10: Create's action bar keeps its own height when the window is taller than
/// the step's content, instead of taking a share of the spare height.
#[test]
fn canvas_g5_10_action_bar_stays_low() {
    let sc = ScriptedCore::new().synced(now());
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    create_steps_1_and_2(&app);
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 2600.0));
    pump_once();
    let bar = ElementHandle::find_by_element_type_name(&app, "ActionBar")
        .next()
        .expect("Create's action bar");
    assert!(
        bar.size().height <= 160.0,
        "the bar is {} px tall in a 2600 px window",
        bar.size().height
    );
}

/// Q21 (architect-canvas-q12-27.md): a done step draws the board's tick in its disc in place of the
/// numeral, and no 16 px check after its title. Steps 1 and 2 are done on this screen.
#[test]
fn canvas_q21_done_disc_tick() {
    let sc = ScriptedCore::new().synced(now());
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    create_steps_1_and_2(&app);
    pump_once();
    let ticks: Vec<_> = common::paths(app.window())
        .into_iter()
        .filter(|p| p.commands == CHECK_D && p.within("RailStep"))
        .collect();
    assert_eq!(ticks.len(), 2, "one tick per done step: {ticks:?}");
    for t in &ticks {
        assert!(t.within("Disc"), "the tick is in the disc: {t:?}");
    }
    let mut discs = texts_of(&common::text_items(app.window()), "Disc");
    discs.sort_by(|a, b| a.rect.1.total_cmp(&b.rect.1));
    let got: Vec<&str> = discs.iter().map(|t| t.text.as_str()).collect();
    assert_eq!(got, &ROMAN[2..], "numerals only on the steps not done");
}


// ---- Walk-2 PR 3, S8: the Minted section and "This Mint was refused" -------
// (D24-E26, D24-E27, D24-E29)

const C_CONTROL_EDGE: Color = Color::from_rgb_u8(0x5F, 0x80, 0xAE);
const CHECK_D: &str = "M5 12l5 5 9-10";
const TODO_D: &str = "M12 5a7 7 0 1 1 0 14a7 7 0 1 1 0-14z";

/// The visible text items, in the window's tree order.
fn shown_items(app: &AppWindow) -> Vec<common::TextItem> {
    common::text_items(app.window())
        .into_iter()
        .filter(|t| t.color.alpha() > 0)
        .collect()
}

/// The top of the first visible text that matches.
fn top_where(items: &[common::TextItem], f: impl Fn(&common::TextItem) -> bool) -> Option<f32> {
    items
        .iter()
        .filter(|t| f(t))
        .map(|t| t.rect.1)
        .reduce(f32::min)
}

/// The tops in order: a failure per missing part and per pair out of order.
fn in_order(name: &str, tops: &[(&str, Option<f32>)], failures: &mut Vec<String>) {
    let missing: Vec<&str> = tops
        .iter()
        .filter(|(_, y)| y.is_none())
        .map(|(n, _)| *n)
        .collect();
    if !missing.is_empty() {
        failures.push(format!("{name}: not shown: {missing:?}"));
        return;
    }
    for w in tops.windows(2) {
        if w[0].1.unwrap() >= w[1].1.unwrap() {
            failures.push(format!(
                "{name}: {} ({:?}) not above {} ({:?})",
                w[0].0, w[0].1, w[1].0, w[1].1
            ));
        }
    }
}

/// The page's scroll: how far the step's kicker sits below the content
/// area's top (0 to 40 px when the step's first line is at the top).
fn kicker_offset(app: &AppWindow) -> Result<f32, String> {
    let (top, _) = content_area(app)?;
    let k = ElementHandle::find_by_element_type_name(app, "StepKicker")
        .next()
        .ok_or("no kicker")?;
    Ok(k.absolute_position().y - top)
}

#[test]
fn create_minted_section_on_screen() {
    let mut failures = Vec::new();
    let app = minted_example();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 2400.0));
    pump_once();
    let c = app.global::<CreateBridge>();
    let items = shown_items(&app);
    let headline = items.iter().find(|t| t.text == "Refugium minted").cloned();
    let check = common::paths(app.window())
        .into_iter()
        .find(|p| p.commands == CHECK_D && p.within("MintedSection"));
    match (&headline, &check) {
        (Some(h), Some(p)) => {
            if !look_is(h, CINZEL, 600, 19.0, 0.57, Some(C_TEXT)) {
                failures.push(format!("the headline: {}", describe(h)));
            }
            if p.stroke != C_ICE || (p.rect.2 - 16.0).abs() > 0.01 || p.rect.0 >= h.rect.0 {
                failures.push(format!("the headline's mark: {p:?}"));
            }
        }
        other => failures.push(format!("the headline and its mark: {other:?}")),
    }
    let todos: Vec<String> = slint::Model::iter(&c.get_todos())
        .map(|s| s.to_string())
        .collect();
    assert_eq!(todos.len(), 4, "{todos:?}");
    let set_line = "Set 881b843e8775d317, minted at block 324,700.";
    let who = "You: any time (Owner)\nYour heir: from block 1,260,000, estimated between 2043-08-25 and 2045-06-04 (Heir)";
    let input = |text: &str| top_where(&items, |t| t.input && t.text == text);
    let label = |text: &str| top_where(&items, |t| !t.input && t.text == text);
    let mut tops = vec![
        ("Refugium minted", label("Refugium minted")),
        ("the set line", input(set_line)),
        ("Set id", label("Set id")),
        ("the set id", input("881b843e8775d317")),
        ("Refugium digest", label("Refugium digest")),
        ("the digest", input("e453a45deb8c4ca4")),
        ("Refugium plate", label("Refugium plate")),
        ("the Refugium plate", input(&c.get_card_text())),
        ("Who can spend, and when", label("Who can spend, and when")),
        ("its lines", input(who)),
        (
            "To do before the first deposit",
            label("To do before the first deposit"),
        ),
    ];
    for (i, t) in todos.iter().enumerate() {
        tops.push((["to-do 1", "to-do 2", "to-do 3", "to-do 4"][i], input(t)));
    }
    tops.extend([
        ("Keep a copy", label("Keep a copy")),
        ("its text", label(refugium_view::create::KEEP_COPY_TEXT)),
        (
            "Save as text file…",
            by_role(&app, AccessibleRole::Button, "Save as text file…")
                .map(|e| e.absolute_position().y),
        ),
        (
            "Show details",
            by_role(&app, AccessibleRole::Button, "Show details").map(|e| e.absolute_position().y),
        ),
        (
            "the first-word text",
            label(refugium_view::create::FIRST_WORD_TEXT),
        ),
    ]);
    in_order("Minted", &tops, &mut failures);
    for (t, sans15) in [(set_line, true), (who, true)] {
        if let Some(i) = items.iter().find(|i| i.input && i.text == t)
            && sans15
            && !look_is(i, SANS, 400, 15.0, 0.0, Some(C_TEXT))
        {
            failures.push(format!("{t:?}: {}", describe(i)));
        }
    }
    for title in [
        "Who can spend, and when",
        "To do before the first deposit",
        "Keep a copy",
    ] {
        if let Some(i) = items.iter().find(|i| !i.input && i.text == title)
            && !look_is(i, CINZEL, 600, 19.0, 0.57, Some(C_TEXT))
        {
            failures.push(format!("{title:?}: {}", describe(i)));
        }
    }
    // Each to-do: its mark, its look, its spoken label.
    let marks: Vec<common::PathItem> = common::paths(app.window())
        .into_iter()
        .filter(|p| p.commands == TODO_D)
        .collect();
    if marks.len() != 4
        || marks
            .iter()
            .any(|p| p.stroke != C_CONTROL_EDGE || (p.rect.2 - 14.0).abs() > 0.01)
    {
        failures.push(format!("the to-do marks: {marks:?}"));
    }
    for t in &todos {
        match items.iter().find(|i| i.input && &i.text == t) {
            Some(i) if look_is(i, SANS, 400, 15.0, 0.0, Some(C_TEXT)) => {}
            other => failures.push(format!("the to-do {t:?}: {other:?}")),
        }
        let spoken = format!("To do: {t}");
        if !common::dump(&app)
            .iter()
            .any(|n| n.label == spoken && n.type_name == "TextInput")
        {
            failures.push(format!("no block spoken {spoken:?}"));
        }
    }
    if slint::Model::row_count(&c.get_warnings()) != 0
        || items
            .iter()
            .any(|t| t.text.contains("warning: slot 0 ends at epoch 7,610"))
    {
        failures.push("the set-end line shown outside the details".to_owned());
    }
    match items
        .iter()
        .find(|t| t.text == refugium_view::create::KEEP_COPY_TEXT)
    {
        Some(t) if !t.input && look_is(t, SANS, 400, 15.0, 0.0, Some(C_TEXT)) => {}
        other => failures.push(format!("Keep a copy's text: {other:?}")),
    }
    match by_role(&app, AccessibleRole::Button, "Print…") {
        Some(p) if p.accessible_enabled() == Some(false) => {}
        other => failures.push(format!(
            "Print…: {:?}",
            other.map(|p| p.accessible_enabled())
        )),
    }
    if !items
        .iter()
        .any(|t| t.text == "Printing is not part of this version: save the text file and print it.")
    {
        failures.push("no print reason".to_owned());
    }
    if items.iter().any(|t| t.text == "What mr printed") {
        failures.push("\"What mr printed\" while closed".to_owned());
    }
    if items.iter().any(|t| {
        t.text
            .contains("This card and its kit notes exist only on this screen")
    }) {
        failures.push("the old Minted text".to_owned());
    }
    // A Mint that gives Minted shows the page from where the step opens
    // (D24-E34 (9)): wide, the page's own top.
    for (w, h, title) in [(1440.0, 560.0, "wide"), (565.0, 560.0, "narrow")] {
        let sc = ScriptedCore::new().synced(now());
        let app = app_with(&sc, &TestClock::default());
        start_up(&app);
        create_step4(&app);
        app.window().set_size(slint::LogicalSize::new(w, h));
        pump_once();
        let r = (|| -> Result<(), String> {
            scroll_down(&app, (w, h), "Check, then mint the Refugium")?;
            sc.reply(Method::GetBlockchainInfo, tip());
            press(&app, "Mint");
            pump_until(&app, "the Mint", idle);
            if !app.global::<CreateBridge>().get_minted() {
                return Err("not Minted".to_owned());
            }
            opens_at_top(&app, "Check, then mint the Refugium")?;
            let (top, _) = content_area(&app)?;
            let rail_in_view =
                ElementHandle::find_by_element_type_name(&app, "RailStep").any(|e| {
                    e.absolute_position().y + e.size().height > top + 0.5
                        && e.absolute_position().x < 280.0
                        && title == "narrow"
                });
            if rail_in_view {
                return Err("the stacked rail in view".to_owned());
            }
            let off = kicker_offset(&app)?;
            if title == "wide" && !(0.0..=40.0).contains(&off) {
                return Err(format!("the kicker {off} px below the page's top"));
            }
            Ok(())
        })();
        if let Err(e) = r {
            failures.push(format!("Mint at {w}x{h} ({title}): {e}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_minted_details_on_screen() {
    let mut failures = Vec::new();
    let app = minted_example();
    let c = app.global::<CreateBridge>();
    let shows = |label: &str| {
        ElementHandle::find_by_accessible_label(&app, label)
            .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
            .count()
    };
    assert_eq!(shows("Show details"), 1, "Minted's \"Show details\"");
    press(&app, "Show details");
    pump_once();
    let panels: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(&app, "MrPanel").collect();
    if panels.len() != 1 {
        failures.push(format!("{} panels", panels.len()));
    }
    let items = shown_items(&app);
    let starts = [
        "`--keys` (in the kit notes): ",
        "`--seat-check` (in the kit notes): ",
        "`--digest` (in the kit notes): ",
        "`--set-id` (in the kit notes): ",
        "`--seeds` (in the kit notes): ",
    ];
    let mut tops: Vec<(String, Option<f32>)> = starts
        .iter()
        .map(|s| {
            (
                (*s).to_owned(),
                top_where(&items, |t| !t.input && t.text.starts_with(s)),
            )
        })
        .collect();
    let legend: Vec<String> = slint::Model::iter(&c.get_placeholder_legend())
        .map(|s| s.to_string())
        .collect();
    if legend.len() != 12 {
        failures.push(format!("the placeholder legend: {legend:?}"));
    }
    for l in &legend {
        match items.iter().find(|t| &t.text == l) {
            Some(t) if !t.input && look_is(t, SANS, 400, 14.0, 0.0, Some(C_MUTED)) => {}
            other => failures.push(format!("{l:?}: {other:?}")),
        }
        tops.push((l.clone(), top_where(&items, |t| &t.text == l)));
    }
    tops.push((
        "the first-word text".to_owned(),
        top_where(&items, |t| t.text == refugium_view::create::FIRST_WORD_TEXT),
    ));
    let tops: Vec<(&str, Option<f32>)> = tops.iter().map(|(n, y)| (n.as_str(), *y)).collect();
    in_order("Minted's details", &tops, &mut failures);
    if let (Some(p), Some(Some(first))) = (panels.first(), tops.first().map(|t| t.1))
        && p.absolute_position().y > first
    {
        failures.push("the legend above the panel".to_owned());
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_minted_save_on_screen() {
    let mut failures = Vec::new();
    let app = minted_example();
    let c = app.global::<CreateBridge>();
    press(&app, "Save as text file…");
    pump_once();
    let field = ElementHandle::find_by_accessible_label(&app, "Save to")
        .find(|e| e.accessible_role() == Some(AccessibleRole::TextInput))
        .expect("the path field");
    let value = field.accessible_value().unwrap_or_default().to_string();
    if !value.ends_with("kit-notes-881b843e8775d317.txt") {
        failures.push(format!("the dialog at {value:?}"));
    }
    if slint::Model::row_count(&c.get_todos()) != 4 || !c.get_saved_to().is_empty() {
        failures.push("before the save: not four to-dos, or a Saved to".to_owned());
    }
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("round_screens_save");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("kit.txt");
    let _ = std::fs::remove_file(&path);
    field.set_accessible_value(path.display().to_string());
    // Two buttons are labelled Save (the header's and the dialog's): the
    // dialog's by its element id (save/load r1-m10).
    common::press_id(&app, "CreateScreen::kit-notes-save");
    pump_once();
    assert!(path.is_file(), "nothing saved");
    let saved = format!("Saved to {}.", path.display());
    let items = shown_items(&app);
    match items.iter().find(|t| t.input && t.text == saved) {
        Some(t) => {
            if !look_is(t, SANS, 400, 15.0, 0.0, Some(C_TEXT)) {
                failures.push(format!("Saved to: {}", describe(t)));
            }
            let mark = common::paths(app.window()).into_iter().find(|p| {
                p.commands == CHECK_D && (p.rect.1 - t.rect.1).abs() < 8.0 && p.rect.0 < t.rect.0
            });
            if mark.as_ref().is_none_or(|p| p.stroke != C_ICE) {
                failures.push(format!("Saved to's mark: {mark:?}"));
            }
            let save_bottom = by_role(&app, AccessibleRole::Button, "Save as text file…")
                .map_or(f32::MAX, |e| e.absolute_position().y + e.size().height);
            if t.rect.1 < save_bottom {
                failures.push("Saved to above the buttons".to_owned());
            }
        }
        None => failures.push(format!("no block {saved:?}")),
    }
    let todos: Vec<String> = slint::Model::iter(&c.get_todos())
        .map(|s| s.to_string())
        .collect();
    if todos.len() != 3 || todos.iter().any(|t| t.starts_with("Save the card")) {
        failures.push(format!("after the save: {todos:?}"));
    }
    assert!(c.invoke_open_step(5));
    pump_once();
    let items = shown_items(&app);
    let last_input = items
        .iter()
        // Create's finish (SP-4 item 3) is the step's last block, below the saved-to input.
        .filter(|t| t.within("Step5") && !t.within("FinishBlock"))
        .max_by(|a, b| a.rect.1.total_cmp(&b.rect.1));
    match last_input {
        Some(t) if t.input && t.text == saved => {}
        other => failures.push(format!("step 5's last text: {other:?}")),
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_minted_warnings_on_screen() {
    let mut failures = Vec::new();
    let sc = ScriptedCore::new().synced(now());
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    let b = app.global::<CreateBridge>();
    to_start(&app);
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    b.invoke_set_advanced(true);
    b.invoke_choose_slot("classic".into());
    // The example's rows and records (Advanced and `classic` are kept).
    create_step4(&app);
    sc.reply(Method::GetBlockchainInfo, tip());
    press(&app, "Mint");
    pump_until(&app, "the Mint", idle);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    let warnings: Vec<String> = slint::Model::iter(&b.get_warnings())
        .map(|w| w.text.to_string())
        .collect();
    if warnings.len() != 1
        || !warnings[0].starts_with("warning: `--preset classic` repeats rows on this template:")
    {
        failures.push(format!("the warnings: {warnings:?}"));
    }
    let items = shown_items(&app);
    let last_todo = slint::Model::iter(&b.get_todos())
        .last()
        .map(|s| s.to_string())
        .unwrap_or_default();
    if let Some(w) = warnings.first() {
        match items.iter().find(|t| t.input && &t.text == w) {
            Some(t) => {
                if !(t.within("SelectableNotice") && t.color == C_AMBER && t.size == Some(14.0)) {
                    failures.push(format!("the warning: {}", describe(t)));
                }
                let todo = top_where(&items, |i| i.input && i.text == last_todo);
                let keep = top_where(&items, |i| !i.input && i.text == "Keep a copy");
                if !(todo.is_some_and(|y| y < t.rect.1) && keep.is_some_and(|y| y > t.rect.1)) {
                    failures.push(format!(
                        "the warning at {} not between the last to-do ({todo:?}) and Keep a copy \
                         ({keep:?})",
                        t.rect.1
                    ));
                }
                let icon = common::paths(app.window()).into_iter().any(|p| {
                    p.commands.starts_with("M12 3 L22 20 H2 Z") && (p.rect.1 - t.rect.1).abs() < 8.0
                });
                if !icon {
                    failures.push("the warning's icon".to_owned());
                }
            }
            None => failures.push(format!("no block {w:?}")),
        }
    }
    if items
        .iter()
        .any(|t| t.text.starts_with("warning: slots 0-16 end at epoch"))
    {
        failures.push("the set-end line outside the details".to_owned());
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_remint_refused_on_screen() {
    let mut failures = Vec::new();
    let app = refused_remint();
    let items = shown_items(&app);
    let lead = "mr refused to mint this Refugium. One seed fills Key 1 of 3 and Key 2 of 3, which sign \
                together, so the quorum is weaker than it looks. Choose another seed for one of \
                them at step 2, or, in Advanced, tick `--same-seed` above to accept it.";
    let reason = "Correct it at step 2, then press Mint again.";
    let tick =
        by_role(&app, AccessibleRole::Checkbox, "--same-seed").map(|e| e.absolute_position().y);
    let tops = [
        (
            "Refugium minted",
            top_where(&items, |t| !t.input && t.text == "Refugium minted"),
        ),
        ("the --same-seed tick", tick),
        (
            "This Mint was refused",
            top_where(&items, |t| !t.input && t.text == "This Mint was refused"),
        ),
        ("the lead", top_where(&items, |t| t.input && t.text == lead)),
        (
            "the failure line",
            top_where(&items, |t| {
                t.input && t.text.starts_with("mr: seats @0 and @1 hold one seed")
            }),
        ),
        (
            "the reason",
            top_where(&items, |t| !t.input && t.text == reason),
        ),
    ];
    in_order("a re-Mint refused", &tops, &mut failures);
    if let Some(t) = items.iter().find(|t| t.text == "This Mint was refused")
        && !look_is(t, CINZEL, 600, 19.0, 0.57, Some(C_TEXT))
    {
        failures.push(format!("the heading: {}", describe(t)));
    }
    let shows: Vec<ElementHandle> = ElementHandle::find_by_accessible_label(&app, "Show details")
        .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .collect();
    if shows.len() != 2 || shows.iter().any(|e| e.accessible_expanded() != Some(false)) {
        failures.push(format!("{} \"Show details\", both closed", shows.len()));
    }
    if let Some(lower) = shows
        .iter()
        .max_by(|a, b| a.absolute_position().y.total_cmp(&b.absolute_position().y))
    {
        lower.invoke_accessible_default_action();
        pump_once();
        let panels: Vec<ElementHandle> =
            ElementHandle::find_by_element_type_name(&app, "MrPanel").collect();
        let heading = top_where(&shown_items(&app), |t| t.text == "This Mint was refused");
        if panels.len() != 1 || heading.is_none_or(|h| panels[0].absolute_position().y < h) {
            failures.push(format!(
                "the lower opened: {} panels, the heading at {heading:?}",
                panels.len()
            ));
        }
        let still: usize = ElementHandle::find_by_accessible_label(&app, "Show details")
            .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
            .count();
        if still != 1 {
            failures.push(format!("{still} \"Show details\" still closed, not 1"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ---- Walk-2 PR 3, S9: step 5's screen and the bar's Save (D24-E28) ---------

const C_HEIR: Color = Color::from_rgb_u8(0xC9, 0xB6, 0xF2);
const C_LINE: Color = Color::from_rgb_u8(0x16, 0x29, 0x4A);
const C_TILE_TEXT: Color = Color::from_rgb_u8(0x1D, 0x2A, 0x3C);

/// The kit cards on screen, in reading order.
fn kit_cards(app: &AppWindow) -> Vec<ElementHandle> {
    let mut v: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(app, "KitCardView").collect();
    v.sort_by(|a, b| {
        let (pa, pb) = (a.absolute_position(), b.absolute_position());
        pa.y.total_cmp(&pb.y).then(pa.x.total_cmp(&pb.x))
    });
    v
}

fn rect_of(e: &ElementHandle) -> (f32, f32, f32, f32) {
    let (p, s) = (e.absolute_position(), e.size());
    (p.x, p.y, s.width, s.height)
}

fn inside(inner: (f32, f32, f32, f32), outer: (f32, f32, f32, f32)) -> bool {
    inner.0 >= outer.0 - 0.5
        && inner.1 >= outer.1 - 0.5
        && inner.0 + inner.2 <= outer.0 + outer.2 + 0.5
        && inner.1 + inner.3 <= outer.1 + outer.3 + 0.5
}

/// The tiles drawn inside `area`: (x, y, w, h) of each `PlateTile`, in
/// reading order.
fn tiles_in(app: &AppWindow, area: (f32, f32, f32, f32)) -> Vec<(f32, f32, f32, f32)> {
    let mut v: Vec<(f32, f32, f32, f32)> =
        ElementHandle::find_by_element_type_name(app, "PlateTile")
            .map(|e| rect_of(&e))
            .filter(|r| inside(*r, area))
            .collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v
}

/// Step 5 of `app` (Minted), at `width` x `height`.
fn step5_at(app: &AppWindow, width: f32, height: f32) {
    assert!(app.global::<CreateBridge>().invoke_open_step(5));
    app.window()
        .set_size(slint::LogicalSize::new(width, height));
    pump_once();
}

#[test]
fn create_step5_kits_on_screen() {
    let mut failures = Vec::new();
    let app = minted_example();
    step5_at(&app, 1440.0, 2400.0);
    let items = shown_items(&app);
    let input = |t: &str| top_where(&items, |i| i.input && i.text == t);
    let label = |t: &str| top_where(&items, |i| !i.input && i.text == t);
    match items
        .iter()
        .find(|t| t.input && t.text == "Plates to engrave: 6")
    {
        Some(t) if look_is(t, SANS, 400, 15.0, 0.0, Some(C_TEXT)) => {}
        other => failures.push(format!("the plate total: {other:?}")),
    }
    let cards = kit_cards(&app);
    if cards.len() != 2 {
        failures.push(format!("{} kit cards", cards.len()));
    }
    let rects: Vec<(f32, f32, f32, f32)> = cards.iter().map(rect_of).collect();
    if rects.len() == 2
        && ((rects[0].1 - rects[1].1).abs() > 0.5
            || (rects[1].0 - rects[0].0 - rects[0].2 - 16.0).abs() > 0.5)
    {
        failures.push(format!(
            "the two cards not side by side, 16 px apart: {rects:?}"
        ));
    }
    for r in &rects {
        match common::boxes(app.window()).into_iter().find(|b| {
            (b.rect.0 - r.0).abs() < 0.5 && (b.rect.1 - r.1).abs() < 0.5 && b.within("KitCardView")
        }) {
            Some(b)
                if b.background == C_PANEL
                    && (b.border_width - 1.0).abs() < 0.01
                    && b.border_color == C_LINE
                    && (b.radius - 16.0).abs() < 0.01 => {}
            other => failures.push(format!("a kit card's frame: {other:?}")),
        }
    }
    // Each card a group: its title its label, its `spoken` its description,
    // not a Tab stop (D24-E34 (4)).
    let c = app.global::<CreateBridge>();
    let want: Vec<(String, String)> = slint::Model::iter(&c.get_kit_cards())
        .map(|k| (k.title.to_string(), k.spoken.to_string()))
        .collect();
    for (e, (title, spoken)) in cards.iter().zip(&want) {
        if e.accessible_role() != Some(AccessibleRole::Groupbox)
            || e.accessible_label().as_deref() != Some(title.as_str())
            || e.accessible_description().as_deref() != Some(spoken.as_str())
        {
            failures.push(format!(
                "{title}: {:?} {:?} {:?}",
                e.accessible_role(),
                e.accessible_label(),
                e.accessible_description()
            ));
        }
    }
    if let Some(ann) = rects.first().copied() {
        let in_ann = |t: &common::TextItem| inside(t.rect, ann);
        let title = items.iter().find(|t| in_ann(t) && t.text == "Ann's kit");
        let plates = items.iter().find(|t| in_ann(t) && t.text == "3 plates");
        match (title, plates) {
            (Some(t), Some(p)) => {
                if !look_is(t, CINZEL, 600, 19.0, 0.57, Some(C_TEXT)) {
                    failures.push(format!("Ann's title: {}", describe(t)));
                }
                if !look_is(p, SANS, 400, 14.0, 0.0, Some(C_MUTED))
                    || (p.rect.1 - t.rect.1).abs() > 8.0
                    || (p.rect.0 + p.rect.2 - (ann.0 + ann.2 - 20.0)).abs() > 0.5
                {
                    failures.push(format!(
                        "Ann's plate count: {} (card right {})",
                        describe(p),
                        ann.0 + ann.2
                    ));
                }
            }
            other => failures.push(format!("Ann's title line: {other:?}")),
        }
        for (t, want) in [
            ("Creator · creator in mr's text", true),
            (
                "3 plates: the Refugium plate; seed plate B; key plate for Heir",
                true,
            ),
        ] {
            match items.iter().find(|i| in_ann(i) && i.text == t) {
                Some(i) if want && look_is(i, SANS, 400, 14.0, 0.0, Some(C_MUTED)) && !i.input => {}
                other => failures.push(format!("{t:?}: {other:?}")),
            }
        }
        let tiles = tiles_in(&app, ann);
        if tiles.len() != 3
            || tiles
                .iter()
                .any(|t| (t.2 - 58.0).abs() > 0.01 || (t.3 - 72.0).abs() > 0.01)
            || tiles
                .windows(2)
                .any(|w| (w[1].0 - w[0].0 - w[0].2 - 8.0).abs() > 0.5)
        {
            failures.push(format!("Ann's tiles: {tiles:?}"));
        }
        for (kind, mark) in [("MR1", "\u{25CA}"), ("MS1", "B"), ("MK1", "P")] {
            let k = items
                .iter()
                .find(|i| in_ann(i) && i.text == kind && i.within("PlateTile"));
            let m = items
                .iter()
                .find(|i| in_ann(i) && i.text == mark && i.within("PlateTile"));
            match (k, m) {
                (Some(k), Some(m))
                    if look_is(k, MONO, 400, 12.0, 0.96, Some(C_TILE_TEXT))
                        && look_is(m, CINZEL, 700, 20.0, 0.0, Some(C_TILE_TEXT)) => {}
                other => failures.push(format!("Ann's tile {kind} {mark}: {other:?}")),
            }
        }
        if !common::dump(&app).iter().any(|n| {
            n.role == AccessibleRole::Button
                && n.label == "Show this kit's notes"
                && inside((n.x, n.y, n.w, n.h), ann)
        }) {
            failures.push("Ann's \"Show this kit's notes\"".to_owned());
        }
    }
    if let Some(ben) = rects.get(1).copied() {
        let in_ben = |t: &common::TextItem| inside(t.rect, ben);
        let tag = items.iter().find(|t| in_ben(t) && t.text == "SEALED");
        let bag = common::boxes(app.window()).into_iter().find(|b| {
            inside(b.rect, ben) && (b.border_width - 2.0).abs() < 0.01 && b.border_color == C_HEIR
        });
        match (tag, &bag) {
            (Some(t), Some(b)) => {
                if !look_is(t, SANS, 600, 12.0, 0.72, Some(C_HEIR)) || t.rect.1 >= b.rect.1 {
                    failures.push(format!("the tag: {}", describe(t)));
                }
                if (b.radius - 10.0).abs() > 0.01 {
                    failures.push(format!("the bag's radius: {}", b.radius));
                }
                let tiles = tiles_in(&app, ben);
                let bagged: Vec<_> = tiles.iter().filter(|r| inside(**r, b.rect)).collect();
                let seed: Vec<_> = tiles.iter().filter(|r| !inside(**r, b.rect)).collect();
                if bagged.len() != 2
                    || (bagged[0].0 - b.rect.0 - 6.0).abs() > 0.5
                    || (bagged[0].1 - b.rect.1 - 6.0).abs() > 0.5
                    || (bagged[1].0 - bagged[0].0 - bagged[0].2 - 8.0).abs() > 0.5
                {
                    failures.push(format!("the bag's tiles: {bagged:?} in {:?}", b.rect));
                }
                match seed.first() {
                    Some(s)
                        if seed.len() == 1
                            && (s.0 - (b.rect.0 + b.rect.2) - 8.0).abs() <= 0.5
                            && bagged.first().is_some_and(|c| (s.1 - c.1).abs() <= 0.5) => {}
                    other => failures.push(format!(
                        "the seed tile {other:?} after the bag {:?} (bagged {bagged:?})",
                        b.rect
                    )),
                }
                let ms1 = items.iter().find(|i| in_ben(i) && i.text == "MS1");
                let p = items
                    .iter()
                    .find(|i| in_ben(i) && i.text == "P" && i.within("PlateTile"));
                if let (Some(k), Some(m), Some(s)) = (ms1, p, seed.first())
                    && !(inside(k.rect, **s) && inside(m.rect, **s))
                {
                    failures.push("the seed tile is not MS1 P".to_owned());
                }
            }
            other => failures.push(format!("Ben's tag and bag: {other:?}")),
        }
    }
    // No card text is a block or a Tab stop.
    let stops: Vec<Node> = interactive(&app);
    for r in &rects {
        for t in items.iter().filter(|t| inside(t.rect, *r) && t.input) {
            failures.push(format!("a block in a card: {:?}", t.text));
        }
        for n in stops.iter().filter(|n| inside((n.x, n.y, n.w, n.h), *r)) {
            if n.role != AccessibleRole::Button {
                failures.push(format!("a stop in a card: {n:?}"));
            }
        }
    }
    let last_card = rects.iter().map(|r| r.1 + r.3).fold(0.0f32, f32::max);
    let tops = [
        ("the plate total", input("Plates to engrave: 6")),
        ("the cards' bottom", Some(last_card)),
        (
            "the mk encode note",
            label(refugium_view::create::MK_ENCODE_NOTE),
        ),
        (
            "the checklist sentence",
            label(refugium_view::create::CHECKLIST_SENTENCE),
        ),
        (
            "Show the closing checklist",
            by_role(&app, AccessibleRole::Button, "Show the closing checklist")
                .map(|e| e.absolute_position().y),
        ),
        (
            "Show mr's other plate lines",
            by_role(&app, AccessibleRole::Button, "Show mr's other plate lines")
                .map(|e| e.absolute_position().y),
        ),
    ];
    in_order("step 5", &tops, &mut failures);
    for (t, look) in [
        (refugium_view::create::MK_ENCODE_NOTE, (14.0, C_MUTED)),
        (refugium_view::create::CHECKLIST_SENTENCE, (15.0, C_TEXT)),
    ] {
        match items.iter().find(|i| i.text == t) {
            Some(i) if !i.input && look_is(i, SANS, 400, look.0, 0.0, Some(look.1)) => {}
            other => failures.push(format!("{t:?}: {other:?}")),
        }
    }
    // C9-16 row 5 (C9-3 item 5): the end note leaves step 5.
    if items.iter().any(|t| t.text.starts_with("Create ends here")) {
        failures.push("the end note is shown".to_owned());
    }
    for t in ["creator: Ann", "Kits", "Closing checklist"] {
        if items.iter().any(|i| i.text == t) {
            failures.push(format!("{t:?} shown"));
        }
    }
    // Narrow (565 px, the step's content 525 px wide): two in a row.
    app.window()
        .set_size(slint::LogicalSize::new(565.0, 2400.0));
    pump_once();
    let rects: Vec<(f32, f32, f32, f32)> = kit_cards(&app).iter().map(rect_of).collect();
    if rects.len() != 2 || (rects[0].1 - rects[1].1).abs() > 0.5 {
        failures.push(format!("565 px: not two in a row: {rects:?}"));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_step5_disclosures_on_screen() {
    let mut failures = Vec::new();
    let app = minted_example();
    // Tall enough that every open block and button stays in the view.
    step5_at(&app, 1440.0, 40000.0);
    let c = app.global::<CreateBridge>();
    let cards = kit_cards(&app);
    let (ann, ben) = (rect_of(&cards[0]), rect_of(&cards[1]));
    let button_in = |label: &str, area: (f32, f32, f32, f32)| {
        ElementHandle::find_by_accessible_label(&app, label).find(|e| {
            e.accessible_role() == Some(AccessibleRole::Button) && inside(rect_of(e), area)
        })
    };
    button_in("Show this kit's notes", ann)
        .expect("Ann's \"Show this kit's notes\"")
        .invoke_accessible_default_action();
    pump_once();
    let notes = slint::Model::row_data(&c.get_kit_cards(), 0)
        .unwrap()
        .notes
        .to_string();
    let ann_now = rect_of(&kit_cards(&app)[0]);
    if button_in("Hide this kit's notes", ann_now).is_none() {
        failures.push("Ann's not \"Hide this kit's notes\"".to_owned());
    }
    let blocks: Vec<common::TextItem> = shown_items(&app)
        .into_iter()
        .filter(|t| t.input && inside(t.rect, ann_now))
        .collect();
    match blocks.as_slice() {
        [b] if b.text == notes
            && look_is(b, MONO, 400, 14.0, 0.0, Some(C_TEXT))
            && notes == refugium_view::mr_panel::for_mono(&notes)
            && notes.starts_with("kit creator (creator):") => {}
        other => failures.push(format!("Ann's notes block: {other:?}")),
    }
    let ben_now = rect_of(&kit_cards(&app)[1]);
    if button_in("Show this kit's notes", ben_now).is_none() {
        failures.push("Ben's opened too".to_owned());
    }
    let _ = ben;
    press(&app, "Show the closing checklist");
    pump_once();
    if by_role(&app, AccessibleRole::Button, "Hide the closing checklist").is_none()
        || !shown_items(&app).iter().any(|t| {
            t.input
                && t.text == c.get_checklist_text().as_str()
                && t.text.starts_with("closing checklist:")
        })
    {
        failures.push("the checklist not open".to_owned());
    }
    press(&app, "Show mr's other plate lines");
    pump_once();
    let other = c.get_other_lines_text().to_string();
    if other.lines().count() != 8 || !shown_items(&app).iter().any(|t| t.input && t.text == other) {
        failures.push(format!("mr's other lines: {other:?}"));
    }
    assert!(c.invoke_open_step(4));
    pump_once();
    assert!(c.invoke_open_step(5));
    pump_once();
    let cards = kit_cards(&app);
    let (ann, ben) = (rect_of(&cards[0]), rect_of(&cards[1]));
    if button_in("Hide this kit's notes", ann).is_none()
        || button_in("Show this kit's notes", ben).is_none()
        || by_role(&app, AccessibleRole::Button, "Hide the closing checklist").is_none()
        || by_role(&app, AccessibleRole::Button, "Hide mr's other plate lines").is_none()
    {
        failures.push("not kept through steps 4 and 5".to_owned());
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_step5_executor_on_screen() {
    let mut failures = Vec::new();
    let sc = ScriptedCore::new().synced(now());
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    create_steps_1_and_2(&app);
    let b = app.global::<CreateBridge>();
    let ben = slint::Model::row_data(&b.get_rows(), 1).unwrap().id;
    let eve = b.invoke_add_participant();
    b.invoke_tick_row_role(eve, common::role_index("helper"), true);
    b.invoke_set_name(eve, "Eve".into());
    b.invoke_set_heir_card(ben, format!("executor:{eve}").into());
    assert!(b.invoke_open_step(3));
    pump_until(&app, "step 3's path call", idle);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.invoke_open_step(4));
    sc.reply(Method::GetBlockchainInfo, tip());
    press(&app, "Mint");
    pump_until(&app, "the Mint", idle);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    step5_at(&app, 1440.0, 2400.0);
    let items = shown_items(&app);
    if !items
        .iter()
        .any(|t| t.input && t.text == "Plates to engrave: 7")
    {
        failures.push("no \"Plates to engrave: 7\"".to_owned());
    }
    let cards = kit_cards(&app);
    let titled = |title: &str| {
        cards
            .iter()
            .find(|e| e.accessible_label().as_deref() == Some(title))
            .map(rect_of)
    };
    match titled("Ben's kit") {
        Some(r) => {
            let in_ben = |t: &common::TextItem| inside(t.rect, r);
            for t in ["1 plate", "1 plate: seed plate P"] {
                if !items.iter().any(|i| in_ben(i) && i.text == t && !i.input) {
                    failures.push(format!("Ben's {t:?}"));
                }
            }
            let line = "The Refugium plate and this heir's key plates are in Eve's kit.";
            match items.iter().find(|i| in_ben(i) && i.text == line) {
                Some(i) if !i.input && look_is(i, SANS, 400, 14.0, 0.0, Some(C_MUTED)) => {}
                other => failures.push(format!("the no-card line: {other:?}")),
            }
            let tiles = tiles_in(&app, r);
            let kinds: Vec<&str> = items
                .iter()
                .filter(|i| in_ben(i) && i.within("PlateTile") && i.text.starts_with('M'))
                .map(|i| i.text.as_str())
                .collect();
            if tiles.len() != 1 || kinds != ["MS1"] {
                failures.push(format!("Ben's tiles: {tiles:?} {kinds:?}"));
            }
            if items.iter().any(|i| in_ben(i) && i.text == "SEALED") {
                failures.push("Ben's kit sealed".to_owned());
            }
        }
        None => failures.push("no Ben's kit".to_owned()),
    }
    match titled("Eve's kit") {
        Some(r) => {
            if !items
                .iter()
                .any(|i| inside(i.rect, r) && i.text == "Executor · helper1 in mr's text")
            {
                failures.push("Eve's role line".to_owned());
            }
        }
        None => failures.push("no Eve's kit".to_owned()),
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_step5_bar_save_on_screen() {
    let mut failures = Vec::new();
    let app = minted_example();
    let c = app.global::<CreateBridge>();
    assert!(c.invoke_open_step(5));
    pump_once();
    let labels: Vec<String> = bar_buttons(&app).into_iter().map(|b| b.0).collect();
    if labels
        != [
            "Back to Check and mint",
            "Save as text file…",
            "Continue to Engrave",
        ]
    {
        failures.push(format!("the bar: {labels:?}"));
    }
    let page = ElementHandle::find_by_element_type_name(&app, "RoundPage")
        .next()
        .map(|e| rect_of(&e))
        .unwrap();
    if common::dump(&app).iter().any(|n| {
        n.role == AccessibleRole::Button
            && n.label == "Save as text file…"
            && inside((n.x, n.y, n.w, n.h), page)
    }) {
        failures.push("a Save in the page".to_owned());
    }
    press(&app, "Save as text file…");
    pump_once();
    let field = ElementHandle::find_by_accessible_label(&app, "Save to")
        .find(|e| e.accessible_role() == Some(AccessibleRole::TextInput));
    match field.and_then(|f| f.accessible_value()) {
        Some(v) if v.ends_with("kit-notes-881b843e8775d317.txt") && c.get_save_open() => {}
        other => failures.push(format!("the save dialog: {other:?}")),
    }
    // Save's gate: the kept card's consent unticked.
    let app = refused_remint();
    let c = app.global::<CreateBridge>();
    assert!(c.invoke_open_step(5));
    pump_once();
    let wait = "Tick the consent again to save this Refugium.";
    match by_role(&app, AccessibleRole::Button, "Save as text file…") {
        Some(s)
            if s.accessible_enabled() == Some(false)
                && s.accessible_description().as_deref() == Some(wait)
                && c.get_bar_reason() == wait => {}
        other => failures.push(format!(
            "the bar's Save while it waits: {:?} {:?} {:?}",
            other.as_ref().map(|s| s.accessible_enabled()),
            other.as_ref().map(|s| s.accessible_description()),
            c.get_bar_reason()
        )),
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ---- D24-E35: warning lines above the fold, the note under a tip warning ------

/// A window Synced at a tip of height 100, its start-up Connect run.
fn app_at_100() -> (ScriptedCore, AppWindow) {
    let sc = ScriptedCore::new().synced_but(now(), Method::GetBlockchainInfo, tip_at(100));
    let app = app_with(&sc, &TestClock::default());
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 2400.0));
    start_up(&app);
    (sc, app)
}

/// `W1` and `W2` whole.
fn tip_lines() -> [String; 2] {
    [format!("warning: {TIP_W1}"), format!("warning: {TIP_W2}")]
}

/// The closed "Show details" buttons' tops, in order.
fn closed_details_tops(app: &AppWindow) -> Vec<f32> {
    let mut v: Vec<f32> = ElementHandle::find_by_accessible_label(app, "Show details")
        .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .filter(|e| e.accessible_expanded() == Some(false))
        .map(|e| e.absolute_position().y)
        .collect();
    v.sort_by(f32::total_cmp);
    v
}

/// Press every "Show details" button on screen (each opens), at most as
/// many presses as closed buttons were found first (whole-diff r1 M-2): a
/// press that leaves its button closed fails loudly, never loops.
fn open_all_details(app: &AppWindow) {
    let closed = || {
        ElementHandle::find_by_accessible_label(app, "Show details")
            .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
            .collect::<Vec<_>>()
    };
    let bound = closed().len();
    for _ in 0..bound {
        let Some(e) = closed().into_iter().next() else {
            return;
        };
        e.invoke_accessible_default_action();
        pump_once();
    }
    let left = closed().len();
    assert!(
        left == 0,
        "open_all_details: {left} \"Show details\" still closed after {bound} presses \
         (a press that does not open its panel)"
    );
}

/// The visible text items whose top is in `lo..hi` and that `f` matches.
fn items_in(
    items: &[common::TextItem],
    lo: f32,
    hi: f32,
    f: impl Fn(&common::TextItem) -> bool,
) -> Vec<common::TextItem> {
    items
        .iter()
        .filter(|t| t.rect.1 >= lo && t.rect.1 < hi && f(t))
        .cloned()
        .collect()
}

/// Whether a warning icon's path has its top within 8 px of `top`.
fn icon_at(app: &AppWindow, top: f32) -> bool {
    common::paths(app.window())
        .into_iter()
        .any(|p| p.commands.starts_with("M12 3 L22 20 H2 Z") && (p.rect.1 - top).abs() < 8.0)
}

/// The block of mr's warning line `line` in `lo..hi`: the amber notice's
/// look (§4.1.1 "Warnings above the fold") and its icon; its top.
fn warning_block(
    what: &str,
    app: &AppWindow,
    items: &[common::TextItem],
    (lo, hi): (f32, f32),
    line: &str,
    failures: &mut Vec<String>,
) -> Option<f32> {
    let found = items_in(items, lo, hi, |t| t.input && t.text == line);
    let Some(t) = found.first() else {
        failures.push(format!("{what}: no block {line:?}"));
        return None;
    };
    if found.len() != 1 {
        failures.push(format!("{what}: {} blocks {line:?}", found.len()));
    }
    if !(t.within("SelectableNotice") && look_is(t, SANS, 400, 14.0, 0.0, Some(C_AMBER))) {
        failures.push(format!("{what}: the line's look: {}", describe(t)));
    }
    if !icon_at(app, t.rect.1) {
        failures.push(format!("{what}: no warning icon at {line:?}"));
    }
    Some(t.rect.1)
}

/// The tip note's texts in `lo..hi`: exactly one, the hint role's look,
/// not a block, no icon; its top.
fn tip_note(
    what: &str,
    app: &AppWindow,
    items: &[common::TextItem],
    (lo, hi): (f32, f32),
    failures: &mut Vec<String>,
) -> Option<f32> {
    let note = app.global::<CreateBridge>().get_tip_note().to_string();
    if note != refugium_view::create::TIP_NOTE {
        failures.push(format!("{what}: the bridge's tip-note is {note:?}"));
    }
    let found = items_in(items, lo, hi, |t| t.text == refugium_view::create::TIP_NOTE);
    if found.len() != 1 {
        failures.push(format!("{what}: {} tip notes, not 1", found.len()));
    }
    let t = found.first()?;
    if t.input || !look_is(t, SANS, 400, 14.0, 0.0, Some(C_MUTED)) {
        failures.push(format!("{what}: the note's look: {}", describe(t)));
    }
    if icon_at(app, t.rect.1) {
        failures.push(format!("{what}: a warning icon at the note"));
    }
    Some(t.rect.1)
}

/// R-5 (build STOP 1 ruling): `check_blocks` closed and open on `app_with`'s
/// 1440 x 40000 window, the tour's, so that no block is below the window; the
/// row's measures stay at 1440 x 2400. Each row calls this last, after its
/// measures.
fn blocks_closed_and_open(name: &str, app: &AppWindow, failures: &mut Vec<String>) {
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    pump_once();
    check_blocks(&format!("{name}, closed"), app, failures);
    open_all_details(app);
    check_blocks(&format!("{name}, open"), app, failures);
}

#[test]
fn create_step3_warnings_on_screen() {
    let mut failures = Vec::new();
    let (_sc, app) = app_at_100();
    create_step3(&app);
    let b = app.global::<CreateBridge>();
    assert_eq!(b.get_path_state(), 1, "mr's path line");
    let items = shown_items(&app);
    let seats_bottom = items
        .iter()
        .filter(|t| t.within("KeySeatBlock"))
        .map(|t| t.rect.1 + t.rect.3)
        .reduce(f32::max)
        .expect("the seat blocks");
    let details = closed_details_tops(&app);
    let button = details.first().copied().expect("step 3's Show details");
    if details.len() != 1 {
        failures.push(format!("{} closed Show details, not 1", details.len()));
    }
    let [w1, w2] = tip_lines();
    let whole = (f32::MIN, f32::MAX);
    let t1 = warning_block("place 1 W1", &app, &items, whole, &w1, &mut failures);
    let t2 = warning_block("place 1 W2", &app, &items, whole, &w2, &mut failures);
    let note = tip_note("place 1", &app, &items, whole, &mut failures);
    in_order(
        "place 1",
        &[
            ("the seat blocks' bottom", Some(seats_bottom)),
            ("W1", t1),
            ("W2", t2),
            ("the note", note),
            ("Show details", Some(button)),
        ],
        &mut failures,
    );
    blocks_closed_and_open("place 1", &app, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_refused_warnings_on_screen() {
    let mut failures = Vec::new();
    let (sc, app) = app_at_100();
    create_step3(&app);
    let b = app.global::<CreateBridge>();
    b.invoke_edit_key(0, REC1.trim_start_matches("@1=").into());
    b.invoke_edit_key(1, REC0.trim_start_matches("@0=").into());
    assert!(b.invoke_open_step(4));
    sc.reply(Method::GetBlockchainInfo, tip_at(100));
    press(&app, "Mint");
    pump_until(&app, "the Mint", idle);
    assert!(b.get_has_shown(), "refused: {}", b.get_job_text());
    let items = shown_items(&app);
    let whole = (f32::MIN, f32::MAX);
    let lead = top_where(&items, |t| {
        t.input
            && t.text.starts_with(
                "mr refused to mint this Refugium. Owner, Heir: the key record is not at the seat's \
                 path.",
            )
    });
    let failure = top_where(&items, |t| {
        t.input && t.text.starts_with("mr: seat @0: record 1 is at")
    });
    let reason = top_where(&items, |t| {
        !t.input && t.text == "Correct it at step 3, then press Mint again."
    });
    let [w1, w2] = tip_lines();
    let t1 = warning_block("place 3 W1", &app, &items, whole, &w1, &mut failures);
    let t2 = warning_block("place 3 W2", &app, &items, whole, &w2, &mut failures);
    let note = tip_note("place 3", &app, &items, whole, &mut failures);
    let button = closed_details_tops(&app)
        .into_iter()
        .find(|y| lead.is_some_and(|l| *y > l));
    in_order(
        "place 3",
        &[
            ("the lead", lead),
            ("the failure line", failure),
            ("the reason", reason),
            ("W1", t1),
            ("W2", t2),
            ("the note", note),
            ("Show details", button),
        ],
        &mut failures,
    );
    blocks_closed_and_open("place 3", &app, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_remint_refused_warnings_on_screen() {
    let mut failures = Vec::new();
    let sc = ScriptedCore::new().synced_but(now(), Method::GetBlockchainInfo, tip_at(100));
    let app = refused_remint_on(sc, || tip_at(100));
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 2400.0));
    pump_once();
    let b = app.global::<CreateBridge>();
    let items = shown_items(&app);
    let heading = top_where(&items, |t| !t.input && t.text == "This Mint was refused")
        .expect("This Mint was refused");
    let minted = (f32::MIN, heading);
    let below = (heading, f32::MAX);
    let [w1, w2] = tip_lines();
    // The Minted section (item 5).
    let last_todo = slint::Model::iter(&b.get_todos())
        .last()
        .map(|s| s.to_string())
        .unwrap_or_default();
    let todo = top_where(&items, |t| t.input && t.text == last_todo);
    let m1 = warning_block("Minted W1", &app, &items, minted, &w1, &mut failures);
    let m2 = warning_block("Minted W2", &app, &items, minted, &w2, &mut failures);
    let mnote = tip_note("Minted", &app, &items, minted, &mut failures);
    let s1 = warning_block("Minted SS1", &app, &items, minted, SS1_LINE, &mut failures);
    let s2 = warning_block("Minted SS2", &app, &items, minted, SS2_LINE, &mut failures);
    let keep = top_where(&items, |t| !t.input && t.text == "Keep a copy");
    in_order(
        "the Minted section",
        &[
            ("the last to-do", todo),
            ("W1", m1),
            ("W2", m2),
            ("the note", mnote),
            ("SS1", s1),
            ("SS2", s2),
            ("Keep a copy", keep),
        ],
        &mut failures,
    );
    if items
        .iter()
        .any(|t| t.text.starts_with("warning: slot") && t.text.contains(" at epoch "))
    {
        failures.push("a set-end line shown outside a panel".to_owned());
    }
    // "This Mint was refused" (place 5).
    let lead = items_in(&items, below.0, below.1, |t| {
        t.input
            && t.text.starts_with(
                "mr refused to mint this Refugium. One seed fills Key 1 of 3 and Key 2 of 3,",
            )
    })
    .first()
    .map(|t| t.rect.1);
    let failure = items_in(&items, below.0, below.1, |t| {
        t.input && t.text.starts_with("mr: seats @0 and @1 hold one seed")
    })
    .first()
    .map(|t| t.rect.1);
    let reason = items_in(&items, below.0, below.1, |t| {
        !t.input && t.text == "Correct it at step 2, then press Mint again."
    })
    .first()
    .map(|t| t.rect.1);
    let r1 = warning_block("refused W1", &app, &items, below, &w1, &mut failures);
    let r2 = warning_block("refused W2", &app, &items, below, &w2, &mut failures);
    let rnote = tip_note("refused", &app, &items, below, &mut failures);
    let button = closed_details_tops(&app).into_iter().find(|y| *y > heading);
    in_order(
        "This Mint was refused",
        &[
            ("the lead", lead),
            ("the failure line", failure),
            ("the reason", reason),
            ("W1", r1),
            ("W2", r2),
            ("the note", rnote),
            ("Show details", button),
        ],
        &mut failures,
    );
    let notes = items
        .iter()
        .filter(|t| t.text == refugium_view::create::TIP_NOTE)
        .count();
    if notes != 2 {
        failures.push(format!("{notes} tip notes on the page, not 2"));
    }
    blocks_closed_and_open("place 5", &app, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ---- D24-E35 items 5 and 6: a scripted result on screen (places 2 and 4) -------

/// A constructed result: each `warnings` entry as `warning: <entry>`
/// (through `Report::warn`), then the failure line `mr: <failure>`, with
/// code 1 (`Failure::fail`) or 2 (`Failure::usage`) (R-7).
struct Fixed {
    code: u8,
    failure: &'static str,
    warnings: &'static [&'static str],
}

impl Fixed {
    fn outcome(&self) -> mr_codec::api::Outcome<Option<mr_codec::api::MintedCard>> {
        use mr_codec::api::{Failure as MrFailure, Outcome, Report};
        let mut report = Report::default();
        for w in self.warnings {
            report.warn(*w);
        }
        let failure = match self.code {
            1 => MrFailure::fail(self.failure),
            2 => MrFailure::usage(self.failure),
            other => panic!("Fixed takes code 1 or 2, not {other}"),
        };
        Outcome {
            report,
            result: Err(failure),
        }
    }
}

/// A `CreateApi` that gives a scripted path call, a scripted Mint, or both;
/// `None` calls the real `api::create`.
struct ScriptedCreate {
    path: Option<Fixed>,
    mint: Option<Fixed>,
}

impl refugium_view::create::CreateApi for ScriptedCreate {
    fn create(
        &self,
        req: mr_codec::api::CreateRequest,
        network: Network,
        io: &mut dyn mr_codec::api::Io,
    ) -> mr_codec::api::Outcome<Option<mr_codec::api::MintedCard>> {
        // The path call sends no keys (refugium-view `run.rs`).
        let fixed = if req.keys.keys.is_empty() {
            &self.path
        } else {
            &self.mint
        };
        match fixed {
            Some(f) => f.outcome(),
            None => mr_codec::api::create(req, network, io),
        }
    }
}

/// `app_with`, through `install_round`, its Create on `api`.
fn app_with_api(sc: &ScriptedCore, clock: &TestClock, api: ScriptedCreate) -> AppWindow {
    init();
    let app = AppWindow::new().unwrap();
    common::quiet_settings();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    let installed = shell::install_round(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(clock.clone()),
    );
    installed.create.set_api(std::sync::Arc::new(api));
    std::mem::forget(installed);
    app.show().unwrap();
    app
}

/// `app_with_api` Synced at a tip of height 100 at 1440 x 2400, its
/// start-up Connect run.
fn app_at_100_with(api: ScriptedCreate) -> (ScriptedCore, AppWindow) {
    let sc = ScriptedCore::new().synced_but(now(), Method::GetBlockchainInfo, tip_at(100));
    let app = app_with_api(&sc, &TestClock::default(), api);
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 2400.0));
    start_up(&app);
    (sc, app)
}

#[test]
fn create_step3_other_warnings_on_screen() {
    let mut failures = Vec::new();
    let (_sc, app) = app_at_100_with(ScriptedCreate {
        path: Some(Fixed {
            code: 1,
            failure: "create refused (constructed)",
            warnings: &[TIP_W1, TIP_W2],
        }),
        mint: None,
    });
    create_step3(&app);
    let b = app.global::<CreateBridge>();
    assert_eq!(b.get_path_state(), 2, "another result");
    let items = shown_items(&app);
    let whole = (f32::MIN, f32::MAX);
    let heading = top_where(&items, |t| {
        !t.input && t.text == "Correct what mr names before the paths can be shown."
    });
    let failure = top_where(&items, |t| {
        t.input && t.text == "mr: create refused (constructed)"
    });
    let [w1, w2] = tip_lines();
    let t1 = warning_block("place 2 W1", &app, &items, whole, &w1, &mut failures);
    let t2 = warning_block("place 2 W2", &app, &items, whole, &w2, &mut failures);
    let note = tip_note("place 2", &app, &items, whole, &mut failures);
    let details = closed_details_tops(&app);
    if details.len() != 1 {
        failures.push(format!("{} closed Show details, not 1", details.len()));
    }
    in_order(
        "place 2",
        &[
            ("the heading", heading),
            ("the failure line", failure),
            ("W1", t1),
            ("W2", t2),
            ("the note", note),
            ("Show details", details.first().copied()),
        ],
        &mut failures,
    );
    blocks_closed_and_open("place 2", &app, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_usage_warnings_on_screen() {
    let mut failures = Vec::new();
    let (sc, app) = app_at_100_with(ScriptedCreate {
        path: None,
        mint: Some(Fixed {
            code: 2,
            failure: "usage (constructed)",
            warnings: &[TIP_W1, TIP_W2],
        }),
    });
    create_step4(&app);
    let b = app.global::<CreateBridge>();
    sc.reply(Method::GetBlockchainInfo, tip_at(100));
    press(&app, "Mint");
    pump_until(&app, "the Mint", idle);
    assert!(b.get_has_shown(), "a code 2 result: {}", b.get_job_text());
    let items = shown_items(&app);
    let whole = (f32::MIN, f32::MAX);
    let usage = top_where(&items, |t| t.text == refugium_view::mr_panel::USAGE_TEXT);
    let [w1, w2] = tip_lines();
    let t1 = warning_block("place 4 W1", &app, &items, whole, &w1, &mut failures);
    let t2 = warning_block("place 4 W2", &app, &items, whole, &w2, &mut failures);
    let note = tip_note("place 4", &app, &items, whole, &mut failures);
    let button = closed_details_tops(&app)
        .into_iter()
        .find(|y| usage.is_some_and(|u| *y > u));
    in_order(
        "place 4",
        &[
            ("the usage text", usage),
            ("W1", t1),
            ("W2", t2),
            ("the note", note),
            ("Show details", button),
        ],
        &mut failures,
    );
    blocks_closed_and_open("place 4", &app, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ---- W-38 (walk-2 PR 4 diagnosis): Tab direction after a Shift+Tab ----
//
// Omarchy's default `kb_options` hold `shift:both_capslock_cancel`, which gives
// each Shift key a second level, Caps_Lock (type ALPHABETIC). On Wayland winit
// 0.30.13 names a key from the xkb state as the compositor last set it
// (`common/xkb/state.rs` `get_one_sym_raw`), and on a Shift release that state
// still holds Shift: the release is named Caps_Lock, not Shift.
// i-slint-backend-winit 1.18.1 maps a winit CapsLock to no Slint key (the
// winit column of CapsLock in i-slint-common `key_codes.rs` is empty), so
// `to_slint_key` gives "" and the release is dropped
// (`winitwindowadapter.rs` "Failed to translate the key event"). Slint's
// modifier state is built from Shift key events only (i-slint-core
// `input.rs` `state_update`), so Shift stays held until the window loses
// focus (`window.rs` `activation_changed`). `w38_event_stream_*` sends what
// Slint receives on that keymap.

/// Send one key event.
fn w38_key(app: &AppWindow, pressed: bool, key: slint::platform::Key) {
    let text: slint::SharedString = key.into();
    app.window().dispatch_event(if pressed {
        WindowEvent::KeyPressed { text }
    } else {
        WindowEvent::KeyReleased { text }
    });
    pump_once();
    pump_once();
}

fn w38_focus(app: &AppWindow) -> String {
    focused(app)
        .map(|n| key_of(&n))
        .unwrap_or_else(|e| format!("<{e}>"))
}

/// Tab `n` times; the stops reached.
fn w38_tabs(app: &AppWindow, n: usize) -> Vec<String> {
    (0..n)
        .map(|_| {
            w38_key(app, true, slint::platform::Key::Tab);
            w38_key(app, false, slint::platform::Key::Tab);
            w38_focus(app)
        })
        .collect()
}

/// A winit `ModifiersChanged` report of `state`, as the product's one filter
/// passes it on (D24-E31 item 3): `modifiers::resync`, then two pumps.
fn w38_mods(app: &AppWindow, state: ModifiersState) {
    mr_gui::modifiers::resync(app.window(), state);
    pump_once();
    pump_once();
}

/// Backtab pressed and released; the stop reached.
fn w38_backtab(app: &AppWindow) -> String {
    w38_key(app, true, slint::platform::Key::Backtab);
    w38_key(app, false, slint::platform::Key::Backtab);
    w38_focus(app)
}

/// Shift+Tab as Slint receives it from winit, with the reports Wayland
/// delivers (D24-E31 item 3): Shift's press, a report of Shift held, Tab
/// pressed and released, Shift's release only when the keymap names it
/// something Slint keeps (`release_arrives`), then a report of none held.
fn w38_shift_tab(app: &AppWindow, release_arrives: bool) -> String {
    use slint::platform::Key;
    w38_key(app, true, Key::Shift);
    w38_mods(app, ModifiersState::SHIFT);
    w38_key(app, true, Key::Tab);
    w38_key(app, false, Key::Tab);
    if release_arrives {
        w38_key(app, false, Key::Shift);
    }
    w38_mods(app, ModifiersState::empty());
    w38_focus(app)
}

/// Create step 4 Minted at 1440 x 700, Tabbed to its eighth stop.
fn w38_minted_at_stop_8() -> (AppWindow, Vec<String>) {
    let app = minted_example();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 700.0));
    pump_once();
    let fwd = w38_tabs(&app, 8);
    (app, fwd)
}

/// The top of the card digest's block: it moves when the page scrolls.
fn w38_details_y(app: &AppWindow) -> f32 {
    by_label(app, "e453a45deb8c4ca4").absolute_position().y
}

/// One wheel notch down over the page.
fn w38_wheel_down(app: &AppWindow) {
    app.window().dispatch_event(WindowEvent::PointerScrolled {
        position: slint::LogicalPosition::new(800.0, 400.0),
        delta_x: 0.0,
        delta_y: -120.0,
    });
    pump_once();
    pump_once();
}

/// W-38, Brian's hypothesis 1 and 2 (refuted): on Create step 4 Minted plain
/// Tab from a fresh page walks forward through every stop to the bar, and
/// Shift+Tab (Backtab) walks the same stops in reverse.
#[test]
fn w38_minted_tab_order_forward_and_mirrors_backtab() {
    let app = minted_example();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 700.0));
    pump_once();
    let (fwd, _, _) = tab_until(&app, "Continue to Plate plan", 400).unwrap();
    eprintln!("W-38 forward walk ({} stops): {fwd:#?}", fwd.len());
    let mut back = Vec::new();
    for _ in 1..fwd.len() {
        common::press(app.window(), slint::platform::Key::Backtab);
        pump_once();
        pump_once();
        back.push(focused(&app).map(|n| n.label).unwrap_or_default());
    }
    let mut expect: Vec<String> = fwd[..fwd.len() - 1].to_vec();
    expect.reverse();
    assert_eq!(back, expect, "Backtab is not the forward walk reversed");
}

/// W-38 control: with Shift's release delivered (a keymap without
/// `shift:both_capslock_cancel`), Tab goes forward after a Shift+Tab and the
/// wheel still scrolls the page down.
#[test]
fn w38_event_stream_release_delivered_tab_forward() {
    let (app, fwd) = w38_minted_at_stop_8();
    assert_eq!(w38_shift_tab(&app, true), fwd[6], "Shift+Tab from stop 8");
    assert_eq!(
        w38_tabs(&app, 1)[0],
        fwd[7],
        "the first Tab after Shift+Tab goes forward"
    );
    let before = w38_details_y(&app);
    w38_wheel_down(&app);
    assert!(
        w38_details_y(&app) < before,
        "the wheel did not scroll the page down"
    );
}

/// W-38 (failed on 5699e02): the stream Slint receives on Omarchy's
/// default keymap, where Shift's release is dropped. After one Shift+Tab,
/// Tab must go forward, a second Shift press and release (also dropped)
/// must not matter, and the wheel must still scroll the page down.
#[test]
fn w38_event_stream_shift_release_dropped_tab_forward() {
    let (app, fwd) = w38_minted_at_stop_8();
    let back = w38_shift_tab(&app, false);
    eprintln!("W-38 after Shift+Tab (release dropped): {back}");
    assert_eq!(back, fwd[6], "Shift+Tab from stop 8 goes to stop 7");
    let after = w38_tabs(&app, 2);
    eprintln!("W-38 two Tabs after: {after:#?}");
    // Brian's check: press and release Shift alone (the release dropped too).
    w38_key(&app, true, slint::platform::Key::Shift);
    w38_mods(&app, ModifiersState::SHIFT);
    w38_mods(&app, ModifiersState::empty());
    let again = w38_tabs(&app, 1);
    eprintln!("W-38 a Tab after pressing Shift again: {again:#?}");
    let before = w38_details_y(&app);
    w38_wheel_down(&app);
    let moved = before - w38_details_y(&app);
    eprintln!("W-38 one wheel notch down moved the page by {moved} px");
    assert_eq!(
        after[0], fwd[7],
        "the first Tab after Shift+Tab goes forward"
    );
    assert!(moved > 0.0, "the wheel did not scroll the page down");
}

// ---- D24-E31 items 4 and 5: every modifier's dropped release, held keys kept ---

/// `key` pressed, a report of `held`, then a report of none (its release
/// dropped).
fn w38_dropped(app: &AppWindow, key: slint::platform::Key, held: ModifiersState) {
    w38_key(app, true, key);
    w38_mods(app, held);
    w38_mods(app, ModifiersState::empty());
}

#[test]
fn w38_event_stream_shift_r_release_dropped_tab_forward() {
    use slint::platform::Key;
    let (app, fwd) = w38_minted_at_stop_8();
    w38_key(&app, true, Key::ShiftR);
    w38_mods(&app, ModifiersState::SHIFT);
    assert_eq!(
        w38_tabs(&app, 1)[0],
        fwd[6],
        "Tab with right Shift held goes back to stop 7"
    );
    w38_mods(&app, ModifiersState::empty());
    assert_eq!(
        w38_tabs(&app, 1)[0],
        fwd[7],
        "the first Tab after right Shift's dropped release goes forward"
    );
}

#[test]
fn w38_event_stream_ctrl_release_dropped_tab_forward() {
    use slint::platform::Key;
    let (app, fwd) = w38_minted_at_stop_8();
    for (key, name) in [(Key::Control, "Ctrl"), (Key::ControlR, "right Ctrl")] {
        assert_eq!(w38_backtab(&app), fwd[6], "Backtab to stop 7 ({name})");
        w38_dropped(&app, key, ModifiersState::CONTROL);
        assert_eq!(
            w38_tabs(&app, 1)[0],
            fwd[7],
            "the first Tab after {name}'s dropped release goes forward"
        );
    }
}

#[test]
fn w38_event_stream_alt_release_dropped_tab_forward() {
    let (app, fwd) = w38_minted_at_stop_8();
    assert_eq!(w38_backtab(&app), fwd[6], "Backtab to stop 7 (Alt)");
    w38_dropped(&app, slint::platform::Key::Alt, ModifiersState::ALT);
    assert_eq!(
        w38_tabs(&app, 1)[0],
        fwd[7],
        "the first Tab after Alt's dropped release goes forward"
    );
}

#[test]
fn w38_event_stream_super_release_dropped_tab_forward() {
    use slint::platform::Key;
    let (app, fwd) = w38_minted_at_stop_8();
    for (key, name) in [(Key::Meta, "Super"), (Key::MetaR, "right Super")] {
        assert_eq!(w38_backtab(&app), fwd[6], "Backtab to stop 7 ({name})");
        w38_dropped(&app, key, ModifiersState::SUPER);
        assert_eq!(
            w38_tabs(&app, 1)[0],
            fwd[7],
            "the first Tab after {name}'s dropped release goes forward"
        );
    }
}

#[test]
fn w38_event_stream_held_modifier_kept() {
    use slint::platform::Key;
    let (s, c) = (ModifiersState::SHIFT, ModifiersState::CONTROL);
    let (app, fwd) = w38_minted_at_stop_8();
    // (a)
    assert_eq!(w38_backtab(&app), fwd[6], "(a) Backtab to stop 7");
    w38_mods(&app, s);
    assert_eq!(
        w38_tabs(&app, 1)[0],
        fwd[7],
        "(a) a report of Shift held presses nothing"
    );
    // (b)
    w38_key(&app, true, Key::Shift);
    w38_mods(&app, s);
    assert_eq!(
        w38_tabs(&app, 1)[0],
        fwd[6],
        "(b) Shift held: Tab goes backward"
    );
    // (c)
    w38_key(&app, true, Key::Control);
    w38_mods(&app, s | c);
    assert_eq!(
        w38_tabs(&app, 1)[0],
        fwd[6],
        "(c) Ctrl held: Tab moves nothing"
    );
    // (d)
    w38_key(&app, false, Key::Control);
    w38_mods(&app, s);
    assert_eq!(
        w38_tabs(&app, 1)[0],
        fwd[5],
        "(d) Shift still held after Ctrl's release"
    );
    // (e)
    w38_mods(&app, s);
    assert_eq!(
        w38_tabs(&app, 1)[0],
        fwd[4],
        "(e) a second report of Shift held releases nothing"
    );
    // (f)
    w38_mods(&app, ModifiersState::empty());
    assert_eq!(
        w38_tabs(&app, 1)[0],
        fwd[5],
        "(f) Shift's release dropped: Tab goes forward"
    );
}

// ---- D24-E31, REQUIRED (b) and (c): every screen, Brian's Tab form ------------

/// REQUIRED (b), R-3: `ViewRoute::ALL` is `ui/bridge.slint`'s `export enum
/// Route`, each value once.
#[test]
fn route_all_is_the_ui_route_enum() {
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("ui")
            .join("bridge.slint"),
    )
    .unwrap();
    let start = text.find("export enum Route {").expect("export enum Route") + 19;
    let body = &text[start..start + text[start..].find('}').unwrap()];
    let mut ui: Vec<String> = body
        .lines()
        .map(|l| l.split("//").next().unwrap_or("").trim())
        .flat_map(|l| l.split(','))
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(|v| {
            v.split('-')
                .map(|w| {
                    let mut c = w.chars();
                    c.next()
                        .map(|f| f.to_uppercase().chain(c).collect::<String>())
                        .unwrap_or_default()
                })
                .collect::<String>()
        })
        .collect();
    let mut all: Vec<String> = ViewRoute::ALL
        .iter()
        .map(|r| format!("{:?}", shell::to_ui(*r)))
        .collect();
    let n = all.len();
    all.sort();
    all.dedup();
    assert_eq!(all.len(), n, "each route once in ViewRoute::ALL");
    ui.sort();
    assert_eq!(all, ui, "ViewRoute::ALL against bridge.slint's Route");
}

/// Brian's Tab form on `r`'s screen, from a fresh window (R-1 to R-3):
/// the focused stop asserted after every key; the keys run.
fn w38_tab_form(r: ViewRoute) -> String {
    let sc = ScriptedCore::new().synced(now());
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    to_start(&app);
    if r.needs_profile() {
        app.invoke_open_profile(0);
        pump_once();
    }
    app.global::<ShellBridge>().invoke_navigate(shell::to_ui(r));
    pump_until(&app, "the screen's calls", idle);
    pump_once();
    assert_eq!(route(&app), shell::to_ui(r), "{r:?}: the route shown");
    let all = stops(&app);
    let n = all.len();
    let done = |line: String| {
        app.hide().unwrap();
        line
    };
    // OP-2 (A): a one-stop screen is reported, no key pressed.
    if n == 1 {
        assert_eq!(all[0].label, "Back to start", "{r:?}: its one stop");
        return done(format!("{r:?}: 1 stop, no Tab order to test"));
    }
    assert!(n >= 2, "{r:?}: {n} focus stops, not >= 2");
    assert!(
        focused(&app).is_err(),
        "{r:?}: a stop is focused as the screen opens"
    );
    let mut seen: Vec<String> = Vec::new();
    // One Tab; the stop reached is none of `seen`.
    let tab = |line: &str, seen: &mut Vec<String>| {
        w38_tabs(&app, 1);
        let f = w38_focus(&app);
        assert!(!f.starts_with('<'), "{r:?}: {line}: {f}");
        for (i, s) in seen.iter().enumerate() {
            assert_ne!(&f, s, "{r:?}: {line}: stop {} again", i + 1);
        }
        seen.push(f);
    };
    tab("0. Tab -> stop 1", &mut seen);
    tab("1. Tab -> stop 2", &mut seen);
    if n == 2 {
        return done(format!("{r:?}: key 1: 2 stops"));
    }
    tab("2. Tab -> stop 3", &mut seen);
    assert_eq!(
        w38_shift_tab(&app, false),
        seen[1],
        "{r:?}: 3. Shift+Tab -> stop 2"
    );
    w38_tabs(&app, 1);
    assert_eq!(w38_focus(&app), seen[2], "{r:?}: 4. Tab -> stop 3");
    if n == 3 {
        return done(format!("{r:?}: keys 1 to 4: 3 stops"));
    }
    tab("5. Tab -> stop 4", &mut seen);
    done(format!("{r:?}: keys 1 to 5"))
}

/// REQUIRED (b) and (c): on every screen of `ViewRoute::ALL`, Brian's Tab
/// form through the product's release-synthesis path (`w38_shift_tab(_,
/// false)`: Shift's release dropped, the reports resynced).
#[test]
fn w38_every_screen_shift_tab_back_one_forward_one() {
    let report: Vec<String> = ViewRoute::ALL.into_iter().map(w38_tab_form).collect();
    eprintln!("{}", report.join("\n"));
}

// ---- whole-diff r1 M-3: a report that agrees changes no text, fires no control -

/// Tab until the focused stop's label begins `label` (at most 80 Tabs).
fn w38_tab_to(app: &AppWindow, label: &str) -> common::Node {
    for _ in 0..80 {
        w38_tabs(app, 1);
        if let Ok(n) = focused(app)
            && n.label.starts_with(label)
        {
            return n;
        }
    }
    panic!("no stop {label:?} within 80 Tabs");
}

/// UI §5.5 "Modifier keys": a report that agrees with Refugium's state
/// changes nothing the holder sees: with seat 0's key field focused, the
/// redundant `KeyReleased` events `resync` delivers change no text; with
/// step 3's "Show details" focused, they fire no control; neither moves
/// focus (whole-diff r1 M-3).
#[test]
fn w38_resync_changes_no_text_and_fires_no_control() {
    let sc = ScriptedCore::new().synced(now());
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    create_step3(&app);
    let b = app.global::<CreateBridge>();
    b.invoke_edit_key(0, REC0.into());
    pump_once();
    let key0 = || {
        slint::Model::row_data(&b.get_seats(), 0)
            .map(|s| s.key.to_string())
            .unwrap_or_default()
    };
    assert_eq!(key0(), REC0, "seat 0's key field holds REC0");
    // The key field.
    let field = w38_tab_to(&app, "Key record");
    assert_eq!(field.role, AccessibleRole::TextInput, "{field:?}");
    let at = w38_focus(&app);
    for state in [
        ModifiersState::empty(),
        ModifiersState::SHIFT,
        ModifiersState::empty(),
    ] {
        w38_mods(&app, state);
    }
    assert_eq!(key0(), REC0, "a report that agrees changes no text");
    assert_eq!(
        w38_focus(&app),
        at,
        "a report moves no focus (the key field)"
    );
    // A control.
    w38_tab_to(&app, "Show details");
    let open = b.get_step3_details_open();
    let at = w38_focus(&app);
    for state in [
        ModifiersState::empty(),
        ModifiersState::SHIFT,
        ModifiersState::empty(),
    ] {
        w38_mods(&app, state);
    }
    assert_eq!(
        b.get_step3_details_open(),
        open,
        "a report that agrees fires no control (Show details)"
    );
    assert_eq!(
        route(&app),
        Route::CreateSetup,
        "a report fires no control (the route)"
    );
    assert_eq!(
        w38_focus(&app),
        at,
        "a report moves no focus (Show details)"
    );
}

// ---- W3a (walk 2026-11-17; Brian Q1 (a)): step 5's order ---------------------

/// Whether the button `label` lies wholly inside the Restore page's own
/// visible area.
fn in_view(app: &AppWindow, label: &str) -> bool {
    let p = i_slint_backend_testing::ElementQuery::from_root(app)
        .match_descendants()
        .match_type_name("RoundPage")
        .find_first()
        .expect("RoundPage");
    let (top, bottom) = (
        p.absolute_position().y,
        p.absolute_position().y + p.size().height,
    );
    by_role(app, AccessibleRole::Button, label).is_some_and(|e| {
        let y = e.absolute_position().y;
        y >= top && y + e.size().height <= bottom
    })
}

/// R10 (architect-keyboard-scroll.md, W3a I-2): after Check, "Watch this
/// Refugium" is in view at 1440x900, and mr's panels are under "Show
/// details", closed.
#[test]
fn w3a_r10_watch_above_the_fold() {
    let app = checked_restore_set();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 900.0));
    pump_once();
    assert!(
        in_view(&app, "Watch this Refugium"),
        "W3a I-2: Watch in view after Check"
    );
    let d =
        by_role(&app, AccessibleRole::Button, "Show details").expect("no button \"Show details\"");
    assert_eq!(d.accessible_expanded(), Some(false));
    assert!(!common::shows_line(&app, "What mr printed"));
    press(&app, "Show details");
    pump_until(&app, "details", |a| {
        common::shows_line(a, "What mr printed")
    });
    assert!(
        in_view(&app, "Watch this Refugium"),
        "Watch stays where it was"
    );
}

// ---- W3a: paging keys on the round's screens (UI §5.5 [W3a-E1]) ---------------

/// One key press and release, then the queued work (the testing backend
/// runs `changed` handlers only as mock time moves).
fn key_press(app: &AppWindow, k: slint::platform::Key) {
    app.window()
        .dispatch_event(WindowEvent::KeyPressed { text: k.into() });
    app.window()
        .dispatch_event(WindowEvent::KeyReleased { text: k.into() });
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(16));
    pump_once();
}

/// The Restore, Create, Node, Balance, Receive or Send page's rectangle
/// (a `RoundPage`): left, top, right, bottom.
fn page_rect(app: &AppWindow) -> (f32, f32, f32, f32) {
    // Node, Balance and Receive inherit `RoundPage`: their own name.
    let p = ["RoundPage", "NodeScreen", "BalanceScreen", "WalletScreen"]
        .into_iter()
        .find_map(|name| {
            i_slint_backend_testing::ElementQuery::from_root(app)
                .match_descendants()
                .match_type_name(name)
                .find_first()
        })
        .expect("a page");
    let (at, z) = (p.absolute_position(), p.size());
    (at.x, at.y, at.x + z.width, at.y + z.height)
}

/// The controls (and selectable blocks) whose top edge is inside the page's
/// rectangle, in tree order.
fn on_page(app: &AppWindow) -> Vec<Node> {
    let (l, t, r, b) = page_rect(app);
    stops(app)
        .into_iter()
        .filter(|n| {
            n.x >= l - 0.5 && n.x + n.w <= r + 0.5 && n.y >= t - 0.5 && n.y + n.h <= b + 0.5
        })
        .collect()
}

/// R9: on a window too short for the screen, with the keyboard focus on
/// its first control, End brings the screen's last control into the page,
/// and Home brings the first back to where it was. The first and last are
/// read on the 40000 px window (all of the page in view).
fn end_reaches_the_last_control(app: &AppWindow, what: &str, height: f32) {
    let all = on_page(app);
    let last = all
        .iter()
        .max_by(|a, b| a.y.total_cmp(&b.y))
        .unwrap()
        .clone();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, height));
    pump_once();
    pump_once();
    common::tab(app.window());
    pump_once();
    let first = on_page(app)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("{what}: nothing in view on the short window"));
    let find = |n: &Node| {
        on_page(app)
            .into_iter()
            .rfind(|s| s.label == n.label && s.role == n.role)
    };
    assert!(
        find(&last).is_none(),
        "{what}: the window is too short to scroll ({:?} already in view)",
        last.label
    );
    let y0 = find(&first).map(|n| n.y);
    assert!(
        y0.is_some(),
        "{what}: the first control {:?} in view",
        first.label
    );
    key_press(app, slint::platform::Key::End);
    assert!(
        find(&last).is_some(),
        "{what}: {:?} never scrolled into view",
        last.label
    );
    key_press(app, slint::platform::Key::Home);
    assert_eq!(
        find(&first).map(|n| n.y),
        y0,
        "{what}: Home is back at the top"
    );
}

#[test]
fn w3a_r9_end_reaches_the_last_control_node() {
    let sc = ScriptedCore::new().synced(now());
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    open_node_screen(&app);
    end_reaches_the_last_control(&app, "Node", 500.0);
}

#[test]
fn w3a_r9_end_reaches_the_last_control_create() {
    let app = minted_example();
    end_reaches_the_last_control(&app, "Create step 4, Minted", 640.0);
}

#[test]
fn w3a_r9_end_reaches_the_last_control_restore() {
    let app = checked_restore_set();
    end_reaches_the_last_control(&app, "Restore step 5", 500.0);
}

#[test]
fn w3a_r9_end_reaches_the_last_control_balance() {
    let (_sc, app) = watching_then(|sc, a| {
        add_balance_read(sc);
        balance(a);
    });
    end_reaches_the_last_control(&app, "Balance", 500.0);
}

#[test]
fn w3a_r9_end_reaches_the_last_control_receive() {
    let (_sc, app) = watching_then(|sc, a| {
        add_balance_read(sc);
        balance(a);
        add_receive_read(sc);
        press(a, "Receive");
        pump_until(a, "Receive's read", idle);
    });
    // Opening with Receive scrolls to the section (SP-9): back to the top first.
    key_press(&app, slint::platform::Key::Home);
    // The wallet's Receive here is a column beside the actions card (boards D3, D4): its panel needs
    // a taller short window than one line of text did.
    end_reaches_the_last_control(&app, "Receive", 900.0);
}

#[test]
fn w3a_r9_end_reaches_the_last_control_send() {
    let (_sc, app) = watching_then(|sc, a| {
        add_balance_read(sc);
        balance(a);
        send_filled(a);
    });
    end_reaches_the_last_control(&app, "Send", 500.0);
}

/// Q3 (Create): a step change gives the page the keys on every step: after
/// step 3 and step 4 open, End pages with no click, Home returns.
#[test]
fn w3a_q3_create_step_change_gives_the_page_the_keys() {
    let sc = ScriptedCore::new().synced(now());
    let app = app_with(&sc, &TestClock::default());
    start_up(&app);
    create_open(&app);
    // The real event loop runs `changed` handlers every turn; the testing
    // backend only as mock time moves.
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(16));
    pump_once();
    create_fill_1_and_2(&app);
    assert!(app.global::<CreateBridge>().invoke_open_step(3));
    pump_until(&app, "step 3's path call", idle);
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(16));
    pump_once();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 420.0));
    pump_once();
    let b = app.global::<CreateBridge>();
    // What the page shows: it changes when the page scrolls.
    let top = |a: &AppWindow| {
        let (l, t, r, b) = page_rect(a);
        common::dump(a)
            .into_iter()
            .filter(|n| n.x >= l - 0.5 && n.x + n.w <= r + 0.5 && n.y >= t - 0.5 && n.y < b)
            .map(|n| (n.label, n.y as i32))
            .collect::<Vec<_>>()
    };
    let y0 = top(&app);
    assert!(!y0.is_empty(), "precondition: a control in the page");
    key_press(&app, slint::platform::Key::End);
    assert_ne!(
        top(&app),
        y0,
        "W3a: End pages on Create step 3, with no click"
    );
    key_press(&app, slint::platform::Key::Home);
    assert_eq!(top(&app), y0, "Home: back at the top");
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.invoke_open_step(4));
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(16));
    pump_once();
    let y1 = top(&app);
    key_press(&app, slint::platform::Key::End);
    assert_ne!(
        top(&app),
        y1,
        "W3a: End pages on Create step 4, with no click"
    );
}
