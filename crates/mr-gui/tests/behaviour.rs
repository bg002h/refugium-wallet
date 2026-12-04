//! Behaviour tests on Slint's testing backend (addendum G-19; plan U1 and lane
//! U's Done-when). Every rule lives in refugium-view; these check that the shell
//! renders it and forwards the user's actions.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use common::{by_label, has_label};
use mr_gui::shell;
use mr_gui::ui::{AppWindow, Route, ShellBridge};
use refugium_view::fixtures;
use slint::ComponentHandle;

fn app() -> AppWindow {
    i_slint_backend_testing::init_no_event_loop();
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 1080.0));
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(refugium_node::fake::ScriptedCore::new().factory()),
        std::rc::Rc::new(mr_gui::clock::InstantClock::new()),
    ));
    app.show().unwrap();
    app
}

fn route(app: &AppWindow) -> Route {
    app.global::<ShellBridge>().get_route()
}

#[test]
fn start_screen_lists_every_profile() {
    // Rewritten in D23-2 (plan lane D23, "Existing tests and goldens"; PMD-6,
    // UI §6 "This round"): no profile picker and no lost-computer report;
    // "Connect to your node" and "Open a Refugium from its plates". D23-3 adds
    // "Create a Refugium" (UI §6 "This round": the first of the three).
    let app = app();
    assert_eq!(route(&app), Route::Start);
    assert!(has_label(&app, "Create a Refugium"));
    assert!(has_label(&app, "Connect to your node"));
    assert!(has_label(&app, "Open a Refugium from its plates"));
    assert!(has_label(&app, "Open saved work"));
    let nodes = common::dump(&app);
    assert!(
        !nodes.iter().any(|n| n.label.starts_with("Open profile ")),
        "no profile picker"
    );
    assert!(!has_label(
        &app,
        "Report a lost or compromised Refugium computer"
    ));
    let buttons: Vec<&str> = nodes
        .iter()
        .filter(|n| n.role == i_slint_backend_testing::AccessibleRole::Button)
        .map(|n| n.label.as_str())
        .collect();
    assert_eq!(
        buttons,
        [
            "Create a Refugium",
            "Open a Refugium from its plates",
            "Open saved work",
            "Connect to your node",
            "How Refugium works",
            "Settings",
            "Open Testnet4 window"
        ]
    );
}

#[test]
fn opening_a_profile_lands_on_overview_and_back() {
    let app = app();
    app.invoke_open_profile(0);
    assert_eq!(route(&app), Route::Overview);
    assert_eq!(app.get_active_profile().name, "Family vault");
    // Mainnet: no network band (UI §4.2).
    assert_eq!(app.get_band(), "");
    assert!(
        !common::dump(&app)
            .iter()
            .any(|n| n.label.starts_with("Network: "))
    );
    assert_eq!(
        app.get_tagline(),
        "Cold keys stay on your signers and plates"
    );
    assert!(has_label(&app, "Cold keys stay on your signers and plates"));
    // The icon-only switch goes back to the start screen.
    by_label(&app, "Switch profile").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::Start);
}

#[test]
fn sidebar_navigates_in_the_specs_order() {
    let app = app();
    app.invoke_open_profile(0);
    let tabs: Vec<String> = common::dump(&app)
        .into_iter()
        .filter(|n| n.role == i_slint_backend_testing::AccessibleRole::Tab)
        .map(|n| n.label)
        .collect();
    assert_eq!(
        tabs,
        [
            "Overview",
            "Receive",
            "Epochs",
            "Setups",
            "Plates & kits",
            "Signers",
            "Recovery manual"
        ]
    );
    for (label, want) in [
        ("Receive", Route::Receive),
        ("Epochs", Route::Epochs),
        ("Setups", Route::Setups),
        ("Plates & kits", Route::PlatesKits),
        ("Signers", Route::Signers),
        ("Recovery manual", Route::RecoveryManual),
        ("Overview", Route::Overview),
    ] {
        let item = by_label(&app, label);
        item.invoke_accessible_default_action();
        assert_eq!(route(&app), want, "{label}");
        // The selected destination is exposed as selected (addendum §3).
        assert_eq!(by_label(&app, label).accessible_item_selected(), Some(true));
    }
}

#[test]
fn profile_plate_kits_opens_plate_entry() {
    let app = app();
    app.invoke_open_profile(0);
    by_label(&app, "Plates & kits").invoke_accessible_default_action();
    by_label(&app, "Enter plates").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::Restore);
}

#[test]
fn signet_profile_shows_the_band_naming_the_network() {
    let app = app();
    app.invoke_open_profile(1);
    assert_eq!(app.get_band(), "Signet");
    assert!(has_label(&app, "Network: Signet"));
}

#[test]
fn testnet4_profile_shows_its_chain_label() {
    // Plan U1 Done-when: a testnet profile bound to `testnet4` shows that label.
    let app = app();
    app.invoke_open_profile(2);
    assert!(has_label(&app, "Network: Testnet · testnet4"));
    assert!(has_label(&app, "Testnet · testnet4"));
    assert!(
        !common::dump(&app)
            .iter()
            .any(|n| n.label.contains("this profile uses testnet3"))
    );
}

#[test]
fn testnet3_profile_on_core_27_shows_the_spec_text_verbatim() {
    // Plan U1 Done-when; UI §4.2 "Which chain 'Testnet' is" (fed from a fixture
    // until plan A1 reports the node's version).
    let text = "Your node is Core 27.2: this profile uses testnet3, which Bitcoin Core 28.0 \
                deprecated; testnet4 needs Core 28.0 or newer.";
    let app = app();
    // Rewritten in D23-2 (PMD-6): the start screen shows no profile, so not
    // its text either (it was "On the start screen, with the profile").
    assert!(!has_label(&app, text));
    app.invoke_open_profile(3);
    // And with the open profile, beside the chain label.
    assert!(has_label(&app, text));
    assert!(has_label(&app, "Network: Testnet · testnet3"));
}

#[test]
fn new_setup_opens_the_wizard_and_cancel_returns() {
    let app = app();
    app.invoke_open_profile(0);
    by_label(&app, "New setup").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::CreateWizard);
    by_label(&app, "Leave for now").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::Overview);
}

#[test]
fn start_actions_need_no_profile() {
    // Rewritten in D23-4 (plan lane D23, "Existing tests and goldens"): the
    // start screen's "Open a Refugium from its plates" opens the round's
    // Restore (UI §12.1); the stand-in flow stays at `Route::OpenFromPlates`.
    let app = app();
    by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::Restore);
}

/// No profile's chrome on a start-screen flow: no profile name or network,
/// no band, no sidebar destination, no footer. Asserted on the window's
/// properties and its tree.
fn assert_no_profile_chrome(app: &AppWindow, gone: &[&str]) {
    assert_eq!(app.get_active_profile().name, "");
    assert_eq!(app.get_active_profile().network, "");
    assert_eq!(app.get_band(), "");
    assert_eq!(app.get_node_label(), "");
    let labels: Vec<String> = common::dump(app).into_iter().map(|n| n.label).collect();
    for l in gone.iter().chain(&[
        "Overview",
        "Receive",
        "Epochs",
        "Setups",
        "Plates & kits",
        "Signers",
        "Recovery manual",
        "Switch profile",
        "Cold keys stay on your signers and plates",
    ]) {
        assert!(
            !labels.iter().any(|x| x == l || x.starts_with("Network: ")),
            "{l:?} shown on a start flow: {labels:?}"
        );
    }
    assert!(has_label(app, "Back to start"), "{labels:?}");
}

/// R1-I2: the start screen's own flows need no profile, so after "Switch
/// profile" they show none of the closed profile's chrome.
#[test]
fn start_flows_show_no_profile_chrome() {
    let app = app();
    // First visit: no profile ever opened. Re-pointed in D23-4 (plan lane
    // D23, "Existing tests and goldens"): the stand-in flow is reached by its
    // route, the start screen's button now opening Restore.
    app.global::<ShellBridge>()
        .invoke_navigate(Route::OpenFromPlates);
    assert_no_profile_chrome(&app, &[]);
    by_label(&app, "Back to start").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::Start);
    // After a testnet profile was open and closed.
    app.invoke_open_profile(3);
    assert_eq!(app.get_band(), "Testnet · testnet3");
    by_label(&app, "Switch profile").invoke_accessible_default_action();
    app.global::<ShellBridge>()
        .invoke_navigate(Route::OpenFromPlates);
    assert_eq!(route(&app), Route::OpenFromPlates);
    assert_no_profile_chrome(&app, &["Old testnet"]);
    assert!(has_label(&app, "Open a setup from its plates"));
    by_label(&app, "Back to start").invoke_accessible_default_action();
    app.invoke_open_profile(0);
    by_label(&app, "Switch profile").invoke_accessible_default_action();
    app.global::<ShellBridge>()
        .invoke_navigate(Route::ReportCompromise);
    assert_eq!(route(&app), Route::ReportCompromise);
    assert_no_profile_chrome(&app, &["Family vault"]);
}

/// R1-I3: UI §6's footer keeps its tagline on a narrow window (it wraps
/// instead).
#[test]
fn narrow_footer_keeps_the_tagline() {
    let app = app();
    app.window()
        .set_size(slint::LogicalSize::new(720.0, 1080.0));
    app.invoke_open_profile(1);
    let tagline: Vec<common::Node> = common::dump(&app)
        .into_iter()
        .filter(|n| n.label == "Cold keys stay on your signers and plates")
        .collect();
    assert_eq!(tagline.len(), 1, "{tagline:?}");
    let t = &tagline[0];
    // Inside the window, below the content, and not cut off.
    assert!(t.x >= 0.0 && t.x + t.w <= 720.0 + 0.5, "{t:?}");
    assert!(t.y + t.h <= 1080.0 + 0.5, "{t:?}");
    assert!(has_label(&app, "Network: Signet"));
    app.window()
        .set_size(slint::LogicalSize::new(360.0, 1080.0));
    let t = common::dump(&app)
        .into_iter()
        .find(|n| n.label == "Cold keys stay on your signers and plates")
        .expect("tagline at 360 px");
    assert!(t.x >= 0.0 && t.x + t.w <= 360.0 + 0.5, "{t:?}");
}

#[test]
fn navigation_without_a_profile_is_refused_by_the_model() {
    // The screen asks; refugium-view decides (plan lane U).
    let app = app();
    app.global::<ShellBridge>().invoke_navigate(Route::Overview);
    assert_eq!(route(&app), Route::Start);
}
