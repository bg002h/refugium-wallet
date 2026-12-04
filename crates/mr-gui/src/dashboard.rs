//! Dashboard wiring (plan U2, UI §7). OWNED BY THE DASHBOARD WORK, together with
//! `ui/dashboard/` and refugium-view's `dashboard` module.
//!
//! `install` runs once when the shell starts; `refresh` runs after every shell
//! state change (profile switch, navigation). This module converts
//! refugium-view's [`DashboardView`] into the Slint structs and forwards the
//! user's actions; it holds no rule (plan lane U).
//!
//! Stand-in data (plan U2's decided scope): the view is built from
//! `refugium_view::dashboard::fixtures` until plan A2 (setup model) and A4
//! (spending wallet, pending-broadcast record) exist. No address is handed out,
//! nothing is signed or broadcast: each such action only reports, in the
//! screen's notice line, which plan builds it.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::app::AppView;
use refugium_view::dashboard::{
    BalanceCard, BannerAction, BannerItem, DashboardView, EpochStatus, EpochView, PlateView,
    SetupView, SignerView, TagIcon, Tone, edge, fixtures, texts,
};
use refugium_view::route::Route;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::screenshot::{NARROW, Shot, WIDE};
use crate::shell::{self, SharedView};
use crate::ui::{
    AppWindow, BalanceItem, BannerLine, DashIcon, DashTexts, DashTone, DashboardBridge, EdgeInfo,
    EpochItem, EpochTag, PlateItem, ReceiveItem, SetupItem, SignerItem, SpendingItem,
};

/// The open profile's dashboard, worded.
///
/// TODO(plan A2, A4, A1): build `DashboardData` from A2's setup model, A4's
/// spending wallet and pending-broadcast record and A1's tip instead of the
/// stand-in fixtures.
pub fn view_for(view: &AppView) -> Option<DashboardView> {
    let p = view.active_profile()?;
    Some(DashboardView::build(&fixtures::for_profile(p)))
}

fn set_notice(app: &AppWindow, text: &str) {
    app.global::<DashboardBridge>().set_notice(text.into());
}

/// Wire the dashboard's callbacks.
pub fn install(app: &AppWindow, view: &SharedView) {
    let bridge = app.global::<DashboardBridge>();

    // Edge indicators (Brian 2026-12-04): the model's columns and the visible range in,
    // refugium-view's words out; nothing is held here.
    bridge.on_horizon_edges(|epochs, first, last| {
        let cols: Vec<edge::Column> = epochs
            .iter()
            .map(|e| edge::Column {
                title: e.title.to_string(),
                warn: e.warn.then(|| edge::Warn {
                    left: i64::from(e.warn_left),
                    text: e.warn_text.to_string(),
                }),
            })
            .collect();
        let index = |e: &Option<edge::Edge>| {
            e.as_ref()
                .map_or(-1, |e| i32::try_from(e.index).unwrap_or(-1))
        };
        let text = |e: &Option<edge::Edge>| e.as_ref().map_or(String::new(), |e| e.text.clone());
        let (l, r) = edge::edges(
            &cols,
            usize::try_from(first).unwrap_or(0),
            usize::try_from(last).unwrap_or(0),
        );
        EdgeInfo {
            left_text: text(&l).into(),
            left_index: index(&l),
            right_text: text(&r).into(),
            right_index: index(&r),
        }
    });

    let (v, w) = (view.clone(), app.as_weak());
    bridge.on_plan_move(move |_setup| {
        // TODO(plan U5, M0g): open the Recovery manual page of this setup's
        // move procedure (mr1 §7a) with the library's commands filled in.
        let ok = v.borrow_mut().navigate(Route::RecoveryManual).is_ok();
        if let (true, Some(app)) = (ok, w.upgrade()) {
            shell::refresh(&app, &v.borrow());
        }
    });

    let (v, w) = (view.clone(), app.as_weak());
    bridge.on_banner_action(move |i| {
        let action = view_for(&v.borrow())
            .and_then(|d| {
                usize::try_from(i)
                    .ok()
                    .and_then(|i| d.banner.get(i).cloned())
            })
            .map(|b| b.action);
        let Some(app) = w.upgrade() else { return };
        match action {
            Some(BannerAction::PlanMove(s)) => {
                let s = i32::try_from(s).unwrap_or(0);
                app.global::<DashboardBridge>().invoke_plan_move(s);
            }
            Some(BannerAction::StandIn) => {
                set_notice(&app, "Stand-in: this action arrives with plan A2.")
            }
            Some(BannerAction::None) | None => {}
        }
    });

    let (v, w) = (view.clone(), app.as_weak());
    bridge.on_receive_action(move |setup, action| {
        let label = view_for(&v.borrow()).and_then(|d| {
            let s = d.setups.get(usize::try_from(setup).ok()?)?;
            s.receive
                .actions
                .get(usize::try_from(action).ok()?)
                .cloned()
        });
        if let (Some(app), Some(label)) = (w.upgrade(), label) {
            // Stand-in: running the hand-out (`hand_out` with the setup's
            // recorded consents), "Show on signer" (A3b), "consent now", the
            // longest lead, "Register this member" (step 8) and the move (§8.2)
            // all need plan A2 and M0c, which are not built; the notice says so.
            set_notice(
                &app,
                &format!("Stand-in: \u{201c}{label}\u{201d} arrives with plans A2 and M0c."),
            );
        }
    });

    let (v, w) = (view.clone(), app.as_weak());
    bridge.on_plate_action(move |setup, plate| {
        let label = view_for(&v.borrow()).and_then(|d| {
            let s = d.setups.get(usize::try_from(setup).ok()?)?;
            Some(s.plates.get(usize::try_from(plate).ok()?)?.action.clone())
        });
        if let (Some(app), Some(label)) = (w.upgrade(), label) {
            // TODO(plan A2, A9, S6): a typed re-check of the card or mk1 plates;
            // an ms1 plate's check is a sitting's (UI §4.6.6).
            set_notice(
                &app,
                &format!("Stand-in: \u{201c}{label}\u{201d} arrives with plans A2 and A9."),
            );
        }
    });

    let w = app.as_weak();
    bridge.on_spending_receive(move || {
        if let Some(app) = w.upgrade() {
            // TODO(plan A2, A4): a fresh BIP 86 index, its expected-amount
            // warning against the ceiling, and the clipboard rule.
            set_notice(
                &app,
                "Stand-in: Receive to the spending wallet arrives with plan A4.",
            );
        }
    });

    let w = app.as_weak();
    bridge.on_spending_send(move || {
        if let Some(app) = w.upgrade() {
            // TODO(plan A4): the send (RBF, fee bump, fresh change) and the
            // pending-broadcast record. Nothing is signed or sent here.
            set_notice(
                &app,
                "Stand-in: sending arrives with plan A4; nothing is signed or sent.",
            );
        }
    });
}

/// Push the dashboard's model after a shell state change.
pub fn refresh(app: &AppWindow, view: &AppView) {
    let bridge = app.global::<DashboardBridge>();
    let unit = view.active_profile().map_or("BTC", |p| p.network().unit());
    bridge.set_unit(unit.into());
    bridge.set_texts(DashTexts {
        send_check: texts::SEND_CHECK.into(),
        send_limit: texts::SEND_LIMIT.into(),
        lost_or_compromised: texts::LOST_OR_COMPROMISED.into(),
        plan_the_move: texts::PLAN_THE_MOVE.into(),
        spending_wallet: texts::SPENDING_WALLET.into(),
        spending_receive: texts::SPENDING_RECEIVE_BUTTON.into(),
        spending_send: texts::SPENDING_SEND_BUTTON.into(),
    });

    // A new profile starts on its first setup and that setup's initial column.
    let key = SharedString::from(
        view.active_index()
            .map(|i| i.to_string())
            .unwrap_or_default(),
    );
    let changed = bridge.get_profile_key() != key;
    bridge.set_profile_key(key);

    let Some(d) = view_for(view) else {
        return;
    };
    bridge.set_kicker(d.kicker.as_str().into());
    bridge.set_heading(d.heading.as_str().into());
    bridge.set_next_start(d.next_start.as_str().into());
    bridge.set_empty_text(d.empty_text.as_str().into());
    bridge.set_dates_note(d.dates_note.as_str().into());
    bridge.set_banner(model(d.banner.iter().map(banner_line)));
    bridge.set_balances(model(d.balances.iter().map(balance_item)));
    // Four to a row on a wide window (D-1); the narrow layout stacks `balances`.
    bridge.set_balance_rows(model(d.balances.chunks(4).map(|row| {
        crate::ui::BalanceRow {
            items: model(row.iter().map(balance_item)),
        }
    })));
    bridge.set_setups(model(d.setups.iter().map(setup_item)));
    bridge.set_spending(SpendingItem {
        receive_text: d.spending.receive_text.as_str().into(),
        receive_open: d.spending.receive_open,
        send_offered: d.spending.send_offered,
        lookup_text: d.spending.lookup_text.as_str().into(),
    });
    if changed {
        bridge.set_notice(SharedString::new());
        bridge.set_selected_setup(0);
        let first = d.setups.first().map_or(0, |s| s.initial_epoch);
        bridge.set_selected_epoch(i32::try_from(first).unwrap_or(0));
    }
}

fn model<T: Clone + 'static>(items: impl Iterator<Item = T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(items.collect::<Vec<T>>()))
}

fn strings<'a>(items: impl Iterator<Item = &'a String>) -> ModelRc<SharedString> {
    model(items.map(|s| SharedString::from(s.as_str())))
}

fn tone(t: Tone) -> DashTone {
    match t {
        Tone::Neutral => DashTone::Neutral,
        Tone::Ice => DashTone::Ice,
        Tone::Amber => DashTone::Amber,
        Tone::Heir => DashTone::Heir,
    }
}

fn icon(i: TagIcon) -> DashIcon {
    match i {
        TagIcon::None => DashIcon::None,
        TagIcon::Check => DashIcon::Check,
        TagIcon::Clock => DashIcon::Clock,
        TagIcon::Arrow => DashIcon::Arrow,
        TagIcon::Warning => DashIcon::Warning,
    }
}

fn tag(s: Option<EpochStatus>) -> EpochTag {
    match s {
        None => EpochTag::Unknown,
        Some(EpochStatus::Empty) => EpochTag::Empty,
        Some(EpochStatus::Funded) => EpochTag::Funded,
        Some(EpochStatus::RefreshSoon) => EpochTag::RefreshSoon,
        Some(EpochStatus::MoveSoon) => EpochTag::MoveSoon,
        Some(EpochStatus::Open) => EpochTag::Open,
    }
}

fn banner_line(b: &BannerItem) -> BannerLine {
    BannerLine {
        text: b.text.as_str().into(),
        action_label: b.action_label.as_str().into(),
        icon: icon(b.icon),
    }
}

fn balance_item(b: &BalanceCard) -> BalanceItem {
    BalanceItem {
        caption: b.caption.as_str().into(),
        amount: b.amount.as_str().into(),
        unit: b.unit.as_str().into(),
        note: b.note.as_str().into(),
        tone: tone(b.tone),
    }
}

fn epoch_item(e: &EpochView) -> EpochItem {
    EpochItem {
        title: e.title.as_str().into(),
        numeral: e.numeral.as_str().into(),
        name: e.name.as_str().into(),
        origin: e.origin,
        a11y: e.a11y.as_str().into(),
        tag: tag(e.status),
        tag_label: e.status.map_or("", EpochStatus::label).into(),
        icon: icon(e.status.map_or(TagIcon::None, EpochStatus::icon)),
        hatched: e.status.is_some_and(EpochStatus::hatched),
        amount: e.amount.as_str().into(),
        date: e.date.as_str().into(),
        height: e.height.as_str().into(),
        earlier: strings(e.earlier.iter()),
        warn: e.warn.is_some(),
        warn_left: e
            .warn
            .as_ref()
            .map_or(0, |w| i32::try_from(w.left).unwrap_or(i32::MAX)),
        warn_text: e.warn.as_ref().map_or("", |w| w.text.as_str()).into(),
        bar: e.bar,
        paths: strings(e.paths.iter()),
        plan_move: e.plan_move,
    }
}

fn plate_item(p: &PlateView) -> PlateItem {
    PlateItem {
        name: p.name.as_str().into(),
        status: p.status.as_str().into(),
        tone: tone(p.tone),
        action: p.action.as_str().into(),
    }
}

fn signer_item(s: &SignerView) -> SignerItem {
    SignerItem {
        name: s.name.as_str().into(),
        status: s.status.as_str().into(),
        gap: s.gap,
    }
}

fn setup_item(s: &SetupView) -> SetupItem {
    SetupItem {
        name: s.name.as_str().into(),
        note: s.note.as_str().into(),
        lead: s.lead.as_str().into(),
        epochs: model(s.epochs.iter().map(epoch_item)),
        earlier_lines: i32::try_from(s.epochs.iter().map(|e| e.earlier.len()).max().unwrap_or(0))
            .unwrap_or(0),
        has_warn: s.epochs.iter().any(|e| e.warn.is_some()),
        initial_epoch: i32::try_from(s.initial_epoch).unwrap_or(0),
        plates: model(s.plates.iter().map(plate_item)),
        signers: model(s.signers.iter().map(signer_item)),
        signers_note: s.signers_note.as_str().into(),
        receive: ReceiveItem {
            ready: s.receive.ready,
            text: s.receive.text.as_str().into(),
            note: s.receive.note.as_str().into(),
            lines: strings(s.receive.lines.iter()),
            actions: strings(s.receive.actions.iter()),
            amber: s.receive.amber,
        },
    }
}

// ------------------------------------------------------------ screenshots --

/// Open the fixture profile at `index` on its Overview.
fn open(view: &SharedView, app: &AppWindow, index: usize) {
    let ok = view.borrow_mut().select_profile(index).is_ok();
    if ok {
        shell::refresh(app, &view.borrow());
    }
}

/// The dashboard's own screenshot states (addendum G-18), beside the shell's
/// `dashboard-overview-mainnet`. Indices are `refugium_view::fixtures::profiles`'s
/// order: mainnet, signet, testnet4, testnet3, regtest.
pub const SHOTS: &[Shot] = &[
    Shot {
        name: "dashboard-overview-mainnet-narrow",
        size: NARROW,
        set: |v, a| open(v, a, 0),
    },
    Shot {
        name: "dashboard-overview-mainnet-full",
        size: (1440, 2600),
        set: |v, a| open(v, a, 0),
    },
    // Brian 2026-12-04 (e): Epoch VIII is warned and scrolled out of a narrow strip; its edge indicator.
    Shot {
        name: "dashboard-overview-mainnet-full-narrow",
        size: (720, 3400),
        set: |v, a| open(v, a, 0),
    },
    Shot {
        name: "dashboard-overview-signet",
        size: WIDE,
        set: |v, a| open(v, a, 1),
    },
    Shot {
        name: "dashboard-overview-signet-full-narrow",
        size: (720, 3400),
        set: |v, a| open(v, a, 1),
    },
    Shot {
        name: "dashboard-overview-testnet4-full",
        size: (1440, 2600),
        set: |v, a| open(v, a, 2),
    },
    Shot {
        name: "dashboard-overview-testnet3-empty",
        size: WIDE,
        set: |v, a| open(v, a, 3),
    },
    Shot {
        name: "dashboard-overview-regtest-no-node",
        size: (1440, 2400),
        set: |v, a| open(v, a, 4),
    },
];
