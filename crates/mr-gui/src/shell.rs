//! The shell controller (plan U1): binds refugium-view's [`AppView`] to the
//! Slint [`AppWindow`]. Every rule is in `AppView`; this module only converts
//! and forwards (plan lane U: screens hold no rules).
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;
use std::rc::Rc;

use refugium_node::core::Core;
use refugium_view::app::AppView;
use refugium_view::local::LocalWallet;
use refugium_view::local::core::LocalCore;
use refugium_view::profile::ProfileView;
use refugium_view::route::Route;
use refugium_view::texts;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::clipboard::SystemClipboard;
use crate::clock::MonotonicClock;
use crate::create_round::CreateHandle;
use crate::node_screen::{self, NodeFactory, NodeHandle};
use crate::restore_round::RestoreHandle;
use crate::ui::{self, AppWindow, NodeBridge, ProfileItem, ShellBridge};
use crate::{balance_round, create_round, dashboard, diag, restore_round, round_fields, wizard};

/// The shared shell state, held by the callbacks.
pub type SharedView = Rc<RefCell<AppView>>;

/// Install the shell on a window over these profiles. The returned state stays
/// alive as long as the window's callbacks hold it.
///
/// Plan lane D23 ("Test seams"): `node` makes the Core each node job uses
/// (the HTTP client in the app; a scripted fake in tests and the screenshot
/// harness), and `clock` is the monotonic clock the round's local timers read.
/// `install` itself makes no Core call: the start-up try is
/// [`start_up_connect`]. It installs the round fields' guard (UI §4.6.1) with
/// the system clipboard.
pub fn install(
    app: &AppWindow,
    profiles: Vec<ProfileView>,
    node: NodeFactory,
    clock: Rc<dyn MonotonicClock>,
) -> SharedView {
    install_round(app, profiles, node, clock).view
}

/// What [`install_round`] installed: the shell's state, and the session's
/// node and Restore, which the debug-only test hook
/// `scripted-core-restore-set` follows ([`crate::test_hooks`]).
pub struct Installed {
    /// The shell's state, as [`install`] returns it.
    pub view: SharedView,
    /// The session's node.
    pub node: NodeHandle,
    /// The round's Restore.
    pub restore: RestoreHandle,
    /// The round's Create (its `CreateApi` seam, D24-E35 items 5 and 6).
    pub create: CreateHandle,
    /// The Kits page's seams.
    pub kits: Option<crate::kits_round::KitsHandle>,
}

/// [`install`], also giving the session's node and Restore.
pub fn install_round(
    app: &AppWindow,
    profiles: Vec<ProfileView>,
    node: NodeFactory,
    clock: Rc<dyn MonotonicClock>,
) -> Installed {
    install_round_with_clipboard(
        app,
        profiles,
        node,
        clock,
        Rc::new(SystemClipboard::default()),
    )
}

/// [`install_round`] over the given clipboard (the one seam a test swaps, so a
/// walk never reaches the desktop's clipboard, which every process shares).
pub fn install_round_with_clipboard(
    app: &AppWindow,
    profiles: Vec<ProfileView>,
    node: NodeFactory,
    clock: Rc<dyn MonotonicClock>,
    clipboard: Rc<dyn crate::clipboard::Clipboard>,
) -> Installed {
    let items: Vec<ProfileItem> = profiles.iter().map(profile_item).collect();
    let view: SharedView = Rc::new(RefCell::new(AppView::new(profiles)));
    app.set_profiles(ModelRc::new(VecModel::from(items)));
    app.set_tagline(texts::FOOTER_TAGLINE.into());

    let (v, w) = (view.clone(), app.as_weak());
    app.on_open_profile(move |i| {
        let Ok(i) = usize::try_from(i) else { return };
        let ok = v.borrow_mut().select_profile(i).is_ok();
        if ok {
            refresh_weak(&w, &v);
        }
    });

    let (v, w) = (view.clone(), app.as_weak());
    app.on_switch_profile(move || {
        v.borrow_mut().back_to_start();
        refresh_weak(&w, &v);
    });

    crate::help::install(app);
    dashboard::install(app, &view);
    wizard::install(app, &view);
    round_fields::install(app, clipboard.clone());
    // What is read from the chain: Restore and every job's Core share it (SPEC_no_trace 4.4).
    let local = LocalWallet::default();
    let held = local.clone();
    let node = Box::new(move |values: &_| -> Box<dyn Core + Send> {
        Box::new(LocalCore::new(node(values), held.clone()))
    });
    let node = node_screen::install(app, &view, node);
    let create = create_round::install(app, node.clone());
    let restore = restore_round::install(app, node.clone(), clock.clone(), clipboard);
    restore.set_local_wallet(local);
    create.attach_restore(app, &restore);
    restore.install_saved_kits(app, create.clone());
    let held = create.clone();
    let limited = create.clone();
    let gated = create.clone();
    balance_round::install(
        app,
        node.clone(),
        restore.clone(),
        clock,
        Rc::new(move |card| held.receive_warnings(card)),
        // The (k, e) limit of Receive (spec 3.3.8, D8, D9) replaces the step-9 wait.
        Rc::new(move |card, refuge, epoch| limited.receive_limit(card, refuge, epoch)),
        // E18 and E17: the kit page lines, and Receive off until a page is made and checked.
        Rc::new(move |card| gated.kit_gate(card)),
    );
    let (v, w, c) = (view.clone(), app.as_weak(), create.clone());
    app.global::<ShellBridge>().on_navigate(move |r| {
        let result = v.borrow_mut().navigate(from_ui(r));
        match result {
            Ok(()) => {
                crate::help::navigated(from_ui(r));
                refresh_weak(&w, &v);
                if let Some(app) = w.upgrade() {
                    c.route_changed(&app);
                }
            }
            Err(e) => diag!("navigation refused: {e:?}"),
        }
    });
    // The icon rail (SP-3): an item opens its target.
    let w = app.as_weak();
    let v = view.clone();
    app.on_rail_picked(move |i| {
        let to = match i {
            0 => Route::Dashboard,
            1 => Route::RailPlates,
            2 => Route::RailSigners,
            3 => Route::Node,
            4 => Route::RailSettings,
            _ => return,
        };
        if v.borrow().route() == to {
            return;
        }
        let Some(app) = w.upgrade() else { return };
        app.global::<ShellBridge>().invoke_navigate(to_ui(to));
    });
    // Close, Back and Esc: one level up (SP-5, SP-13). Leaving Send drops what it
    // built; leaving it for the dashboard (opened from there) reads again, as the
    // old Back did.
    let (w, v) = (app.as_weak(), view.clone());
    app.global::<ShellBridge>().on_close_page(move || {
        let Some(app) = w.upgrade() else { return };
        let (from, from_wallet, wallet) = {
            let v = v.borrow();
            (v.route(), v.send_from_wallet(), v.wallet().cloned())
        };
        let moved = v.borrow_mut().close_page();
        if moved {
            let to = v.borrow().route();
            crate::help::page_closed(&app, from, to);
            // GR-10.6: back from a wallet, focus is on its cell, in view.
            if from == Route::Wallet
                && let Some(wallet) = wallet
            {
                crate::grid_round::returning(&app, wallet.k, wallet.e);
            }
            if from == Route::Send {
                app.global::<crate::ui::SendBridge>().invoke_drop_result();
            }
            refresh_weak(&w, &v);
            if from == Route::Send && !from_wallet {
                app.global::<crate::ui::BalanceBridge>().invoke_opened();
            }
        }
    });
    // The one open-wallet entry (SP-6): a cell's click, Enter and Space.
    let (w, v) = (app.as_weak(), view.clone());
    app.global::<ShellBridge>()
        .on_open_wallet(move |k, e, refuge| {
            let (Ok(k), Ok(e)) = (usize::try_from(k), u64::try_from(e)) else {
                return;
            };
            v.borrow_mut().open_wallet(k, e, refuge.as_str());
            refresh_weak(&w, &v);
        });
    // The same entry with Receive pressed (SP-9): the picker's rows and a one-refuge Receive.
    let (w, v) = (app.as_weak(), view.clone());
    app.global::<ShellBridge>()
        .on_open_wallet_receive(move |k, e, refuge| {
            let (Ok(k), Ok(e)) = (usize::try_from(k), u64::try_from(e)) else {
                return;
            };
            v.borrow_mut().open_wallet_receive(k, e, refuge.as_str());
            refresh_weak(&w, &v);
        });
    // A press on part i of the crumb (SP-5): "All refuges" opens the dashboard,
    // "<R>" the dashboard with refuge k's first cell focused, "<E>" wallet (k, e).
    let (w, v) = (app.as_weak(), view.clone());
    app.global::<ShellBridge>().on_crumb_pressed(move |i| {
        let Some(app) = w.upgrade() else { return };
        let (from, wallet) = {
            let v = v.borrow();
            (v.route(), v.wallet().cloned())
        };
        let Some(wallet) = wallet else { return };
        let to = if i == 2 {
            Route::Wallet
        } else {
            Route::Dashboard
        };
        if v.borrow_mut().navigate(to).is_err() {
            return;
        }
        if from == Route::Send {
            app.global::<crate::ui::SendBridge>().invoke_drop_result();
        }
        let sb = app.global::<ShellBridge>();
        if i == 1 {
            let k = i32::try_from(wallet.k).unwrap_or(-1);
            sb.set_focus_k(k);
            // The refuge's first cell by the grid's own request, as "All refuges" names its cell: it
            // stays until the cell takes the focus, and the cell shows whole (W-I2).
            let g = app.global::<crate::ui::GridBridge>();
            g.set_focus_k(k);
            g.set_focus_e(-1);
        } else if i == 0 {
            // GR-10.6: "All refuges" lands on the wallet's cell too.
            crate::grid_round::returning(&app, wallet.k, wallet.e);
        }
        refresh_weak(&w, &v);
    });
    let w = app.as_weak();
    app.global::<ShellBridge>().on_focus_done(move || {
        if let Some(app) = w.upgrade() {
            app.global::<ShellBridge>().set_focus_k(-1);
        }
    });
    let b = app.global::<ShellBridge>();
    b.set_esc_key(texts::ESC_KEY.into());
    b.set_esc_hint(texts::ESC_HINT.into());
    b.set_nv_unbuilt(texts::NV_UNBUILT.into());
    b.set_nv_close(texts::NV_CLOSE.into());
    b.set_finding_title(texts::FW_TITLE.into());
    b.set_finding_lead(texts::FW_LEAD.into());
    let items: Vec<ui::FindingItem> = texts::FW_ITEMS
        .iter()
        .map(|i| {
            let (name, line) = texts::fw_item(i);
            ui::FindingItem {
                name: name.into(),
                line: line.into(),
            }
        })
        .collect();
    let rows = |items: &[(&str, &str)]| {
        ModelRc::new(VecModel::from(
            items
                .iter()
                .map(|(name, line)| ui::FindingItem {
                    name: (*name).into(),
                    line: (*line).into(),
                })
                .collect::<Vec<_>>(),
        ))
    };
    let guide: Vec<_> = refugium_view::restore::STEP_TITLES
        .iter()
        .copied()
        .zip(texts::RECOVERY_GUIDE)
        .collect();
    b.set_recovery_guide(rows(&guide));
    b.set_glossary(rows(&texts::GLOSSARY_ENTRIES));
    b.set_finding_items(ModelRc::new(VecModel::from(items)));
    refresh(app, &view.borrow());
    Installed {
        view,
        node,
        restore,
        create,
        kits: crate::kits_round::handle(),
    }
}

/// The start-up try (UI §4.2.1 row N1, "At start, Refugium runs one Connect
/// with the defaults"): call once, right after [`install`]. When it does not
/// give Synced, the Node screen opens.
pub fn start_up_connect(app: &AppWindow) {
    app.global::<NodeBridge>().invoke_start_up();
}

fn refresh_weak(w: &slint::Weak<AppWindow>, v: &SharedView) {
    if let Some(app) = w.upgrade() {
        refresh(&app, &v.borrow());
    }
}

/// Push the view's state into the window.
pub fn refresh(app: &AppWindow, view: &AppView) {
    // Cleared when no profile is open, so no closed profile's name, network or
    // notice can show (R1-I2).
    app.set_active_profile(view.active_profile().map(profile_item).unwrap_or_default());
    app.set_profile_chrome(view.shows_profile_chrome());
    let footer = view.footer();
    app.set_node_label(
        footer
            .as_ref()
            .map_or_else(SharedString::new, |f| f.node_label.as_str().into()),
    );
    app.set_band(
        footer
            .as_ref()
            .and_then(|f| f.band.as_deref())
            .unwrap_or_default()
            .into(),
    );
    let sb = app.global::<ShellBridge>();
    let leaving = sb.get_route() == crate::ui::Route::Wallet && view.route() != Route::Wallet;
    sb.set_route(to_ui(view.route()));
    if leaving {
        app.global::<crate::ui::BalanceBridge>()
            .invoke_wallet_left();
    }
    sb.set_crumb(ModelRc::new(VecModel::from(
        view.crumb()
            .into_iter()
            .map(SharedString::from)
            .collect::<Vec<_>>(),
    )));
    sb.set_send_from_wallet(view.send_from_wallet());
    sb.set_receive_pressed(view.receive_pressed());
    if let Some(w) = view.wallet() {
        sb.set_wallet_title(w.refuge.as_str().into());
        sb.set_wallet_k(i32::try_from(w.k).unwrap_or(-1));
        sb.set_wallet_e(i32::try_from(w.e).unwrap_or(0));
        sb.set_wallet_subtitle(format!("{}{}", w.gloss(), texts::MAIN_WALLET_SUFFIX).into());
    }
    app.global::<ShellBridge>()
        .set_rail_shown(view.rail_shown());
    app.global::<ShellBridge>()
        .set_rail_selected(view.rail_selected() as i32);
    if view.route() != Route::Start {
        // Leaving the start screen clears T8 (save/load SL-5).
        app.global::<crate::ui::SaveLoadBridge>()
            .invoke_left_start();
    }
    // "Continue to <place>" (UI §4.2.1 "Connected"): the label of the
    // screen shown when the Node screen opened.
    app.global::<crate::ui::NodeBridge>()
        .set_continue_label(view.continue_to().1.into());
    dashboard::refresh(app, view);
    wizard::refresh(app, view);
    if view.route() == Route::Wallet {
        app.global::<crate::ui::BalanceBridge>()
            .invoke_wallet_changed();
    }
}

/// A profile as the Slint struct; every string computed in refugium-view.
pub fn profile_item(p: &ProfileView) -> ProfileItem {
    ProfileItem {
        name: p.name().into(),
        network: p.network().name().into(),
        band: p.band_label().unwrap_or_default().into(),
        chain_label: p.chain_label().unwrap_or_default().into(),
        notice: p.testnet3_notice().unwrap_or_default().into(),
        node_label: p.node().footer_label().into(),
    }
}

/// refugium-view's route to the Slint enum.
pub fn to_ui(r: Route) -> ui::Route {
    match r {
        Route::Start => ui::Route::Start,
        Route::Overview => ui::Route::Overview,
        Route::Receive => ui::Route::Receive,
        Route::Epochs => ui::Route::Epochs,
        Route::Setups => ui::Route::Setups,
        Route::PlatesKits => ui::Route::PlatesKits,
        Route::Signers => ui::Route::Signers,
        Route::RecoveryManual => ui::Route::RecoveryManual,
        Route::CreateWizard => ui::Route::CreateWizard,
        Route::OpenFromPlates => ui::Route::OpenFromPlates,
        Route::ReportCompromise => ui::Route::ReportCompromise,
        Route::Node => ui::Route::Node,
        Route::CreateSetup => ui::Route::CreateSetup,
        Route::Restore => ui::Route::Restore,
        Route::Dashboard => ui::Route::Dashboard,
        Route::Send => ui::Route::RoundSend,
        Route::RailPlates => ui::Route::RailPlates,
        Route::RailSigners => ui::Route::RailSigners,
        Route::RailSettings => ui::Route::RailSettings,
        Route::RailKits => ui::Route::RailKits,
        Route::Tour => ui::Route::Tour,
        Route::FindingYourWay => ui::Route::FindingYourWay,
        Route::ManualPage => ui::Route::ManualPage,
        Route::GlossaryPage => ui::Route::GlossaryPage,
        Route::Wallet => ui::Route::Wallet,
        Route::Refresh => ui::Route::RoundRefresh,
        Route::MoveForward => ui::Route::RoundMoveForward,
        Route::MoveIn => ui::Route::RoundMoveIn,
    }
}

/// The Slint enum to refugium-view's route.
pub fn from_ui(r: ui::Route) -> Route {
    match r {
        ui::Route::Start => Route::Start,
        ui::Route::Overview => Route::Overview,
        ui::Route::Receive => Route::Receive,
        ui::Route::Epochs => Route::Epochs,
        ui::Route::Setups => Route::Setups,
        ui::Route::PlatesKits => Route::PlatesKits,
        ui::Route::Signers => Route::Signers,
        ui::Route::RecoveryManual => Route::RecoveryManual,
        ui::Route::CreateWizard => Route::CreateWizard,
        ui::Route::OpenFromPlates => Route::OpenFromPlates,
        ui::Route::ReportCompromise => Route::ReportCompromise,
        ui::Route::Node => Route::Node,
        ui::Route::CreateSetup => Route::CreateSetup,
        ui::Route::Restore => Route::Restore,
        ui::Route::Dashboard => Route::Dashboard,
        ui::Route::RoundSend => Route::Send,
        ui::Route::RailPlates => Route::RailPlates,
        ui::Route::RailSigners => Route::RailSigners,
        ui::Route::RailSettings => Route::RailSettings,
        ui::Route::RailKits => Route::RailKits,
        ui::Route::Tour => Route::Tour,
        ui::Route::FindingYourWay => Route::FindingYourWay,
        ui::Route::ManualPage => Route::ManualPage,
        ui::Route::GlossaryPage => Route::GlossaryPage,
        ui::Route::Wallet => Route::Wallet,
        ui::Route::RoundRefresh => Route::Refresh,
        ui::Route::RoundMoveForward => Route::MoveForward,
        ui::Route::RoundMoveIn => Route::MoveIn,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_round_trip() {
        for r in [
            Route::Start,
            Route::Overview,
            Route::Receive,
            Route::Epochs,
            Route::Setups,
            Route::PlatesKits,
            Route::Signers,
            Route::RecoveryManual,
            Route::CreateWizard,
            Route::OpenFromPlates,
            Route::ReportCompromise,
            Route::Node,
            Route::CreateSetup,
            Route::Restore,
            Route::Dashboard,
            Route::Send,
            Route::RailPlates,
            Route::RailSigners,
            Route::RailSettings,
            Route::RailKits,
            Route::Tour,
            Route::FindingYourWay,
            Route::ManualPage,
            Route::GlossaryPage,
            Route::Wallet,
        ] {
            assert_eq!(from_ui(to_ui(r)), r);
        }
    }
}
