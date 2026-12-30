//! Behaviour of the shell's GUI-free view model (plan lane U, U1 subset):
//! profiles and networks (UI §4.2), navigation (UI §6) and the verbatim
//! crash and start-failure texts (UI §10.3, addendum P-16).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::app::{AppView, NavError};
use refugium_view::fixtures;
use refugium_view::network::{CoreVersion, Network, TestnetChain};
use refugium_view::profile::{ProfileError, ProfileView};
use refugium_view::route::Route;
use refugium_view::texts;

#[test]
fn units_and_band_per_network() {
    // UI §4.2 "Network band": mainnet BTC, signet sBTC, testnet tBTC, regtest rBTC;
    // only non-mainnet profiles show the band.
    assert_eq!(Network::Mainnet.unit(), "BTC");
    assert_eq!(Network::Signet.unit(), "sBTC");
    assert_eq!(Network::Testnet.unit(), "tBTC");
    assert_eq!(Network::Regtest.unit(), "rBTC");
    assert!(!Network::Mainnet.shows_band());
    for n in [Network::Signet, Network::Testnet, Network::Regtest] {
        assert!(n.shows_band());
    }
}

#[test]
fn testnet_chains_are_kept_apart() {
    // UI §4.2 "Finding the node": Core's `test` (testnet3) and `testnet4`.
    assert_eq!(TestnetChain::Testnet3.core_chain_name(), "test");
    assert_eq!(TestnetChain::Testnet4.core_chain_name(), "testnet4");
    assert_eq!(TestnetChain::Testnet4.label(), "testnet4");
    assert_eq!(TestnetChain::Testnet3.label(), "testnet3");
}

#[test]
fn testnet4_profile_shows_its_chain_label() {
    // Plan U1 Done-when: a testnet profile bound to `testnet4` shows that chain label.
    let p = fixtures::testnet4_profile();
    assert_eq!(p.chain_label(), Some("testnet4"));
    assert_eq!(p.band_label().as_deref(), Some("Testnet · testnet4"));
    assert_eq!(p.testnet3_notice(), None);
}

#[test]
fn testnet3_on_core_26_or_27_shows_the_spec_text_verbatim() {
    // UI §4.2 "Which chain 'Testnet' is"; plan U1 Done-when (RC2-M2).
    let p = fixtures::testnet3_core27_profile();
    assert_eq!(p.chain_label(), Some("testnet3"));
    assert_eq!(
        p.testnet3_notice().as_deref(),
        Some(
            "Your node is Core 27.2: this profile uses testnet3, which Bitcoin Core 28.0 \
             deprecated; testnet4 needs Core 28.0 or newer."
        )
    );
    let p26 = ProfileView::new(
        "t",
        Network::Testnet,
        Some(TestnetChain::Testnet3),
        fixtures::synced_node(Some(CoreVersion::new(26, 0)), 1),
    )
    .unwrap();
    assert_eq!(
        p26.testnet3_notice().as_deref(),
        Some(
            "Your node is Core 26.0: this profile uses testnet3, which Bitcoin Core 28.0 \
             deprecated; testnet4 needs Core 28.0 or newer."
        )
    );
}

#[test]
fn testnet3_text_only_for_core_26_and_27() {
    for (major, shown) in [
        (25, false),
        (26, true),
        (27, true),
        (28, false),
        (30, false),
    ] {
        let p = ProfileView::new(
            "t",
            Network::Testnet,
            Some(TestnetChain::Testnet3),
            fixtures::synced_node(Some(CoreVersion::new(major, 1)), 1),
        )
        .unwrap();
        assert_eq!(p.testnet3_notice().is_some(), shown, "Core {major}");
    }
    // A testnet4 profile never shows it, and neither does a non-testnet one.
    assert_eq!(fixtures::testnet4_profile().testnet3_notice(), None);
    assert_eq!(fixtures::mainnet_profile().testnet3_notice(), None);
}

#[test]
fn chain_binding_only_for_testnet() {
    let err = ProfileView::new(
        "x",
        Network::Signet,
        Some(TestnetChain::Testnet4),
        fixtures::no_node(),
    )
    .unwrap_err();
    assert_eq!(err, ProfileError::ChainOnNonTestnet);
    // A testnet profile created with no node reachable is not bound yet (UI §4.2).
    let unbound = ProfileView::new("x", Network::Testnet, None, fixtures::no_node()).unwrap();
    assert_eq!(unbound.chain_label(), None);
    assert_eq!(
        unbound.band_label().as_deref(),
        Some("Testnet · chain not bound yet")
    );
}

#[test]
fn mainnet_has_no_band() {
    let p = fixtures::mainnet_profile();
    assert_eq!(p.band_label(), None);
    assert_eq!(p.chain_label(), None);
}

#[test]
fn sidebar_order_is_the_specs() {
    // UI §6.
    let labels: Vec<&str> = Route::SIDEBAR.iter().map(|r| r.label()).collect();
    assert_eq!(
        labels,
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
}

#[test]
fn navigation_needs_a_profile() {
    let mut app = AppView::new(fixtures::profiles());
    assert_eq!(app.route(), Route::Start);
    assert_eq!(app.navigate(Route::Overview), Err(NavError::NoProfile));
    // The start screen's own actions do not need a profile (UI §6).
    assert_eq!(app.navigate(Route::OpenFromPlates), Ok(()));
    assert_eq!(app.navigate(Route::ReportCompromise), Ok(()));
    app.back_to_start();
    app.select_profile(0).unwrap();
    assert_eq!(app.route(), Route::Overview);
    assert_eq!(app.active_profile().unwrap().name(), "Family vault");
    for r in Route::SIDEBAR {
        app.navigate(r).unwrap();
        assert_eq!(app.route(), r);
    }
    app.navigate(Route::CreateWizard).unwrap();
    assert_eq!(app.route(), Route::CreateWizard);
    app.back_to_start();
    assert_eq!(app.route(), Route::Start);
    assert!(app.active_profile().is_none());
}

#[test]
fn selecting_a_missing_profile_fails() {
    let mut app = AppView::new(fixtures::profiles());
    assert_eq!(app.select_profile(99), Err(NavError::UnknownProfile));
    assert_eq!(app.route(), Route::Start);
}

#[test]
fn footer_shows_node_band_and_tagline() {
    // UI §6: node state, the band when not mainnet, and the tagline.
    let mut app = AppView::new(fixtures::profiles());
    app.select_profile(0).unwrap();
    let f = app.footer().unwrap();
    assert_eq!(f.band, None);
    assert_eq!(f.tagline, "Cold keys stay on your signers and plates");
    assert!(!f.node_label.is_empty());
    let signet = app
        .profiles()
        .iter()
        .position(|p| p.network() == Network::Signet)
        .unwrap();
    app.select_profile(signet).unwrap();
    assert_eq!(app.footer().unwrap().band.as_deref(), Some("Signet"));
}

#[test]
fn crash_text_is_the_owners_copy() {
    // UI §10.3 (P-16): "Refugium Wallet stopped unexpectedly." with the version and the
    // source location, and nothing else but the documented hints.
    assert_eq!(
        texts::CRASH_HEADLINE,
        "Refugium Wallet stopped unexpectedly."
    );
    assert_eq!(
        texts::START_FAILURE_HEADLINE,
        "Refugium Wallet could not start on this computer."
    );
    assert_eq!(
        texts::SOFTWARE_RENDER_HINT,
        "Try starting it with --software-render."
    );
    let m = texts::crash_message("0.1.0-dev", Some("crates/x.rs:7"), false);
    assert_eq!(
        m,
        "Refugium Wallet stopped unexpectedly.\n\nVersion 0.1.0-dev, at crates/x.rs:7"
    );
    let m = texts::crash_message("0.1.0-dev", Some("crates/x.rs:7"), true);
    assert_eq!(
        m,
        "Refugium Wallet stopped unexpectedly.\n\nVersion 0.1.0-dev, at crates/x.rs:7\n\n\
         Try starting it with --software-render."
    );
}

#[test]
fn start_failure_never_carries_the_software_hint() {
    for linux in [false, true] {
        let m = texts::start_failure_message("0.1.0-dev", None, linux, &[]);
        assert!(
            m.starts_with("Refugium Wallet could not start on this computer.\n\nVersion 0.1.0-dev")
        );
        assert!(!m.contains("--software-render"));
        assert_eq!(m.contains("mr-gui --diagnostic"), linux);
    }
}

#[test]
fn no_crash_text_claims_what_happened() {
    // UI §10.3: never "nothing was sent" or "plates are unaffected" (R41-M5).
    let all = [
        texts::crash_message("v", Some("a:1"), true),
        texts::start_failure_message("v", Some("a:1"), true, &["libX11.so.6"]),
    ];
    for m in all {
        let lower = m.to_lowercase();
        for banned in ["nothing was sent", "unaffected", "engrav", "funds", "safe"] {
            assert!(!lower.contains(banned), "{banned:?} in {m:?}");
        }
    }
}

#[test]
fn missing_library_message_names_each_soname() {
    let m = texts::start_failure_message(
        "0.1.0-dev",
        None,
        true,
        &["libxkbcommon-x11.so.0", "libxcb-xkb.so.1"],
    );
    assert!(m.contains("libxkbcommon-x11.so.0"));
    assert!(m.contains("libxkbcommon-x11-0"), "Debian package named");
    assert!(m.contains("libxcb-xkb.so.1"));
}

#[test]
fn fixtures_cover_every_network() {
    let ps = fixtures::profiles();
    for n in [
        Network::Mainnet,
        Network::Signet,
        Network::Testnet,
        Network::Regtest,
    ] {
        assert!(ps.iter().any(|p| p.network() == n), "{n:?}");
    }
}

/// build-journey-closure row 2: Back to start leaves nothing of the closed Refugium's screens
/// (the open wallet, how Send and Receive were reached, where the Node and unbuilt pages were
/// opened from) for the next Refugium to read.
#[test]
fn journey_back_to_start_clears_the_screens_state() {
    let mut app = AppView::new(fixtures::profiles());
    app.select_profile(0).unwrap();
    app.navigate(Route::Dashboard).unwrap();
    app.navigate(Route::Node).unwrap();
    app.open_wallet_receive(0, 1, "Everyday");
    app.navigate(Route::Send).unwrap();
    assert!(app.send_from_wallet());
    app.navigate(Route::Tour).unwrap();
    app.back_to_start();
    assert_eq!(app.route(), Route::Start);
    assert!(app.wallet().is_none(), "the closed Refugium's wallet");
    assert!(!app.send_from_wallet(), "Send's origin");
    // navigate() already resets this; journey_back_to_start_clears_receive_press pins back_to_start.
    assert!(!app.receive_pressed(), "Receive's press");
    assert_eq!(
        app.continue_to().0,
        Route::Start,
        "the Node screen's origin"
    );
}

#[test]
fn journey_back_to_start_clears_receive_press() {
    let mut app = AppView::new(fixtures::profiles());
    app.select_profile(0).unwrap();
    app.open_wallet_receive(0, 1, "Everyday");
    assert!(app.receive_pressed());
    app.back_to_start();
    assert!(!app.receive_pressed(), "Receive's press");
}

#[test]
fn start_flows_carry_no_profile_chrome() {
    let mut app = AppView::new(fixtures::profiles());
    assert!(!app.shows_profile_chrome());
    app.select_profile(0).unwrap();
    assert!(app.shows_profile_chrome());
    app.back_to_start();
    assert!(app.active_profile().is_none());
    for r in [Route::OpenFromPlates, Route::ReportCompromise] {
        app.navigate(r).unwrap();
        assert!(!app.shows_profile_chrome(), "{r:?}");
        assert!(app.footer().is_none(), "{r:?}");
    }
}

/// D24-E32 (1): the start-up try ending on an open Node screen keeps the place.
#[test]
fn continue_place_kept_when_node_reopens() {
    for (from, want) in [
        (
            Route::CreateSetup,
            (Route::CreateSetup, "Continue to Create a Refugium"),
        ),
        (
            Route::Restore,
            (
                Route::Restore,
                "Continue to Open a Refugium from its plates",
            ),
        ),
        (Route::Start, (Route::Start, "Continue to the start screen")),
    ] {
        let mut app = AppView::new(fixtures::profiles());
        app.navigate(from).unwrap();
        app.navigate(Route::Node).unwrap();
        app.navigate(Route::Node).unwrap();
        assert_eq!(
            (app.continue_to().0, app.continue_to().1.as_str()),
            want,
            "from {from:?}"
        );
    }
}

/// "Continue to <place>": the screen shown when the Node screen opened.
#[test]
fn continue_place_labels() {
    for (from, want) in [
        (Route::Start, (Route::Start, "Continue to the start screen")),
        (
            Route::CreateSetup,
            (Route::CreateSetup, "Continue to Create a Refugium"),
        ),
        (
            Route::Restore,
            (
                Route::Restore,
                "Continue to Open a Refugium from its plates",
            ),
        ),
        (
            Route::Dashboard,
            (Route::Dashboard, "Continue to Dashboard"),
        ),
        (Route::Send, (Route::Send, "Continue to Send")),
        (
            Route::OpenFromPlates,
            (Route::Start, "Continue to the start screen"),
        ),
    ] {
        let mut app = AppView::new(fixtures::profiles());
        app.navigate(from).unwrap();
        app.navigate(Route::Node).unwrap();
        assert_eq!(
            (app.continue_to().0, app.continue_to().1.as_str()),
            want,
            "from {from:?}"
        );
    }
    // The rail's pages (coordinator ruling 2026-11-19, by the built pattern).
    for (from, label) in [
        (Route::RailPlates, "Continue to Plates"),
        (Route::RailSigners, "Continue to Signers"),
        (Route::RailSettings, "Continue to Settings"),
    ] {
        let mut app = AppView::new(fixtures::profiles());
        app.navigate(from).unwrap();
        app.navigate(Route::Node).unwrap();
        assert_eq!(app.continue_to(), (from, label.to_owned()), "from {from:?}");
    }
    // A wallet screen: the crumb's names, "Continue to <R>, <E>" (same ruling).
    let mut app = AppView::new(fixtures::profiles());
    app.navigate(Route::Dashboard).unwrap();
    app.open_wallet(0, 2, "Family vault");
    app.navigate(Route::Node).unwrap();
    assert_eq!(
        app.continue_to(),
        (
            Route::Wallet,
            "Continue to Family vault, Epoch II".to_owned()
        )
    );
}

/// W-I1: Node opened from a page the rail counts (a manual, glossary or Finding-your-way page,
/// the tour, Refresh the wait, Move forward) continues to that place, not to the start screen.
#[test]
fn walk_i1_continue_returns_to_the_page_the_rail_left() {
    for (from, label) in [
        (Route::ManualPage, "Continue to Recovery manual"),
        (Route::GlossaryPage, "Continue to Glossary"),
        (Route::FindingYourWay, "Continue to Finding your way"),
        (Route::Tour, "Continue to How Refugium works"),
    ] {
        let mut app = AppView::new(fixtures::profiles());
        app.navigate(Route::Dashboard).unwrap();
        app.navigate(from).unwrap();
        app.navigate(Route::Node).unwrap();
        assert_eq!(app.continue_to(), (from, label.to_owned()), "from {from:?}");
    }
    for from in [Route::Refresh, Route::MoveForward, Route::MoveIn] {
        let mut app = AppView::new(fixtures::profiles());
        app.navigate(Route::Dashboard).unwrap();
        app.open_wallet(0, 2, "Family vault");
        app.navigate(from).unwrap();
        app.navigate(Route::Node).unwrap();
        assert_eq!(
            app.continue_to(),
            (
                Route::Wallet,
                "Continue to Family vault, Epoch II".to_owned()
            ),
            "from {from:?}"
        );
    }
}

/// W-I3: Send reached through the Node screen's Continue keeps that it came from the wallet.
#[test]
fn walk_i3_send_keeps_its_wallet_through_node_continue() {
    let mut app = AppView::new(fixtures::profiles());
    app.navigate(Route::Dashboard).unwrap();
    app.open_wallet(0, 0, "Family vault");
    app.navigate(Route::Send).unwrap();
    assert!(app.send_from_wallet());
    app.navigate(Route::Node).unwrap();
    let (to, _) = app.continue_to();
    app.navigate(to).unwrap();
    assert_eq!(app.route(), Route::Send);
    assert!(app.send_from_wallet(), "Send forgot its wallet");
    assert_eq!(app.crumb().last().map(String::as_str), Some("Send"));
    assert_eq!(app.up_target(), Some(Route::Wallet));
    // Send opened from the dashboard stays from the dashboard.
    let mut app = AppView::new(fixtures::profiles());
    app.navigate(Route::Dashboard).unwrap();
    app.navigate(Route::Send).unwrap();
    app.navigate(Route::Node).unwrap();
    app.navigate(Route::Send).unwrap();
    assert!(!app.send_from_wallet());
}

/// W-I1: after Continue, Close on the page still goes where the page was first opened from.
#[test]
fn walk_i1_page_keeps_its_opener_through_node_continue() {
    let mut app = AppView::new(fixtures::profiles());
    app.navigate(Route::Dashboard).unwrap();
    app.navigate(Route::RailPlates).unwrap();
    app.navigate(Route::ManualPage).unwrap();
    assert_eq!(app.close_target(), Some(Route::RailPlates));
    app.navigate(Route::Node).unwrap();
    let (to, _) = app.continue_to();
    app.navigate(to).unwrap();
    assert_eq!(app.route(), Route::ManualPage);
    assert_eq!(app.close_target(), Some(Route::RailPlates));
    assert_eq!(app.rail_selected(), 1);
}

#[test]
fn nested_help_retains_the_origin_and_rail() {
    for origin in [Route::Start, Route::Dashboard] {
        let mut app = AppView::new(fixtures::profiles());
        app.navigate(origin).unwrap();
        app.navigate(Route::Tour).unwrap();
        app.navigate(Route::FindingYourWay).unwrap();
        assert_eq!(app.rail_shown(), origin == Route::Dashboard);
        assert!(app.close_page());
        assert_eq!(app.route(), Route::Tour);
        assert_eq!(app.rail_shown(), origin == Route::Dashboard);
        assert!(app.close_page());
        assert_eq!(app.route(), origin);
    }
}
