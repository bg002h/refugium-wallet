//! Plan lane D23, D23-2, `node_screen.rs`: the Node screen (UI §4.2.1 Node
//! fields, Connect, Node states) and the start-up try, on Slint's testing
//! backend with a scripted Core (plan "Test seams"). The scripted tips are at
//! this computer's clock, which check 7 reads.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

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
use refugium_view::fixtures;
use serde_json::json;
use slint::{ComponentHandle, Timer, TimerMode};

const CONNECTING: &str = "Refugium is connecting to Bitcoin Core.";
const NOT_USED: &str = "Not used until you press Connect.";

fn now() -> u64 {
    SystemClock.now()
}

fn app_with(sc: &ScriptedCore) -> AppWindow {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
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
    assert!(has_label(&app, "Not connected"));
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
        "Refugium cannot reach Bitcoin Core: no node answers at 127.0.0.1:38332. Start Bitcoin \
         Core with `-signet` and `-server`, or correct the port. Press Retry when Bitcoin Core is running."
    ));
}

/// One case per state but Synced: (name, the status bar's name, its text, the
/// scripted Core). `cookie` is the Cookie file field's path.
fn state_cases(cookie: &str) -> Vec<(&'static str, &'static str, String, ScriptedCore)> {
    let nr = |reason: &str| {
        format!(
            "Refugium cannot reach Bitcoin Core: {reason}. Press Retry when Bitcoin Core is running."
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
                "Refugium cannot reach Bitcoin Core: there is no cookie file at {cookie}. If Bitcoin \
                 Core is not running on signet, start it with `-signet` and `-server`, then press \
                 Retry. If it is running on signet but was started without `-server` (the Bitcoin \
                 Core app needs `-server`, `server=1` in its `bitcoin.conf`, or its option \
                 \"Enable RPC server\"), restart it with that, then press Retry. If it is running \
                 on signet with `-server`, it keeps its files in another folder: on the Node \
                 screen, put in Cookie file the file `signet/.cookie` inside the folder it was \
                 started with (its `-datadir`), or the file its `-rpccookiefile` names, then press \
                 Connect. A Bitcoin Core started with `-rpcpassword` writes no cookie file, and \
                 Refugium signs in with the cookie file only in this version."
            ),
            ScriptedCore::new(),
        ),
        (
            "U1a folder",
            "Node not reachable",
            format!(
                "Refugium cannot reach Bitcoin Core: it cannot read the cookie file {cookie} (Is a \
                 directory (os error 21)). This is a folder: Cookie file needs the file `.cookie` \
                 in the `signet` folder inside the folder Bitcoin Core was started with (its \
                 `-datadir`). Put that file in Cookie file, then press Connect."
            ),
            cookie_error(ReadKind::Folder, "Is a directory (os error 21)"),
        ),
        (
            "U1a permission",
            "Node not reachable",
            format!(
                "Refugium cannot reach Bitcoin Core: it cannot read the cookie file {cookie} \
                 (Permission denied (os error 13)). Run Refugium as the user that runs Bitcoin \
                 Core, then press Retry."
            ),
            cookie_error(ReadKind::PermissionDenied, "Permission denied (os error 13)"),
        ),
        (
            "U1a other",
            "Node not reachable",
            format!(
                "Refugium cannot reach Bitcoin Core: it cannot read the cookie file {cookie} \
                 (stream did not contain valid UTF-8). Put in Cookie file the cookie file Bitcoin \
                 Core wrote, then press Connect."
            ),
            cookie_error(ReadKind::Other, "stream did not contain valid UTF-8"),
        ),
        (
            "U2",
            "Node not reachable",
            nr("no node answers at 127.0.0.1:38332. Start Bitcoin Core with `-signet` and `-server`, or correct the port"),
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
            nr(&format!("Bitcoin Core refused the sign-in from the cookie file {cookie}")),
            failing(Method::GetNetworkInfo, Failure::Http { status: 401 }),
        ),
        (
            "check 4",
            "Node too old",
            "Your node is Core 25.2. Refugium needs Core 26.0 or newer.".into(),
            old,
        ),
        (
            "check 5",
            "Wrong network",
            "This node is on main, not signet. Start it with `-signet`, then press Retry.".into(),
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
            "Your node runs with wallets disabled. Restart it without `-disablewallet`, then press Retry."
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
             funds confirmed before its prune height)\nRefugium needs an unpruned node."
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
        assert_eq!(
            status(&app),
            name,
            "{case}: the status bar shows the state's name"
        );
        assert!(has_label(&app, name), "{case}: status bar");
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
        "This looks like seed words. Refugium never takes cold seeds here. If these are the words \
         of one of your cold seeds, treat that seed as exposed: before any deposit, make a new seed \
         for its seat; if the setup holds coins, plan a move (Recovery manual)."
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
        by_label(&app, "Create a setup").invoke_accessible_default_action();
        assert_eq!(route(&app), Route::CreateSetup, "{name}");
        let c = app.global::<CreateBridge>();
        c.invoke_choose_preset("owner-heir".into());
        assert!(c.invoke_open_step(2), "{name}");
        let a = c.invoke_add_participant();
        c.invoke_set_role(a, "creator".into());
        c.invoke_toggle_letter(a, "B".into());
        let h = c.invoke_add_participant();
        c.invoke_set_role(h, "heir".into());
        c.invoke_toggle_letter(h, "P".into());
        c.invoke_set_seat_letter(0, "B".into());
        c.invoke_set_seat_letter(1, "P".into());
        c.invoke_set_sibling(true);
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
        by_label(&app, "Open a setup from its plates").invoke_accessible_default_action();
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
