//! Plan lane D23, D23-2, `node_screen.rs`: the Node screen (UI §4.2.1 Node
//! fields, Connect, Node states) and the start-up try, on Slint's testing
//! backend with a scripted Core (plan "Test seams"). The scripted tips are at
//! this computer's clock, which check 7 reads.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, has_label};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{AppWindow, CreateBridge, NodeBridge, RestoreBridge, Route, ShellBridge};
use refugium_node::cookie::{CookieReadError, ReadKind};
use refugium_node::core::{Failure, Method};
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_node::remembered::MemoryStore;
use refugium_view::fixtures;
use serde_json::json;
use slint::{ComponentHandle, Timer, TimerMode};

const CONNECTING: &str = "Refugium Wallet is connecting to Bitcoin Core.";
const NOT_USED: &str = "Not used until you press Connect.";

fn now() -> u64 {
    SystemClock.now()
}

/// The testing backend, once per test binary.
fn init() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
}

fn app_with(sc: &ScriptedCore) -> AppWindow {
    init();
    mr_gui::grid_round::set_settings_dir(None);
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 1400.0));
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    ));
    app.show().unwrap();
    app
}

fn route(app: &AppWindow) -> Route {
    app.global::<ShellBridge>().get_route()
}

/// Run the event loop until no Connect runs. The timer asks to quit at most
/// once: the testing backend queues each quit, and a second one left in the
/// queue would end the next `settle`'s loop at once (FOLLOWUPS
/// `gui-settle-early-quit-flake`).
fn settle(app: &AppWindow) {
    let weak = app.as_weak();
    let deadline = Instant::now() + Duration::from_secs(20);
    let t = Timer::default();
    let mut quit = false;
    t.start(TimerMode::Repeated, Duration::from_millis(5), move || {
        if quit {
            return;
        }
        let busy = weak
            .upgrade()
            .is_some_and(|a| a.global::<NodeBridge>().get_connecting());
        if !busy || Instant::now() > deadline {
            quit = true;
            slint::quit_event_loop().unwrap();
        }
    });
    slint::run_event_loop_until_quit().unwrap();
    t.stop();
    assert!(
        !app.global::<NodeBridge>().get_connecting(),
        "the Connect did not end"
    );
}

/// The element with this label and role.
fn by_role(app: &AppWindow, role: AccessibleRole, label: &str) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(app, label).find(|e| e.accessible_role() == Some(role))
}

fn open_node_screen(app: &AppWindow) {
    by_label(app, "Connect to your node").invoke_accessible_default_action();
    assert_eq!(route(app), Route::Node);
}

/// The status bar's node state (UI §4.2.1: the state's name).
fn status(app: &AppWindow) -> String {
    app.global::<NodeBridge>().get_state_name().to_string()
}

fn cookie_field(app: &AppWindow) -> String {
    by_role(app, AccessibleRole::TextInput, "Cookie file")
        .unwrap()
        .accessible_value()
        .unwrap()
        .to_string()
}

#[test]
fn node_screen_fields() {
    let app = app_with(&ScriptedCore::new());
    open_node_screen(&app);
    // Address: 127.0.0.1, shown, not editable.
    assert!(has_label(&app, "Address"));
    assert!(has_label(&app, "127.0.0.1"));
    assert!(by_role(&app, AccessibleRole::TextInput, "Address").is_none());
    assert!(by_role(&app, AccessibleRole::TextInput, "127.0.0.1").is_none());
    // Port: a field, 38332 by default.
    let port = by_role(&app, AccessibleRole::TextInput, "Port").unwrap();
    assert_eq!(port.accessible_value().unwrap(), "38332");
    // Sign in with: "Cookie file", shown, not editable.
    assert!(has_label(&app, "Sign in with"));
    assert!(by_role(&app, AccessibleRole::TextInput, "Sign in with").is_none());
    assert!(by_role(&app, AccessibleRole::Text, "Cookie file").is_some());
    // Cookie file: a path field.
    let c = cookie_field(&app);
    assert!(c.ends_with(".cookie"), "{c}");
    assert!(c.contains("signet"), "{c}");
}

#[test]
fn node_screen_cookie_signin_only() {
    let app = app_with(&ScriptedCore::new());
    open_node_screen(&app);
    let nodes = common::dump(&app);
    for gone in ["User name", "Password", "User name and password"] {
        assert!(
            !nodes.iter().any(|n| n.label.contains(gone)),
            "{gone} on the Node screen"
        );
    }
    // No other sign-in choice: nothing to pick from.
    for role in [
        AccessibleRole::Combobox,
        AccessibleRole::RadioButton,
        AccessibleRole::Checkbox,
        AccessibleRole::Switch,
        AccessibleRole::Tab,
    ] {
        assert!(
            !nodes.iter().any(|n| n.role == role),
            "a {role:?} on the Node screen: {nodes:?}"
        );
    }
    let inputs: Vec<&str> = nodes
        .iter()
        .filter(|n| n.role == AccessibleRole::TextInput)
        .map(|n| n.label.as_str())
        .collect();
    assert_eq!(inputs, ["Port", "Cookie file"]);
}

#[test]
fn node_screen_only_when_defaults_fail() {
    // shell::install alone makes no call; the status bar says Not connected.
    let silent = ScriptedCore::new();
    let app = app_with(&silent);
    assert!(silent.events().is_empty(), "shell::install made a call");
    assert!(silent.made_jobs().is_empty());
    assert_eq!(status(&app), "Not connected");
    // "Connect to your node" opens the Node screen, and opening it calls nothing.
    open_node_screen(&app);
    assert!(
        silent.events().is_empty(),
        "the screen's first draw made a call"
    );
    drop(app);

    // The start-up try passes checks 1 to 9: the start screen stays.
    let ok = ScriptedCore::new().synced(now());
    let app = app_with(&ok);
    shell::start_up_connect(&app);
    settle(&app);
    assert_eq!(route(&app), Route::Start);
    assert_eq!(status(&app), "Synced");
    assert_eq!(ok.made_jobs().len(), 1, "one Connect");
    assert_eq!(ok.made_jobs()[0].port, 38332, "with the defaults");
    drop(app);

    // It fails check 2: the Node screen opens, Node not reachable with U2.
    let fails = ScriptedCore::new();
    fails.cookie("__cookie__:aaaa");
    fails.fail(Method::GetNetworkInfo, Failure::NoReply);
    let app = app_with(&fails);
    shell::start_up_connect(&app);
    settle(&app);
    assert_eq!(route(&app), Route::Node);
    assert_eq!(status(&app), "Node not reachable");
    assert!(has_label(
        &app,
        "Refugium Wallet cannot reach Bitcoin Core: no node answers at 127.0.0.1:38332. Start Bitcoin \
         Core with -signet and -server, or correct the port. Press Retry when Bitcoin Core is running."
    ));
}

/// One case per state but Synced: (name, the status bar's name, its text, the
/// scripted Core). `cookie` is the Cookie file field's path.
fn state_cases(cookie: &str) -> Vec<(&'static str, &'static str, String, ScriptedCore)> {
    let nr = |reason: &str| {
        format!(
            "Refugium Wallet cannot reach Bitcoin Core: {reason}. Press Retry when Bitcoin Core is running."
        )
    };
    let failing = |m: Method, f: Failure| {
        let s = ScriptedCore::new();
        s.cookie("__cookie__:aaaa");
        s.fail(m, f);
        s
    };
    let bci = |fields: serde_json::Value| {
        let mut v = json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": now() - 660, "initialblockdownload": false, "pruned": false,
        });
        for (k, x) in fields.as_object().unwrap() {
            v[k] = x.clone();
        }
        v
    };
    let cookie_error = |kind: ReadKind, text: &str| {
        let s = ScriptedCore::new();
        s.cookie_error(CookieReadError {
            kind,
            text: text.to_owned(),
        });
        s
    };
    let old = ScriptedCore::new();
    old.cookie("__cookie__:aaaa");
    old.reply(Method::GetNetworkInfo, json!({"version": 250_200}));
    vec![
        (
            "U1",
            "Node not reachable",
            format!(
                "Refugium Wallet cannot reach Bitcoin Core: there is no cookie file at {cookie}. If Bitcoin \
                 Core is not running on signet, start it with -signet and -server, then press \
                 Retry. If it is running on signet but was started without -server (the Bitcoin \
                 Core app needs -server, server=1 in its bitcoin.conf, or its option \
                 \"Enable RPC server\"), restart it with that, then press Retry. If it is running \
                 on signet with -server, it keeps its files in another folder: on the Node \
                 screen, put in Cookie file the file signet/.cookie inside the folder it was \
                 started with (its -datadir), or the file its -rpccookiefile names, then press \
                 Connect. A Bitcoin Core started with -rpcpassword writes no cookie file, and \
                 Refugium Wallet signs in with the cookie file only in this version."
            ),
            ScriptedCore::new(),
        ),
        (
            "U1a folder",
            "Node not reachable",
            format!(
                "Refugium Wallet cannot reach Bitcoin Core: it cannot read the cookie file {cookie} (Is a \
                 directory (os error 21)). This is a folder: Cookie file needs the file .cookie \
                 in the signet folder inside the folder Bitcoin Core was started with (its \
                 -datadir). Put that file in Cookie file, then press Connect."
            ),
            cookie_error(ReadKind::Folder, "Is a directory (os error 21)"),
        ),
        (
            "U1a permission",
            "Node not reachable",
            format!(
                "Refugium Wallet cannot reach Bitcoin Core: it cannot read the cookie file {cookie} \
                 (Permission denied (os error 13)). Run Refugium Wallet as the user that runs Bitcoin Core, then press Retry."
            ),
            cookie_error(ReadKind::PermissionDenied, "Permission denied (os error 13)"),
        ),
        (
            "U1a other",
            "Node not reachable",
            format!(
                "Refugium Wallet cannot reach Bitcoin Core: it cannot read the cookie file {cookie} \
                 (stream did not contain valid UTF-8). Put in Cookie file the cookie file Bitcoin \
                 Core wrote, then press Connect."
            ),
            cookie_error(ReadKind::Other, "stream did not contain valid UTF-8"),
        ),
        (
            "U2",
            "Node not reachable",
            nr("no node answers at 127.0.0.1:38332. Start Bitcoin Core with -signet and -server, or correct the port"),
            failing(Method::GetNetworkInfo, Failure::NoReply),
        ),
        (
            "U3",
            "Node not reachable",
            nr("Bitcoin Core is shutting down"),
            failing(Method::GetNetworkInfo, Failure::Http { status: 503 }),
        ),
        (
            "U4",
            "Node not reachable",
            nr("Bitcoin Core is starting: Loading block index…"),
            failing(
                Method::GetNetworkInfo,
                Failure::Rpc {
                    code: -28,
                    message: "Loading block index…".into(),
                },
            ),
        ),
        (
            "U5",
            "Node not reachable",
            format!(
                "Bitcoin Core at 127.0.0.1:38332 refused the sign-in from the cookie file {cookie}: check that the port belongs to the node that wrote this cookie file, then press Connect."
            ),
            failing(Method::GetNetworkInfo, Failure::Http { status: 401 }),
        ),
        (
            "check 4",
            "Node too old",
            "Your node is Core 25.2. Refugium Wallet needs Core 26.0 or newer.".into(),
            old,
        ),
        (
            "check 5",
            "Wrong network",
            "This node is on main, not signet. Start it with -signet, then press Retry.".into(),
            ScriptedCore::new().synced_but(now(), Method::GetBlockchainInfo, bci(json!({"chain": "main"}))),
        ),
        (
            "check 6",
            "Syncing",
            "Your node is still syncing (block 10 of 20). Press Retry when it has caught up.".into(),
            ScriptedCore::new().synced_but(
                now(),
                Method::GetBlockchainInfo, bci(json!({"blocks": 10, "headers": 20}))),
        ),
        (
            "check 7",
            "Tip old",
            "Your node's newest block is more than 2 hours old. Check its connection to peers, then press Retry."
                .into(),
            ScriptedCore::new().synced_but(
                now(),
                Method::GetBlockchainInfo, bci(json!({"time": now() - 7201}))),
        ),
        (
            "check 8",
            "Wallets disabled",
            "Your node runs with wallets disabled. Restart it without -disablewallet, then press Retry."
                .into(),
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
            "check 9",
            "Pruned",
            "an unpruned node (a timestamp-0 rescan over pruned blocks fails, \"Rescan failed for \
             descriptor with timestamp 0 … could be caused by pruning\", and a pruned node cannot see \
             funds confirmed before its prune height)\nRefugium Wallet needs an unpruned node."
                .into(),
            ScriptedCore::new().synced_but(now(), Method::GetBlockchainInfo, bci(json!({"pruned": true}))),
        ),
        (
            "Node error",
            "Node error",
            String::new(),
            failing(Method::GetNetworkInfo, Failure::Http { status: 500 }),
        ),
    ]
}

#[test]
fn node_screen_state_text_and_retry() {
    let probe = app_with(&ScriptedCore::new());
    open_node_screen(&probe);
    let cookie = cookie_field(&probe);
    drop(probe);
    for (case, name, text, sc) in state_cases(&cookie) {
        let app = app_with(&sc);
        open_node_screen(&app);
        by_label(&app, "Connect").invoke_accessible_default_action();
        settle(&app);
        assert_eq!(status(&app), name, "{case}: the node state's name");
        if case == "Node error" {
            let shown = app.global::<NodeBridge>().get_state_text().to_string();
            assert!(
                shown.starts_with("The node at 127.0.0.1:38332 answered with an error: "),
                "{case}: {shown}"
            );
        } else {
            assert!(has_label(&app, &text), "{case}: {text}");
        }
        // "Retry" runs a Connect, with the Node screen's values.
        let retry = by_role(&app, AccessibleRole::Button, "Retry").expect(case);
        let jobs = sc.made_jobs().len();
        sc.clear();
        let sc2 = sc.clone().synced(now());
        retry.invoke_accessible_default_action();
        settle(&app);
        assert_eq!(
            sc2.made_jobs().len(),
            jobs + 1,
            "{case}: Retry ran one Connect"
        );
        assert_eq!(status(&app), "Synced", "{case}");
        assert!(
            by_role(&app, AccessibleRole::Button, "Retry").is_none(),
            "{case}: no Retry when Synced"
        );
    }

    // While a Connect runs: Connect, Retry and the fields disabled, with the
    // Connect's line.
    let sc = ScriptedCore::new();
    sc.cookie("__cookie__:aaaa");
    sc.fail(Method::GetNetworkInfo, Failure::NoReply);
    let app = app_with(&sc);
    open_node_screen(&app);
    by_label(&app, "Connect").invoke_accessible_default_action();
    settle(&app);
    let release = sc.hold();
    let sc = sc.synced(now());
    by_role(&app, AccessibleRole::Button, "Retry")
        .unwrap()
        .invoke_accessible_default_action();
    assert!(app.global::<NodeBridge>().get_connecting());
    assert!(has_label(&app, CONNECTING));
    for (role, label) in [
        (AccessibleRole::Button, "Connect"),
        (AccessibleRole::Button, "Retry"),
        (AccessibleRole::TextInput, "Port"),
        (AccessibleRole::TextInput, "Cookie file"),
    ] {
        let e = by_role(&app, role, label).unwrap_or_else(|| panic!("{label}"));
        assert_eq!(
            e.accessible_enabled(),
            Some(false),
            "{label} while a Connect runs"
        );
    }
    // A second press starts no second Connect.
    by_role(&app, AccessibleRole::Button, "Connect")
        .unwrap()
        .invoke_accessible_default_action();
    release.send(()).unwrap();
    settle(&app);
    assert_eq!(status(&app), "Synced");
    assert_eq!(sc.made_jobs().len(), 2, "one Connect, then one Retry");
    assert!(!has_label(&app, CONNECTING));

    // The "Not used until you press Connect." line under its field.
    let port = by_role(&app, AccessibleRole::TextInput, "Port").unwrap();
    port.set_accessible_value("38333");
    assert!(has_label(&app, NOT_USED));
    port.set_accessible_value("38332");
    assert!(!has_label(&app, NOT_USED));
    drop(app);

    // The signet challenge line under the fields (Core 29.0 and later).
    let sc = ScriptedCore::new();
    sc.cookie("__cookie__:aaaa");
    sc.reply(Method::GetNetworkInfo, json!({"version": 290_000}));
    sc.reply(
        Method::GetBlockchainInfo,
        json!({"chain": "signet", "blocks": 1, "headers": 1, "time": now(), "mediantime": now(),
               "initialblockdownload": false, "pruned": false, "signet_challenge": "512103ad"}),
    );
    sc.reply(Method::ListWallets, json!([]));
    let app = app_with(&sc);
    open_node_screen(&app);
    by_label(&app, "Connect").invoke_accessible_default_action();
    settle(&app);
    // Under "Show details" (D24-E13).
    by_role(&app, AccessibleRole::Button, "Show details")
        .expect("Show details")
        .invoke_accessible_default_action();
    assert!(has_label(&app, "Signet challenge: 512103ad"));
}

/// Added row (FOLLOWUPS gui-d23-1-whole-diff-deferred-minors M-1): the seed
/// rule on a real round field, installed by `shell::install`.
#[test]
fn node_fields_take_seed_rule() {
    let app = app_with(&ScriptedCore::new());
    open_node_screen(&app);
    let field = by_role(&app, AccessibleRole::TextInput, "Cookie file").unwrap();
    field.set_accessible_value("bacon bacon bacon bacon bacon bacon");
    assert_eq!(field.accessible_value().unwrap(), "", "refused and cleared");
    assert!(has_label(
        &app,
        "This looks like seed words. Refugium Wallet never takes cold seeds here. If these are the words of one of your cold seeds, treat that seed as exposed: before any deposit, make a new seed for its seat; if the Refugium holds coins, plan a move (Recovery manual)."
    ));
    let port = by_role(&app, AccessibleRole::TextInput, "Port").unwrap();
    port.set_accessible_value("ms10testsxxxxxxxx");
    assert_eq!(port.accessible_value().unwrap(), "", "ms1 refused");
}

/// Added row (STOP 1, `design/agent-reports/gui-d23-2-stops-decided.md`,
/// PROVISIONAL): while Port is not a whole number from 1 to 65535, "Port: from
/// 1 to 65535." shows under it and Connect and Retry are disabled; no call is
/// made and the node state does not change.
#[test]
fn stop_1_node_screen_port_refusal() {
    const PORT_TEXT: &str = "Port: from 1 to 65535.";
    let sc = ScriptedCore::new();
    sc.cookie("__cookie__:aaaa");
    sc.fail(Method::GetNetworkInfo, Failure::NoReply);
    let app = app_with(&sc);
    open_node_screen(&app);
    assert!(!has_label(&app, PORT_TEXT), "no text for the default");
    by_label(&app, "Connect").invoke_accessible_default_action();
    settle(&app);
    assert_eq!(status(&app), "Node not reachable");
    let calls = sc.events().len();
    let port = by_role(&app, AccessibleRole::TextInput, "Port").unwrap();
    for bad in ["", "abc", "0", "70000", " 38332x", "+38332"] {
        port.set_accessible_value(bad);
        assert!(has_label(&app, PORT_TEXT), "{bad:?}: the text under Port");
        for label in ["Connect", "Retry"] {
            let b = by_role(&app, AccessibleRole::Button, label).expect(label);
            assert_eq!(b.accessible_enabled(), Some(false), "{bad:?}: {label}");
            b.invoke_accessible_default_action();
        }
        assert!(!app.global::<NodeBridge>().get_connecting(), "{bad:?}");
        assert_eq!(sc.events().len(), calls, "{bad:?}: no call");
        assert_eq!(status(&app), "Node not reachable", "{bad:?}: state kept");
    }
    port.set_accessible_value(" 38332 ");
    assert!(!has_label(&app, PORT_TEXT), "accepted: the text goes");
    let connect = by_role(&app, AccessibleRole::Button, "Connect").unwrap();
    assert_eq!(connect.accessible_enabled(), Some(true));
}

/// Moved here from D23-2 (plan lane D23, D23-4): in each of states 6
/// (Syncing), 7 (Tip old) and 9 (Pruned), every screen needing no node data
/// is reachable, and Create's step 4 (Mint) and Restore's Check wait with
/// their not-Synced texts (UI §4.2.1 States 6, 7 and 9; §8.3 Gating; §12.1
/// "runs Check with the node not Synced").
#[test]
fn node_states_6_7_9_reach_other_screens() {
    let n = now();
    let base = |blocks: u64, headers: u64, time: u64, pruned: bool| {
        json!({
            "chain": "signet", "blocks": blocks, "headers": headers, "time": time,
            "mediantime": time.saturating_sub(660), "initialblockdownload": false,
            "pruned": pruned, "signet_challenge": "512103ad",
        })
    };
    for (name, reply) in [
        ("Syncing", base(10, 20, n, false)),
        ("Tip old", base(20, 20, n.saturating_sub(3 * 3600), false)),
        ("Pruned", base(20, 20, n, true)),
    ] {
        let sc = ScriptedCore::new().synced_but(n, Method::GetBlockchainInfo, reply);
        let app = app_with(&sc);
        shell::start_up_connect(&app);
        settle(&app);
        assert_eq!(status(&app), name);
        // The start-up try did not give Synced: the Node screen is open.
        assert_eq!(route(&app), Route::Node, "{name}");
        by_label(&app, "Back to start").invoke_accessible_default_action();
        assert_eq!(route(&app), Route::Start, "{name}");

        // Create: steps 1 to 4 open; Mint waits.
        by_label(&app, "Create a Refugium").invoke_accessible_default_action();
        assert_eq!(route(&app), Route::CreateSetup, "{name}");
        let c = app.global::<CreateBridge>();
        c.invoke_choose_preset("owner-heir".into());
        assert!(c.invoke_open_step(2), "{name}");
        let a = slint::Model::row_data(&c.get_rows(), 0).unwrap().id;
        c.invoke_tick_row_role(a, common::role_index("creator"), true);
        c.invoke_toggle_row_letter(a, common::role_index("creator"), "B".into());
        let h = slint::Model::row_data(&c.get_rows(), 1).unwrap().id;
        c.invoke_tick_row_role(h, common::role_index("heir"), true);
        c.invoke_toggle_row_letter(h, common::role_index("heir"), "P".into());
        c.invoke_choose_seed(0, "B".into());
        c.invoke_choose_seed(1, "P".into());
        c.invoke_set_sibling(true);
        let words: Vec<_> = slint::Model::iter(&c.get_first_words()).collect();
        for w in words {
            c.invoke_toggle_first_word(w.letter);
        }
        assert!(c.invoke_open_step(3), "{name}");
        assert!(c.invoke_open_step(4), "{name}");
        assert!(!c.get_mint_enabled(), "{name}");
        assert_eq!(
            c.get_mint_reason(),
            format!("Mint waits for a key record for every seat and a synced node (Node: {name})."),
        );
        by_label(&app, "Back to start").invoke_accessible_default_action();
        assert_eq!(route(&app), Route::Start, "{name}");

        // Restore: it opens at step 1 (the node is not Synced); steps 1 to 5
        // open; Check waits.
        by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
        // FIX file workflow D4: Create's work is held, so the New question asks first.
        by_label(&app, "Close without saving").invoke_accessible_default_action();
        assert_eq!(route(&app), Route::Restore, "{name}");
        let r = app.global::<RestoreBridge>();
        assert_eq!(r.get_step(), 1, "{name}");
        for step in 1..=5 {
            assert!(r.invoke_open_step(step), "{name}: step {step}");
            assert_eq!(r.get_step(), step, "{name}");
        }
        assert!(!r.get_check_enabled(), "{name}");
        assert_eq!(
            r.get_check_reason(),
            format!("Check waits for a synced node (Node: {name}).")
        );
        let check = by_role(&app, AccessibleRole::Button, "Check").unwrap();
        assert_eq!(check.accessible_enabled(), Some(false), "{name}");
        by_label(&app, "Back to start").invoke_accessible_default_action();

        // The Node screen.
        open_node_screen(&app);
        assert!(has_label(&app, "Retry"), "{name}");
        // Nothing above called Core after the start-up try.
        assert_eq!(sc.made_jobs().len(), 1, "{name}: one Connect only");
    }
}

// ---- Walk-2 PR 1: the Node form's layout (D24-E13) ---------------------------

/// The Node form's column (`NodeColumn`, ui/round/node.slint): exactly one.
fn column(app: &AppWindow) -> ElementHandle {
    let mut cols: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(app, "NodeColumn").collect();
    assert_eq!(cols.len(), 1, "Node columns on screen");
    cols.remove(0)
}

/// An element's (x, y, width, height).
fn rect(e: &ElementHandle) -> (f32, f32, f32, f32) {
    let (p, s) = (e.absolute_position(), e.size());
    (p.x, p.y, s.width, s.height)
}

fn set_size(app: &AppWindow, w: f32, h: f32) {
    app.window().set_size(slint::LogicalSize::new(w, h));
}

/// A field's frame (x, width): its text input sits 12 px inside it.
fn frame_of(app: &AppWindow, label: &str) -> (f32, f32) {
    let (x, _, w, _) = rect(&by_role(app, AccessibleRole::TextInput, label).unwrap());
    (x - 12.0, w + 24.0)
}

fn connect_now(app: &AppWindow) {
    by_role(app, AccessibleRole::Button, "Connect")
        .unwrap()
        .invoke_accessible_default_action();
    settle(app);
}

/// `getblockchaininfo` of a synced signet node with this challenge.
fn chain_with(fields: serde_json::Value) -> serde_json::Value {
    let mut v = json!({
        "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
        "mediantime": now() - 660, "initialblockdownload": false, "pruned": false,
        "signet_challenge": "512103ad",
    });
    for (k, x) in fields.as_object().unwrap() {
        v[k] = x.clone();
    }
    v
}

fn to_restore_step_1(app: &AppWindow) {
    if route(app) != Route::Start {
        by_label(app, "Back to start").invoke_accessible_default_action();
    }
    by_label(app, "Open a Refugium from its plates").invoke_accessible_default_action();
    assert_eq!(route(app), Route::Restore);
    let b = app.global::<RestoreBridge>();
    if b.get_step() != 1 {
        assert!(b.invoke_open_step(1));
    }
    assert_eq!(b.get_step(), 1);
}

/// The column's width is `want`; on the Node screen its margins are equal;
/// Port's and Cookie file's frames are as wide as the column.
fn column_is(app: &AppWindow, want: f32, node_screen: bool, case: &str) {
    let (x, _, w, _) = rect(&column(app));
    assert!(
        (w - want).abs() <= 0.5,
        "{case}: the column is {w} px, not {want}"
    );
    if node_screen {
        let win = app.window().size().to_logical(app.window().scale_factor());
        let right = win.width - (x + w);
        assert!((x - right).abs() <= 0.5, "{case}: margins {x} and {right}");
    }
    for label in ["Port", "Cookie file"] {
        let (fx, fw) = frame_of(app, label);
        assert!(
            (fx - x).abs() <= 0.5 && (fw - w).abs() <= 0.5,
            "{case}: {label}'s frame at {fx} {fw} px, the column at {x} {w} px"
        );
    }
}

#[test]
fn node_form_column_width_set() {
    let sc = ScriptedCore::new();
    let app = app_with(&sc);
    open_node_screen(&app);
    set_size(&app, 1890.0, 1400.0);
    column_is(&app, 720.0, true, "1890, before any Connect");
    let long = format!("/{}", "x".repeat(299));
    by_role(&app, AccessibleRole::TextInput, "Cookie file")
        .unwrap()
        .set_accessible_value(long.clone());
    connect_now(&app);
    assert_eq!(status(&app), "Node not reachable");
    assert!(
        app.global::<NodeBridge>().get_state_text().contains(&long),
        "U1 with the long path"
    );
    column_is(&app, 720.0, true, "1890, U1 with a 300-character path");
    sc.clear();
    let _ = sc.clone().synced_but(
        now(),
        Method::GetBlockchainInfo,
        chain_with(json!({ "signet_challenge": "ab".repeat(100) })),
    );
    connect_now(&app);
    assert_eq!(status(&app), "Synced");
    by_role(&app, AccessibleRole::Button, "Show details")
        .expect("Show details")
        .invoke_accessible_default_action();
    column_is(&app, 720.0, true, "1890, Synced, a 200-character challenge");
    set_size(&app, 600.0, 1400.0);
    column_is(&app, 536.0, true, "600");
    set_size(&app, 1440.0, 1400.0);
    to_restore_step_1(&app);
    column_is(&app, 720.0, false, "Restore step 1 at 1440");
    set_size(&app, 600.0, 1400.0);
    column_is(&app, 560.0, false, "Restore step 1 at 600");
}

/// Every `Text` and `TextInput` inside the column ends at or before its
/// right edge.
fn texts_inside(app: &AppWindow, case: &str) {
    let col = column(app);
    let (x, _, w, _) = rect(&col);
    let mut out = Vec::new();
    col.visit_descendants(|e| {
        let is_text = e
            .type_name()
            .is_some_and(|t| t == "Text" || t == "TextInput")
            || e.bases()
                .is_some_and(|mut b| b.any(|t| t == "Text" || t == "TextInput"));
        if is_text {
            let (ex, _, ew, _) = rect(&e);
            if ex + ew > x + w + 0.5 {
                out.push(format!(
                    "{:?} ends at {}",
                    e.accessible_label().unwrap_or_default(),
                    ex + ew
                ));
            }
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    assert!(
        out.is_empty(),
        "{case}: past the column's right edge {}: {out:?}",
        x + w
    );
    assert!((w - 720.0).abs() <= 0.5, "{case}: the column is {w} px");
}

#[test]
fn node_form_texts_wrap_inside() {
    let sc = ScriptedCore::new();
    let app = app_with(&sc);
    open_node_screen(&app);
    set_size(&app, 1890.0, 1400.0);
    let path = format!("/home/{}/.cookie", "x".repeat(300));
    by_role(&app, AccessibleRole::TextInput, "Cookie file")
        .unwrap()
        .set_accessible_value(path.clone());
    connect_now(&app);
    assert!(app.global::<NodeBridge>().get_state_text().contains(&path));
    texts_inside(&app, "U1 with the long path");
    sc.clear();
    let _ = sc.clone().synced_but(
        now(),
        Method::GetBlockchainInfo,
        chain_with(json!({ "signet_challenge": "ab".repeat(100) })),
    );
    connect_now(&app);
    by_role(&app, AccessibleRole::Button, "Show details")
        .expect("Show details")
        .invoke_accessible_default_action();
    assert!(has_label(
        &app,
        &format!("Signet challenge: {}", "ab".repeat(100))
    ));
    texts_inside(&app, "Synced, a 200-hex challenge");
}

/// The element in the column with this label (and role, when given).
fn in_column(app: &AppWindow, label: &str, role: Option<AccessibleRole>) -> Option<ElementHandle> {
    column(app)
        .query_descendants()
        .match_predicate({
            let label = label.to_owned();
            move |e| {
                e.accessible_label().as_deref() == Some(label.as_str())
                    && role.is_none_or(|r| e.accessible_role() == Some(r))
            }
        })
        .find_first()
}

/// The parts' tops, in this order, increase.
fn in_order(app: &AppWindow, parts: &[(&str, Option<AccessibleRole>)], case: &str) {
    let mut last: Option<(&str, f32)> = None;
    for (label, role) in parts {
        let e = in_column(app, label, *role).unwrap_or_else(|| panic!("{case}: no {label:?}"));
        let y = rect(&e).1;
        if let Some((prev, py)) = last {
            assert!(
                y > py,
                "{case}: {label:?} at y {y}, not below {prev:?} at {py}"
            );
        }
        last = Some((label, y));
    }
}

const FORM_TOP: [(&str, Option<AccessibleRole>); 7] = [
    ("Node", None),
    ("Network: Signet", None),
    ("Address", None),
    ("Port", Some(AccessibleRole::TextInput)),
    ("Sign in with", None),
    ("Cookie file", Some(AccessibleRole::TextInput)),
    ("Connect", Some(AccessibleRole::Button)),
];

#[test]
fn node_form_order() {
    // Not connected.
    let sc = ScriptedCore::new().synced(now());
    let app = app_with(&sc);
    open_node_screen(&app);
    in_order(&app, &FORM_TOP, "Not connected");
    assert!(in_column(&app, "Retry", Some(AccessibleRole::Button)).is_none());
    assert_eq!(app.global::<NodeBridge>().get_state_text(), "");
    // While a Connect runs: its line at Connect's height, beside it.
    let release = sc.hold();
    by_role(&app, AccessibleRole::Button, "Connect")
        .unwrap()
        .invoke_accessible_default_action();
    let (cx, cy, cw, ch) = rect(&in_column(&app, "Connect", Some(AccessibleRole::Button)).unwrap());
    let (lx, ly, _, lh) = rect(&in_column(&app, CONNECTING, None).expect("the job's line"));
    assert!(lx >= cx + cw, "the line beside Connect");
    let mid = ly + lh / 2.0;
    assert!(mid >= cy && mid <= cy + ch, "the line at Connect's height");
    release.send(()).unwrap();
    settle(&app);
    drop(app);

    // Tip old: check 5 passed, so the challenge line exists.
    let sc = ScriptedCore::new().synced_but(
        now(),
        Method::GetBlockchainInfo,
        chain_with(json!({ "time": now() - 7201 })),
    );
    let app = app_with(&sc);
    open_node_screen(&app);
    connect_now(&app);
    assert_eq!(status(&app), "Tip old");
    let text = app.global::<NodeBridge>().get_state_text().to_string();
    let mut parts = FORM_TOP.to_vec();
    parts.push((text.as_str(), None));
    parts.push(("Retry", Some(AccessibleRole::Button)));
    parts.push(("Show details", Some(AccessibleRole::Button)));
    in_order(&app, &parts, "Tip old");
    in_column(&app, "Show details", Some(AccessibleRole::Button))
        .unwrap()
        .invoke_accessible_default_action();
    parts.pop();
    parts.push(("Hide details", Some(AccessibleRole::Button)));
    parts.push(("Signet challenge: 512103ad", None));
    in_order(&app, &parts, "Tip old, Show details pressed");
    // "Network: Signet" on Restore step 1.
    to_restore_step_1(&app);
    assert!(
        in_column(&app, "Network: Signet", None).is_some(),
        "Restore step 1"
    );
    drop(app);

    // Synced: the Connected line and Continue, then Show details (S4b).
    let sc = synced_at_327410();
    let app = app_with(&sc);
    open_node_screen(&app);
    connect_now(&app);
    assert_eq!(status(&app), "Synced");
    let mut parts = FORM_TOP.to_vec();
    parts.push((CONNECTED_31_1, None));
    parts.push(("Continue to the start screen", Some(AccessibleRole::Button)));
    parts.push(("Show details", Some(AccessibleRole::Button)));
    in_order(&app, &parts, "Synced");
    assert!(
        in_column(&app, "Retry", Some(AccessibleRole::Button)).is_none(),
        "Synced: no Retry"
    );
    drop(app);

    // The first-run line above "Network: Signet" (S4c).
    let sc = ScriptedCore::new();
    let app = app_with_store(&sc, None);
    shell::start_up_connect(&app);
    settle(&app);
    let mut parts = FORM_TOP.to_vec();
    parts.insert(1, (FIRST_RUN, None));
    in_order(&app, &parts, "the first-run line");
    drop(app);

    // The list between Cookie file and Connect (S4c).
    let d = tmp_dir("form-order-list");
    let a = d.join(".cookie");
    std::fs::write(&a, "__cookie__:aaaa").unwrap();
    let b = d.join("gone").join(".cookie");
    let b_s = b.display().to_string();
    let store = MemoryStore::new(vec![a, b]);
    let app = app_with_store(&ScriptedCore::new(), Some(&store));
    open_node_screen(&app);
    let mut parts = FORM_TOP.to_vec();
    parts.insert(6, (HEADING, None));
    parts.insert(7, (b_s.as_str(), Some(AccessibleRole::Text)));
    in_order(&app, &parts, "the list");
}

#[test]
fn node_form_show_details() {
    let sc = ScriptedCore::new().synced_but(
        now(),
        Method::GetNetworkInfo,
        json!({ "version": 290_000 }),
    );
    let app = app_with(&sc);
    open_node_screen(&app);
    connect_now(&app);
    assert_eq!(status(&app), "Synced");
    let calls = sc.events().len();
    let line = "Signet challenge: 512103ad";
    let button = |label: &str| by_role(&app, AccessibleRole::Button, label);
    let show = button("Show details").expect("Show details");
    assert_eq!(show.accessible_expandable(), Some(true));
    assert_eq!(show.accessible_expanded(), Some(false));
    assert!(!has_label(&app, line), "closed at start");
    show.invoke_accessible_default_action();
    let hide = button("Hide details").expect("Hide details");
    assert_eq!(hide.accessible_expandable(), Some(true));
    assert_eq!(hide.accessible_expanded(), Some(true));
    let l = by_label(&app, line);
    assert!(rect(&l).1 > rect(&hide).1, "the line under the button");
    hide.invoke_accessible_default_action();
    assert!(!has_label(&app, line), "hidden again");
    assert!(button("Show details").is_some());
    // Kept for the session: open, then out and back.
    button("Show details")
        .unwrap()
        .invoke_accessible_default_action();
    by_label(&app, "Back to start").invoke_accessible_default_action();
    by_label(&app, "Connect to your node").invoke_accessible_default_action();
    assert!(button("Hide details").is_some(), "still open");
    assert!(has_label(&app, line));
    // Open on the Node screen: open on Restore step 1.
    to_restore_step_1(&app);
    assert!(button("Hide details").is_some(), "open on Restore step 1");
    assert!(has_label(&app, line));
    assert_eq!(sc.events().len(), calls, "no Core call on any press");
    drop(app);

    // No challenge (U2): no button.
    let sc = ScriptedCore::new();
    sc.cookie("__cookie__:aaaa");
    sc.fail(Method::GetNetworkInfo, Failure::NoReply);
    let app = app_with(&sc);
    open_node_screen(&app);
    connect_now(&app);
    assert!(by_role(&app, AccessibleRole::Button, "Show details").is_none());
    assert!(by_role(&app, AccessibleRole::Button, "Hide details").is_none());
    drop(app);

    // Core 26.0.
    let sc = ScriptedCore::new().synced_but(
        now(),
        Method::GetNetworkInfo,
        json!({ "version": 260_000 }),
    );
    let app = app_with(&sc);
    open_node_screen(&app);
    connect_now(&app);
    let show = by_role(&app, AccessibleRole::Button, "Show details").expect("Show details");
    show.invoke_accessible_default_action();
    let hide = by_role(&app, AccessibleRole::Button, "Hide details").unwrap();
    let l = by_label(&app, "Signet challenge: not shown for Core before 29.0");
    assert!(rect(&l).1 > rect(&hide).1, "under the button");
}

// ---- Walk-2 PR 1: Connected, and Continue to <place> (D24-E16) -------------

/// A button whose label starts "Continue to ", if one shows.
fn continue_button(app: &AppWindow) -> Option<ElementHandle> {
    common::dump(app)
        .iter()
        .find(|n| n.role == AccessibleRole::Button && n.label.starts_with("Continue to "))
        .map(|n| by_role(app, AccessibleRole::Button, &n.label).unwrap())
}

const CONNECTED_31_1: &str = "Connected to Bitcoin Core 31.1 on signet, synced to block 327,410.";

fn synced_at_327410() -> ScriptedCore {
    ScriptedCore::new().synced_but(
        now(),
        Method::GetBlockchainInfo,
        chain_with(json!({ "blocks": 327_410, "headers": 327_410 })),
    )
}

#[test]
fn node_screen_connected_line() {
    let sc = synced_at_327410();
    let app = app_with(&sc);
    open_node_screen(&app);
    connect_now(&app);
    assert_eq!(status(&app), "Synced");
    let connect = in_column(&app, "Connect", Some(AccessibleRole::Button)).unwrap();
    let line = in_column(&app, CONNECTED_31_1, None).expect("the Connected line");
    let (_, cy, _, _) = rect(&connect);
    let (lx, ly, _, _) = rect(&line);
    assert!(ly > cy, "the line under Connect");
    // After its icon: the check mark at the line's left, 2 px down.
    let icon = column(&app)
        .query_descendants()
        .match_type_name("Icon")
        .find_all()
        .into_iter()
        .find(|i| {
            let (ix, iy, iw, _) = rect(i);
            ix + iw <= lx && (iy - (ly + 2.0)).abs() <= 0.5
        });
    assert!(icon.is_some(), "an icon before the line");
    let cont = continue_button(&app).expect("Continue on the Node screen");
    assert_eq!(
        cont.accessible_label().unwrap(),
        "Continue to the start screen",
        "opened from the start screen"
    );
    assert!(rect(&cont).1 > ly, "Continue after the line");
    // Restore step 1: the line, no Continue.
    to_restore_step_1(&app);
    assert!(
        in_column(&app, CONNECTED_31_1, None).is_some(),
        "Restore step 1: the line"
    );
    assert!(
        continue_button(&app).is_none(),
        "Restore step 1: no Continue"
    );
    drop(app);
    // Node not reachable: no line.
    let sc = ScriptedCore::new();
    sc.cookie("__cookie__:aaaa");
    sc.fail(Method::GetNetworkInfo, Failure::NoReply);
    let app = app_with(&sc);
    open_node_screen(&app);
    connect_now(&app);
    assert_eq!(status(&app), "Node not reachable");
    assert!(
        !common::dump(&app)
            .iter()
            .any(|n| n.label.starts_with("Connected to ")),
        "Node not reachable: no Connected line"
    );
    assert!(continue_button(&app).is_none());
}

/// The focused button's focus ring, if it is `label`'s: whether it has the
/// inner `ground` ring (a primary button's).
fn ring_inner_ground(app: &AppWindow, label: &str) -> Option<bool> {
    let b = by_role(app, AccessibleRole::Button, label)?;
    let ring = b
        .query_descendants()
        .match_type_name("FocusRing")
        .find_first()?;
    Some(
        ring.query_descendants()
            .match_type_name("Rectangle")
            .find_first()
            .is_some(),
    )
}

fn tab_to(app: &AppWindow, label: &str) -> bool {
    for _ in 0..40 {
        common::tab(app.window());
        if ring_inner_ground(app, label).is_some() {
            return true;
        }
    }
    false
}

#[test]
fn connect_secondary_while_synced() {
    let sc = ScriptedCore::new().synced(now());
    let app = app_with(&sc);
    open_node_screen(&app);
    assert!(tab_to(&app, "Connect"), "Tab reaches Connect");
    assert_eq!(
        ring_inner_ground(&app, "Connect"),
        Some(true),
        "Not connected: a primary button's ring"
    );
    connect_now(&app);
    assert_eq!(status(&app), "Synced");
    assert!(tab_to(&app, "Connect"), "Tab reaches Connect while Synced");
    assert_eq!(
        ring_inner_ground(&app, "Connect"),
        Some(false),
        "Synced: a secondary button's ring"
    );
}

// ---- Walk-2 PR 1: remembered cookie files on screen (D24-E17) --------------

const FIRST_RUN: &str = "Refugium Wallet needs your Bitcoin Core node, running on signet on this computer. It did not find the node's cookie file where Bitcoin Core keeps it by default.";
const HEADING: &str = "Cookie files that worked before:";

/// A window over `sc` whose node has `store` (when given) set before any
/// start-up try, as `child.rs` sets it.
fn app_with_store(sc: &ScriptedCore, store: Option<&MemoryStore>) -> AppWindow {
    init();
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 1400.0));
    let installed = shell::install_round(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    );
    if let Some(s) = store {
        installed.node.set_cookie_paths(Box::new(s.clone()));
    }
    std::mem::forget(installed);
    app.show().unwrap();
    app
}

/// A fresh folder under the target's temporary directory.
fn tmp_dir(name: &str) -> std::path::PathBuf {
    let d = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("mr-gui-node-screen")
        .join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn node_screen_remembered_list() {
    let d = tmp_dir("remembered-list");
    let a = d.join("a").join(".cookie");
    let b = d.join("b").join(".cookie");
    std::fs::create_dir_all(a.parent().unwrap()).unwrap();
    std::fs::write(&a, "__cookie__:aaaa").unwrap();
    let (a_s, b_s) = (a.display().to_string(), b.display().to_string());
    let store = MemoryStore::new(vec![a.clone(), b.clone()]);
    let sc = ScriptedCore::new().synced(now());
    let app = app_with_store(&sc, Some(&store));
    shell::start_up_connect(&app);
    settle(&app);
    assert_eq!(status(&app), "Synced");
    open_node_screen(&app);
    assert_eq!(cookie_field(&app), a_s, "the most recent that exists");
    // The heading, then one row: B.
    let heading = in_column(&app, HEADING, None).expect("the heading");
    let path_b = in_column(&app, &b_s, Some(AccessibleRole::Text)).expect("B's row");
    assert!(rect(&path_b).1 > rect(&heading).1);
    assert!(
        in_column(&app, &a_s, Some(AccessibleRole::Text)).is_none(),
        "no row for the field's path"
    );
    let use_b = by_role(&app, AccessibleRole::Button, &format!("Use {b_s}")).expect("Use B");
    let forget_b =
        by_role(&app, AccessibleRole::Button, &format!("Forget {b_s}")).expect("Forget B");
    // The row's layout (D24-E32 (20)).
    let (cx, _, cw, _) = rect(&column(&app));
    let (px, py, pw, ph) = rect(&path_b);
    assert!(
        (pw - cw).abs() <= 0.5 && (px - cx).abs() <= 0.5,
        "the path as wide as the column"
    );
    let (ux, uy, uw, _) = rect(&use_b);
    let (fx, fy, _, _) = rect(&forget_b);
    assert!(
        uy >= py + ph && fy >= py + ph,
        "both buttons under the path"
    );
    assert!(
        (ux - cx).abs() <= 0.5,
        "Use this file at the column's left edge"
    );
    assert!(ux + uw <= fx, "Use this file left of Forget");
    // "Use this file": an edit, no call.
    let events = sc.events().len();
    use_b.invoke_accessible_default_action();
    assert_eq!(cookie_field(&app), b_s);
    assert_eq!(sc.events().len(), events, "Use this file: no call");
    assert!(
        in_column(&app, &a_s, Some(AccessibleRole::Text)).is_some(),
        "the row now A"
    );
    assert!(in_column(&app, &b_s, Some(AccessibleRole::Text)).is_none());
    assert!(
        has_label(&app, NOT_USED),
        "Synced at A: the note under Cookie file"
    );
    // While a Connect runs: both buttons disabled.
    let release = sc.hold();
    let sc = sc.synced(now());
    by_role(&app, AccessibleRole::Button, "Connect")
        .unwrap()
        .invoke_accessible_default_action();
    for label in [format!("Use {a_s}"), format!("Forget {a_s}")] {
        let e = by_role(&app, AccessibleRole::Button, &label).expect(&label);
        assert_eq!(
            e.accessible_enabled(),
            Some(false),
            "{label} while a Connect runs"
        );
    }
    release.send(()).unwrap();
    settle(&app);
    assert_eq!(status(&app), "Synced");
    // "Forget" on A: no row, no heading, the store's last save [B].
    let events = sc.events().len();
    by_role(&app, AccessibleRole::Button, &format!("Forget {a_s}"))
        .expect("Forget A")
        .invoke_accessible_default_action();
    assert!(in_column(&app, &a_s, Some(AccessibleRole::Text)).is_none());
    assert!(in_column(&app, HEADING, None).is_none(), "no heading");
    assert_eq!(store.saved().last().cloned(), Some(vec![b.clone()]));
    assert_eq!(sc.events().len(), events, "Forget: no call");
}

#[test]
fn node_screen_first_run_line() {
    let sc = ScriptedCore::new();
    let app = app_with_store(&sc, None);
    shell::start_up_connect(&app);
    settle(&app);
    assert_eq!(route(&app), Route::Node);
    let line = in_column(&app, FIRST_RUN, None).expect("the first-run line");
    let net = in_column(&app, "Network: Signet", None).unwrap();
    assert!(rect(&line).1 < rect(&net).1, "above Network: Signet");
    to_restore_step_1(&app);
    assert!(in_column(&app, FIRST_RUN, None).is_some(), "Restore step 1");
    by_label(&app, "Back to start").invoke_accessible_default_action();
    open_node_screen(&app);
    // Retry: gone as soon as the Connect starts, and after it gives U1 again.
    let release = sc.hold();
    by_role(&app, AccessibleRole::Button, "Retry")
        .unwrap()
        .invoke_accessible_default_action();
    assert!(app.global::<NodeBridge>().get_connecting());
    assert!(!has_label(&app, FIRST_RUN), "gone while the Connect runs");
    release.send(()).unwrap();
    settle(&app);
    assert_eq!(status(&app), "Node not reachable");
    assert!(!has_label(&app, FIRST_RUN), "still gone after U1 again");
}

/// Every accessible label on screen, in order.
fn labels(app: &AppWindow) -> Vec<String> {
    common::dump(app).into_iter().map(|n| n.label).collect()
}

#[test]
fn node_screen_reads_store_once() {
    let d = tmp_dir("reads-store-once");
    let p = d.join(".cookie");
    std::fs::write(&p, "__cookie__:aaaa").unwrap();
    let q = d.join("q.cookie");
    // The start-up try and two Connects, all Synced at `p`; then a Synced
    // Connect at `q` and the field edited away, so both paths are rows.
    let run = |fail: bool| {
        let store = MemoryStore::new(vec![p.clone()]);
        store.fail_saves(fail);
        let sc = ScriptedCore::new().synced(now());
        let app = app_with_store(&sc, Some(&store));
        assert_eq!(store.loads(), 1, "read at install");
        shell::start_up_connect(&app);
        settle(&app);
        open_node_screen(&app);
        assert_eq!(cookie_field(&app), p.display().to_string());
        for _ in 0..2 {
            let _ = sc.clone().synced(now());
            connect_now(&app);
            assert_eq!(status(&app), "Synced");
        }
        assert_eq!(store.loads(), 1, "read once");
        assert_eq!(store.saved().len(), 3, "each Synced Connect saves");
        (store, sc, app)
    };
    let (store, sc, app) = run(false);
    sc.clear();
    sc.cookie("__cookie__:aaaa");
    sc.fail(Method::GetNetworkInfo, Failure::NoReply);
    connect_now(&app);
    assert_eq!(status(&app), "Node not reachable");
    assert_eq!(store.saved().len(), 3, "no save after Node not reachable");
    assert_eq!(store.loads(), 1);
    drop(app);
    // A store that cannot be written: nothing is said, and the list in
    // memory still has the new path on top.
    let then = |sc: &ScriptedCore, app: &AppWindow| {
        let field = by_role(app, AccessibleRole::TextInput, "Cookie file").unwrap();
        field.set_accessible_value(q.display().to_string());
        let _ = sc.clone().synced(now());
        connect_now(app);
        assert_eq!(status(app), "Synced");
        by_role(app, AccessibleRole::TextInput, "Cookie file")
            .unwrap()
            .set_accessible_value("/other");
    };
    let (_, ok_sc, ok_app) = run(false);
    then(&ok_sc, &ok_app);
    let (failing, fail_sc, fail_app) = run(true);
    then(&fail_sc, &fail_app);
    assert_eq!(labels(&fail_app), labels(&ok_app), "no new text");
    assert_eq!(failing.saved().len(), 4, "the saves were tried");
    let (qs, ps) = (q.display().to_string(), p.display().to_string());
    let yq = rect(&in_column(&fail_app, &qs, Some(AccessibleRole::Text)).expect("q's row")).1;
    let yp = rect(&in_column(&fail_app, &ps, Some(AccessibleRole::Text)).expect("p's row")).1;
    assert!(yq < yp, "the new path on top");
}

// ---- Walk-2 PR 1: selectable blocks on the Node form (D24-E30) -------------

/// The texts of the read-only text inputs inside the column, sorted.
fn column_blocks(app: &AppWindow) -> Vec<String> {
    let mut out: Vec<String> = column(app)
        .query_descendants()
        .match_predicate(|e| {
            e.type_name().as_deref() == Some("TextInput") && e.accessible_read_only() == Some(true)
        })
        .find_all()
        .iter()
        .map(|e| e.accessible_value().unwrap_or_default().to_string())
        .collect();
    out.sort();
    out
}

fn sorted(v: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = v.iter().map(|s| (*s).to_owned()).collect();
    out.sort();
    out
}

#[test]
fn node_form_selectable_blocks() {
    // Not connected, A remembered and existing (the field), B remembered.
    let d = tmp_dir("selectable-blocks");
    let a = d.join(".cookie");
    std::fs::write(&a, "__cookie__:aaaa").unwrap();
    let b = d.join("gone").join(".cookie");
    let b_s = b.display().to_string();
    let store = MemoryStore::new(vec![a, b]);
    let app = app_with_store(&ScriptedCore::new(), Some(&store));
    open_node_screen(&app);
    assert_eq!(
        column_blocks(&app),
        sorted(&["127.0.0.1", "Cookie file", "Network: Signet", &b_s]),
        "Not connected"
    );
    drop(app);

    // U1 at the start-up try, no store, Port emptied.
    let app = app_with_store(&ScriptedCore::new(), None);
    shell::start_up_connect(&app);
    settle(&app);
    by_role(&app, AccessibleRole::TextInput, "Port")
        .unwrap()
        .set_accessible_value("");
    let state = app.global::<NodeBridge>().get_state_text().to_string();
    assert!(has_label(&app, "Port: from 1 to 65535."));
    assert_eq!(
        column_blocks(&app),
        sorted(&[
            "127.0.0.1",
            "Cookie file",
            "Network: Signet",
            FIRST_RUN,
            "Port: from 1 to 65535.",
            &state,
        ]),
        "U1, Port empty"
    );
    drop(app);

    // Synced, Show details open, Cookie file edited, then a Connect held.
    let sc = synced_at_327410();
    let app = app_with_store(&sc, None);
    open_node_screen(&app);
    let used = cookie_field(&app);
    connect_now(&app);
    by_role(&app, AccessibleRole::Button, "Show details")
        .unwrap()
        .invoke_accessible_default_action();
    by_role(&app, AccessibleRole::TextInput, "Cookie file")
        .unwrap()
        .set_accessible_value("/other");
    assert!(has_label(&app, NOT_USED), "the note shows");
    let release = sc.hold();
    let sc = sc.synced(now());
    by_role(&app, AccessibleRole::Button, "Connect")
        .unwrap()
        .invoke_accessible_default_action();
    assert!(app.global::<NodeBridge>().get_connecting());
    assert!(has_label(&app, CONNECTING), "the running job's line shows");
    assert_eq!(status(&app), "Synced");
    assert_eq!(
        column_blocks(&app),
        sorted(&[
            "127.0.0.1",
            "Cookie file",
            "Network: Signet",
            &used,
            CONNECTED_31_1,
            "Signet challenge: 512103ad",
        ]),
        "Synced, a Connect held"
    );
    release.send(()).unwrap();
    settle(&app);
    drop((app, sc));

    // Tip old, Show details open.
    let sc = ScriptedCore::new().synced_but(
        now(),
        Method::GetBlockchainInfo,
        chain_with(json!({ "time": now() - 7201 })),
    );
    let app = app_with_store(&sc, None);
    open_node_screen(&app);
    connect_now(&app);
    by_role(&app, AccessibleRole::Button, "Show details")
        .unwrap()
        .invoke_accessible_default_action();
    let state = app.global::<NodeBridge>().get_state_text().to_string();
    assert_eq!(
        column_blocks(&app),
        sorted(&[
            "127.0.0.1",
            "Cookie file",
            "Network: Signet",
            &state,
            "Signet challenge: 512103ad",
        ]),
        "Tip old"
    );
}

#[test]
fn node_screen_keeps_focused_block_in_view() {
    let sc = synced_at_327410();
    let app = app_with(&sc);
    open_node_screen(&app);
    connect_now(&app);
    by_role(&app, AccessibleRole::Button, "Show details")
        .unwrap()
        .invoke_accessible_default_action();
    // Every block, found while the whole form is in view (the tree search
    // skips what the page clips).
    let blocks = column_blocks(&app);
    set_size(&app, 1440.0, 560.0);
    let header = ElementHandle::find_by_element_type_name(&app, "StartFlowHeader")
        .next()
        .unwrap();
    // No status bar (SPEC_screens_plan E21): the view ends at the window's bottom.
    let (_, hy, _, hh) = rect(&header);
    let fy = app
        .window()
        .size()
        .to_logical(app.window().scale_factor())
        .height;
    let (_, _, _, ch) = rect(&column(&app));
    assert!(
        ch + 80.0 > fy - (hy + hh),
        "the page's content ({} px with its padding) is not taller than its view ({} px)",
        ch + 80.0,
        fy - (hy + hh)
    );
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..60 {
        common::tab(app.window());
        let rings = common::focus_rings(&app);
        let Some(focused) = column(&app)
            .query_descendants()
            .match_predicate(|e| {
                e.type_name().as_deref() == Some("TextInput")
                    && e.accessible_read_only() == Some(true)
            })
            .find_all()
            .into_iter()
            .find(|e| {
                let (x, y, w, h) = rect(e);
                rings.iter().any(|(rx, ry, rw, rh)| {
                    *rx <= x + 0.5
                        && *ry <= y + 0.5
                        && rx + rw >= x + w - 0.5
                        && ry + rh >= y + h - 0.5
                })
            })
        else {
            continue;
        };
        let text = focused.accessible_value().unwrap_or_default().to_string();
        let ring = rings[0];
        assert!(
            ring.1 >= hy + hh - 0.5 && ring.1 + ring.3 <= fy + 0.5,
            "{text:?}: its ring at y {}..{} outside {}..{}",
            ring.1,
            ring.1 + ring.3,
            hy + hh,
            fy
        );
        seen.insert(text);
    }
    let want: std::collections::BTreeSet<String> = blocks.into_iter().collect();
    assert!(!want.is_empty(), "no block on the Node form");
    assert_eq!(seen, want, "Tab reaches every block");
}
