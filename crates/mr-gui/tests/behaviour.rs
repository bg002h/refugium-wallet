//! Behaviour tests on Slint's testing backend (addendum G-19; plan U1 and lane
//! U's Done-when). Every rule lives in refugium-view; these check that the shell
//! renders it and forwards the user's actions.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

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
    std::mem::forget(shell::install(&app, fixtures::profiles()));
    app.show().unwrap();
    app
}

fn route(app: &AppWindow) -> Route {
    app.global::<ShellBridge>().get_route()
}

#[test]
fn start_screen_lists_every_profile() {
    let app = app();
    assert_eq!(route(&app), Route::Start);
    for label in [
        "Open profile Family vault, Mainnet",
        "Open profile Signet rehearsal, Signet",
        "Open profile Testnet practice, Testnet (testnet4)",
        "Open profile Old testnet, Testnet (testnet3)",
        "Open profile Regtest lab, Regtest",
    ] {
        assert!(has_label(&app, label), "{label}");
    }
    assert!(has_label(&app, "Open a setup from its plates"));
    assert!(has_label(
        &app,
        "Report a lost or compromised Refugium computer"
    ));
}

#[test]
fn opening_a_profile_lands_on_overview_and_back() {
    let app = app();
    by_label(&app, "Open profile Family vault, Mainnet").invoke_accessible_default_action();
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
    by_label(&app, "Open profile Family vault, Mainnet").invoke_accessible_default_action();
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
fn signet_profile_shows_the_band_naming_the_network() {
    let app = app();
    by_label(&app, "Open profile Signet rehearsal, Signet").invoke_accessible_default_action();
    assert_eq!(app.get_band(), "Signet");
    assert!(has_label(&app, "Network: Signet"));
}

#[test]
fn testnet4_profile_shows_its_chain_label() {
    // Plan U1 Done-when: a testnet profile bound to `testnet4` shows that label.
    let app = app();
    by_label(&app, "Open profile Testnet practice, Testnet (testnet4)")
        .invoke_accessible_default_action();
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
    // On the start screen, with the profile.
    assert!(has_label(&app, text));
    by_label(&app, "Open profile Old testnet, Testnet (testnet3)")
        .invoke_accessible_default_action();
    // And with the open profile, beside the chain label.
    assert!(has_label(&app, text));
    assert!(has_label(&app, "Network: Testnet · testnet3"));
}

#[test]
fn new_setup_opens_the_wizard_and_cancel_returns() {
    let app = app();
    by_label(&app, "Open profile Family vault, Mainnet").invoke_accessible_default_action();
    by_label(&app, "New setup").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::CreateWizard);
    by_label(&app, "Leave for now").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::Overview);
}

#[test]
fn start_actions_need_no_profile() {
    let app = app();
    by_label(&app, "Open a setup from its plates").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::OpenFromPlates);
}

#[test]
fn navigation_without_a_profile_is_refused_by_the_model() {
    // The screen asks; refugium-view decides (plan lane U).
    let app = app();
    app.global::<ShellBridge>().invoke_navigate(Route::Overview);
    assert_eq!(route(&app), Route::Start);
}
