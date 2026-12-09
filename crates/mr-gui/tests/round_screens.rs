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

use crate::common;

use std::cell::Cell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use common::{INTERACTIVE, Node, by_label, has_label};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_codec::api::{ExportRequest, KeyRequest, Network, ScriptedIo, SeatCheckRequest};
use mr_gui::shell;
use mr_gui::ui::{
    AppWindow, BalanceBridge, CreateBridge, NodeBridge, RestoreBridge, RoundBridge, Route,
    SendBridge, ShellBridge, Theme,
};
use refugium_node::core::{Failure, Method};
use refugium_node::fake::ScriptedCore;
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
const TIP_TIME: u64 = 1_790_985_704;
const N: &str = "watch-2137a84b";
/// The restore set's export at the scripted tip: mr 922027fe gives 34.
const DESCRIPTORS: usize = 34;
/// BIP 173's testnet example (a signet address).
const PAY: &str = "tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx";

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
#[allow(dead_code)]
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
         \"scriptPubKey\": \"00200707070707070707070707070707070707070707070707070707070707070707\", \"parent_descs\": [{}], \"safe\": true}}",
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

// ---- The window --------------------------------------------------------------

/// A monotonic clock the test moves by hand ("Test seams", *Clocks*).
#[derive(Clone, Default)]
struct TestClock(Rc<Cell<Duration>>);

impl TestClock {}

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

fn open_node_screen(app: &AppWindow) {
    to_start(app);
    by_label(app, "Connect to your node").invoke_accessible_default_action();
    assert_eq!(route(app), Route::Node);
}

/// FIX file workflow D4: when the window holds work, the start screen's "Create a Refugium" and
/// "Open a Refugium from its plates" ask the New question first; these rows start fresh work,
/// so they answer "Close without saving".
fn answer_new(app: &AppWindow) {
    if let Some(b) = by_role(app, AccessibleRole::Button, "Close without saving") {
        b.invoke_accessible_default_action();
    }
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

// ---- The tour: every screen this round adds ---------------------------------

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
    // tab (`ice-deep`, as the grid's) is one too, and so is the wait ring's crown (`control-edge`, the stopwatch's
    // stem, board SynthConfirm): no text is drawn on it.
    let decorations = ["heir", "ice-deep", "control-edge"];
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
        grounds.extend(tokens_of(&text, "background"));
        grounds.extend(tokens_of(&text, "surface-color"));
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

// ---- The round's entry points ------------------------------------------------

// ---- STOP 1 (the D23-8 STOPs decision) ----------------

/// The Node screen's opener on the screens that need the node (STOP 1 (a),
/// PROVISIONAL): the start screen's label.
const OPENER: &str = "Connect to your node";
const CHECK_AGAIN_TEXT: &str =
    "Press Check and open wallet to check this wallet again and read its balance.";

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
        assert!(
            !node_data_text(&app)
                .iter()
                .any(|t| t.contains("Connect to a synced node")),
            "{case}: a Synced node is not told to connect to a synced node"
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

// ---- Walk-2 PR 1: Continue to <place> (D24-E16, D24-E32 (1), (2)) -----------

/// The one focus ring is on the button `label`.
#[allow(dead_code)]
fn focus_on(app: &AppWindow, label: &str, case: &str) {
    let f = focused(app).unwrap_or_else(|e| panic!("{case}: {e}"));
    assert_eq!(
        (f.role, f.label.as_str()),
        (AccessibleRole::Button, label),
        "{case}: the focus"
    );
}

// ---- Walk-2 PR 1: selectable blocks (D24-E30) -------------------------------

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

/// The ScriptedCore with a Connect that gives Synced, a Check and a run to
/// Watching scripted, then `more`.
fn to_watching_script(more: impl FnOnce(&ScriptedCore)) -> ScriptedCore {
    let sc = ScriptedCore::new().synced(now());
    add_check(&sc);
    add_run_import(&sc);
    more(&sc);
    sc
}

// ---- Rows added by the implementer ---------------------------------------------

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

/// The scrolled content's area: below the flow's header, above the window's bottom.
fn content_area(app: &AppWindow) -> Result<(f32, f32), String> {
    let edge = |name: &str| {
        ElementHandle::find_by_element_type_name(app, name)
            .next()
            .ok_or_else(|| format!("no {name} on {:?}", route(app)))
    };
    let h = edge("StartFlowHeader")?;
    let top = h.absolute_position().y + h.size().height;
    // No status bar (SPEC_screens_plan E21): the area ends at the window's bottom.
    let win = app.window().size().to_logical(app.window().scale_factor());
    Ok((top, win.height))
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

/// Fold rw181 I-1 (review-walk-create-1122): a run that waits from Restore's item 3, seen at Create's
/// step 4 (no buttons below there), keeps Restore's own line: "open Restore, step 6".
#[test]
fn fold_rw181_i1_mint_gate_names_restore_step6() {
    let sc = ScriptedCore::new().synced(now());
    let app = at_wallet_file(&sc);
    app.global::<ShellBridge>()
        .invoke_navigate(Route::CreateSetup);
    for _ in 0..5 {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
    }
    let reason = app.global::<CreateBridge>().get_mint_reason().to_string();
    assert_eq!(
        reason, RUN_WAITS_LINE,
        "Create step 4 has no wallet-file buttons"
    );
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

// ---- walk1 N-1 to N-8: the signet walk's Nits ----------------------------------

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
fn canvas_q26_state_text_and_retry_once_in_the_panel() {
    // Q20 and Q26 (architect-canvas-q12-27.md): the status bar is gone, so the dashboard shows Node
    // not reachable's text and "Retry" once, in its panel; Retry runs a Connect and the screen stays.
    let (sc, app) = watching_then(lost_on_balance);
    assert_eq!(route(&app), Route::Dashboard);
    assert_eq!(state_name(&app), "Node not reachable");
    assert_eq!(
        ElementHandle::find_by_element_type_name(&app, "Footer").count(),
        0,
        "no status bar"
    );
    assert_eq!(
        node_data_text(&app),
        [NOT_REACHABLE_U2],
        "the text in the panel"
    );
    let texts = common::text_items(app.window());
    assert_eq!(
        texts.iter().filter(|t| t.text == NOT_REACHABLE_U2).count(),
        1,
        "the text once"
    );
    let retries: Vec<_> = ElementHandle::find_by_accessible_label(&app, "Retry")
        .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .collect();
    assert_eq!(retries.len(), 1, "one Retry");
    let _ = sc.clone().synced(now());
    let before = sc.calls().len();
    retries[0].invoke_accessible_default_action();
    pump_until(&app, "the Connect", idle);
    assert_eq!(
        sc.calls()[before..],
        [
            Method::GetNetworkInfo,
            Method::GetBlockchainInfo,
            Method::ListWallets
        ],
        "Retry runs a Connect"
    );
    assert_eq!(route(&app), Route::Dashboard, "the screen stays");
    assert_eq!(node_data_text(&app), [CHECK_AGAIN_TEXT], "after Retry");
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
        // C3b item 5a (D2 board, frame 3 serves Node not reachable): with the node not synced and nothing
        // shown, the dashboard has no Recheck balance at all; Retry is the button.
        if let Some(n) = page
            .iter()
            .find(|n| n.role == AccessibleRole::Button && n.label == "Recheck balance")
        {
            failures.push(format!("{case}: a Recheck balance button stands: {n:?}"));
        }
        let retries = page
            .iter()
            .filter(|n| n.role == AccessibleRole::Button && n.label == "Retry")
            .count();
        if retries != 1 {
            failures.push(format!("{case}: {retries} Retry on the page"));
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

// ---- Walk-2 PR 2, S4: numerals, kickers, heads, type roles (D24-E18, D24-E19) ---

// ---- Walk-2 PR 2, S5: the action bar and the rail (D24-E21) ------------------

// ---- Walk-2 PR 3, S8: the Minted section and "This Mint was refused" -------
// (D24-E26, D24-E27, D24-E29)

// ---- Walk-2 PR 3, S9: step 5's screen and the bar's Save (D24-E28) ---------

// ---- D24-E35: warning lines above the fold, the note under a tip warning ------

// ---- D24-E35 items 5 and 6: a scripted result on screen (places 2 and 4) -------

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

// ---- D24-E31 items 4 and 5: every modifier's dropped release, held keys kept ---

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
