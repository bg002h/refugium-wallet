//! The round's Balance, Receive and Send controller (plan lane D23, D23-6
//! and D23-7; UI §12.2, §12.3): binds refugium-view's [`BalanceModel`] to
//! `BalanceBridge` and its [`SendModel`] to `SendBridge`. Every rule and
//! text is the models'; this module converts and forwards. A Balance read
//! runs on a worker thread ([`worker::spawn_blocking`]); a Receive read and
//! a Build each on an mr worker thread with `STACK_BYTES` of stack
//! ([`worker::mr_call`]: each calls `api::address`), each a job of the
//! session's node, its result coming back on the UI thread. A read runs only
//! when its screen opens or the holder presses Refresh, and a Build only
//! when the holder presses "Build PSBT" (ruling S1): this module has no
//! timer. "Copy" goes through the round fields' clipboard
//! (`RoundBridge.copy-excluded`), whose 60-second clear is in
//! [`crate::round_timers`]. Send's save dialog is PMD-4's in-app dialog, with
//! D23-3 STOP 7's words.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use chrono::Timelike;
use refugium_node::node::{Node, SystemClock};
use refugium_view::action::{
    self as action_model, ActionDone, ActionKind, ActionModel, ActionView, Back,
};
use refugium_view::balance::choice::{choosable, needs_tick, receive_kind};
use refugium_view::balance::{
    self, AddressApi, BalanceModel, ClockTime, ReadCall, ReadDone, RealAddressApi, ReceiveCall,
    ReceiveDone, ReceiveStart,
};
use refugium_view::create::walk::RcvCondition;
use refugium_view::create::{self, SaveResult};
use refugium_view::dashboard::format::{Dating, Tip, epoch_title, when};
use refugium_view::epoch::Kind;
use refugium_view::mr_panel::{LegendContext, Panel};
use refugium_view::saveload::file::{self, StdOps};
use refugium_view::send::{self as send_model, BuildCall, BuildDone, SendModel, SendView};
use refugium_view::wallet::{
    ChoiceInput, PickerRow, PickerRowKind, ReceiveEntry, choice_text, wallet_descriptor,
};
use slint::{ComponentHandle, Model as _, ModelRc, SharedString, VecModel};

use crate::clock::MonotonicClock;
use crate::node_screen::NodeHandle;
use crate::restore_round::RestoreHandle;
use crate::round_fields::panel_view;
use crate::ui::{
    ActionBridge, AppWindow, BalanceBridge, PanelView, RoundBridge, SdFrom, SdSigner, SendBridge,
};
use crate::{diag, worker};

mod policy;

struct Ctl {
    model: BalanceModel,
    node: NodeHandle,
    restore: RestoreHandle,
    api: Arc<dyn AddressApi>,
    clock: Rc<dyn MonotonicClock>,
    read_tx: Sender<ReadDone>,
    read_rx: Receiver<ReadDone>,
    recv_tx: Sender<ReceiveDone>,
    recv_rx: Receiver<ReceiveDone>,
    /// The panel last drawn, so a refresh redraws it only when it changed.
    drawn: Option<Panel>,
    send: SendModel,
    build_tx: Sender<BuildDone>,
    build_rx: Receiver<BuildDone>,
    /// The home directory Send's save dialog starts in (PMD-4).
    home: PathBuf,
    save_open: bool,
    ask_replace: bool,
    /// The path the replace question named: "Replace" writes only it.
    asked: Option<String>,
    save_message: String,
    /// Send's change-step panel last drawn.
    send_drawn: Option<Panel>,
    /// Refresh the wait / Move forward, step 1 (SP-11).
    action: ActionModel,
    act_tx: Sender<ActionDone>,
    act_rx: Receiver<ActionDone>,
    /// Step 2's save dialog (PMD-4), apart from Send's.
    act_save_open: bool,
    act_ask_replace: bool,
    act_asked: Option<String>,
    act_save_message: String,
    /// The panel step 1 or step 2 last drew.
    act_drawn: Option<Panel>,
    /// W2-V-07: the warnings of the open file's saved minted items for a card (§W2-10
    /// "Receive"); display only.
    warns: Warns,
    /// The limit on Receive (spec 3.3.8, D8, D9): a card's strings and a refuge to what limits
    /// the refuge's hand-out to its first address; none when nothing does.
    limits: Limits,
    /// E18 and E17: the kit page line for a card, and whether it holds Receive off.
    gate: Gate,
    /// The note of the Receive read started last while its limit held; shown beside its address.
    recv_note: Option<refugium_view::create::walk::ReceiveNote>,
    /// The wallet whose opening with Receive pressed already started its hand-out (SP-9).
    auto_done: Option<(usize, u64)>,
    recv_expanded: Vec<usize>,
    picker_rows: Rc<VecModel<crate::ui::PickerItem>>,
    recv_compared: std::collections::BTreeSet<(usize, u64)>,
    recv_stamp: Option<refugium_view::restore::WatchStamp>,
    tick_for: Option<(usize, u64, Kind)>,
    /// The wallet page's policy card.
    policy: policy::PolicyCtl,
}

#[cfg(debug_assertions)]
thread_local! {
    static TEST_API: RefCell<Option<Arc<dyn AddressApi>>> = const { RefCell::new(None) };
}

/// Tests only (debug builds): the address API the next window installed on this thread uses in
/// place of the real one; `None` restores the real one.
#[cfg(debug_assertions)]
pub fn set_test_api(api: Option<Arc<dyn AddressApi>>) {
    TEST_API.with(|t| *t.borrow_mut() = api);
}

/// The address API a window uses: the real one, or (debug builds) the test's.
pub(crate) fn api_in_use() -> Arc<dyn AddressApi> {
    #[cfg(debug_assertions)]
    if let Some(a) = TEST_API.with(|t| t.borrow().clone()) {
        return a;
    }
    Arc::new(RealAddressApi)
}

/// The Receive warnings hook: a card's strings to W2-V-07's lines.
pub type Warns = Rc<dyn Fn(&[String]) -> Vec<String>>;

/// The Receive limit hook (spec 3.3.8): a card's strings and a refuge to what limits Receive
/// to the refuge's first address (its note), none once the walk lifts the limit.
pub type Limits =
    Rc<dyn Fn(&[String], usize, u64) -> Option<refugium_view::create::walk::ReceiveNote>>;

/// How a kit requirement affects Receive, independently of its translated text.
pub enum KitGate {
    /// E17 reminder. Receive is available.
    Reminder(String),
    /// E18. Only the active Create session has a Kits destination.
    Blocked { line: String, offers_kits: bool },
}

impl KitGate {
    pub(crate) fn from_requirement((blocked, line): (bool, String), offers_kits: bool) -> Self {
        if blocked {
            Self::Blocked { line, offers_kits }
        } else {
            Self::Reminder(line)
        }
    }

    pub(crate) fn requirement(self) -> (bool, String) {
        match self {
            Self::Blocked { line, .. } => (true, line),
            Self::Reminder(line) => (false, line),
        }
    }
}

/// The kit page hook (E18, E17).
pub type Gate = Rc<dyn Fn(&[String]) -> Option<KitGate>>;

type Shared = Rc<RefCell<Ctl>>;

/// This computer's local time, for the read line ("Read from Bitcoin Core
/// at <hh:mm>, …").
fn local_time() -> ClockTime {
    let now = chrono::Local::now();
    ClockTime {
        hour: u8::try_from(now.hour()).unwrap_or(0),
        minute: u8::try_from(now.minute()).unwrap_or(0),
    }
}

/// Install Balance and Receive on the window, over the session's node and
/// the round's Restore; the elapsed-time display under their texts reads
/// `clock`. Makes no call.
pub fn install(
    app: &AppWindow,
    node: NodeHandle,
    restore: RestoreHandle,
    clock: Rc<dyn MonotonicClock>,
    warns: Warns,
    limits: Limits,
    gate: Gate,
) {
    let (read_tx, read_rx) = channel();
    let (recv_tx, recv_rx) = channel();
    let (build_tx, build_rx) = channel();
    let (act_tx, act_rx) = channel();
    let ctl: Shared = Rc::new(RefCell::new(Ctl {
        model: BalanceModel::new(),
        node: node.clone(),
        restore: restore.clone(),
        api: api_in_use(),
        clock,
        read_tx,
        read_rx,
        recv_tx,
        recv_rx,
        drawn: None,
        send: SendModel::new(),
        build_tx,
        build_rx,
        home: std::env::home_dir().unwrap_or_default(),
        save_open: false,
        ask_replace: false,
        asked: None,
        save_message: String::new(),
        send_drawn: None,
        action: ActionModel::new(),
        act_tx,
        act_rx,
        act_save_open: false,
        act_ask_replace: false,
        act_asked: None,
        act_save_message: String::new(),
        act_drawn: None,
        warns,
        limits,
        gate,
        recv_note: None,
        auto_done: None,
        recv_expanded: Vec::new(),
        picker_rows: Rc::new(VecModel::default()),
        recv_compared: Default::default(),
        recv_stamp: None,
        tick_for: None,
        policy: policy::PolicyCtl::new(),
    }));
    let b = app.global::<BalanceBridge>();
    b.set_picker_rows(ModelRc::from(ctl.borrow().picker_rows.clone()));
    b.set_recv_compared_label(refugium_view::create::texts::COMPARED_ON_THE_DEVICES.into());
    b.set_recv_remake(refugium_view::wallet::texts::REMAKE_PAGES_AFTER_MONEY.into());
    let c = ctl.clone();
    b.on_wallet_left(move || {
        let mut ctl = c.borrow_mut();
        ctl.model.keep_receive_for(None);
        ctl.auto_done = None;
        ctl.tick_for = None;
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_recv_tick_toggled(move || {
        let Some(app) = w.upgrade() else { return };
        {
            let mut ctl = c.borrow_mut();
            let Some(at) = ctl.tick_for else { return };
            if shown_wallet(&app) != Some((at.0, at.1)) {
                return;
            }
            let tick = ctl.model.receive_ack() != Some(at);
            ctl.model.set_receive_ack(tick.then_some(at));
        }
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_recv_compared_toggled(move || {
        let Some(app) = w.upgrade() else { return };
        let Some(at) = shown_wallet(&app) else { return };
        {
            let mut ctl = c.borrow_mut();
            if !app.global::<BalanceBridge>().get_recv_compared_shown()
                || !ctl
                    .recv_note
                    .as_ref()
                    .is_some_and(|n| n.condition == RcvCondition::OtherWallet)
            {
                return;
            }
            if !ctl.recv_compared.remove(&at) {
                ctl.recv_compared.insert(at);
            }
        }
        refresh(&app, &c);
    });
    b.set_balance_title(balance::DASHBOARD_TITLE.into());
    b.set_header_receive_needs(balance::RECEIVE_NEEDS_TEXT.into());
    b.set_receive_label(balance::RECEIVE_LABEL.into());
    b.set_receive_here_heading(balance::RECEIVE_HERE_HEADING.into());
    b.set_empty_box_text(balance::EMPTY_BOX_TEXT.into());
    b.set_refresh_label(balance::RECHECK_LABEL.into());
    b.set_copy_label(balance::COPY_LABEL.into());
    b.set_confirmed_label(balance::CONFIRMED_LABEL.into());
    b.set_unconfirmed_label(balance::UNCONFIRMED_LABEL.into());
    install_send(app, &ctl);
    install_action(app, &ctl);
    policy::install(app, &ctl);
    let weak = Rc::downgrade(&ctl);
    restore.set_device_saver(Rc::new(move |app, name, bytes, done| {
        if let Some(c) = weak.upgrade() {
            policy::open_device_save(app, &c, name, bytes, done);
        }
    }));

    let read = |c: Shared, w: slint::Weak<AppWindow>| {
        move || {
            if let Some(app) = w.upgrade() {
                // The explainer no longer opens by itself here: the intro shows once, on Start
                // (walk intro, Brian 2026-11-22); this dashboard has only its button.
                start_read(&app, &c);
            }
        }
    };
    let w = app.as_weak();
    let saved_wallet = restore.clone();
    b.on_enter_restore(move || {
        // T-EN-02: Restore at step 5 with the item's inputs (SP-4).
        if let Some(app) = w.upgrade() {
            if saved_wallet.open_saved_wallet(&app) {
                return;
            }
            app.global::<crate::ui::RestoreBridge>().invoke_open_step(5);
            app.global::<crate::ui::ShellBridge>()
                .invoke_navigate(crate::ui::Route::Restore);
        }
    });
    b.on_opened(read(ctl.clone(), app.as_weak()));
    // Recheck balance (SP-7): on a wallet screen that shows an address, the Balance read is
    // followed by the Receive read for the same wallet (one press, two jobs).
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_refresh(move || {
        let Some(app) = w.upgrade() else { return };
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let shown = shown_wallet(&app);
            let chain = ctl
                .restore
                .with_model(|r| ctl.node.with_ref(|n| ctl.model.chain_wallet(r, n)))
                .filter(|w| Some(*w) == shown);
            ctl.model.set_chain(chain);
        }
        start_read(&app, &c);
    });
    // T-RH-02, the Receive button (G2-W5: no "Show the next address" button): a Receive read for the wallet shown.
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_show_address(move || {
        let Some(app) = w.upgrade() else { return };
        if let Some((k, e)) = shown_wallet(&app) {
            let refuge = app
                .global::<crate::ui::ShellBridge>()
                .get_wallet_title()
                .to_string();
            let on = {
                let ctl = c.borrow();
                ctl.restore.with_model(|r| {
                    // E18: no address while the kit gate holds, whatever the wallet card says.
                    if matches!((ctl.gate)(&r.card_values()), Some(KitGate::Blocked { .. })) {
                        return false;
                    }
                    ctl.node.with_ref(|n| {
                        ctl.model
                            .wallet_actions(r, n, k, e, &refuge)
                            .controls
                            .first()
                            .is_some_and(|c| c.enabled)
                    })
                })
            };
            if on {
                start_receive_wallet(&app, &c, k, e, ReceiveStart::ShowNext);
            }
        }
    });
    // Rewalk 1 (W-RCV-1): the "Kits" button beside a Receive that E18 holds off.
    let w = app.as_weak();
    b.on_open_kits(move || {
        let Some(app) = w.upgrade() else { return };
        app.global::<crate::ui::ShellBridge>()
            .invoke_navigate(crate::ui::Route::CreateSetup);
        app.global::<crate::ui::CreateBridge>().invoke_kits_show();
    });
    // The header's Receive (SP-9): the picker, or wallet (0, d(0)) with Receive pressed.
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_header_receive(move || {
        let Some(app) = w.upgrade() else { return };
        c.borrow_mut().recv_expanded.clear();
        refresh(&app, &c);
        match receive_entry(&c) {
            ReceiveEntry::Open { k, e, refuge } => open_with_receive(&app, k, e, &refuge),
            ReceiveEntry::Pick(_) => {
                let b = app.global::<BalanceBridge>();
                b.set_picker_focus(b.get_picker_first());
                b.set_picker_open(true);
            }
            ReceiveEntry::Off(_) => {}
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_picker_choose(move |i| {
        let Some(app) = w.upgrade() else { return };
        let ReceiveEntry::Pick(p) = receive_entry(&c) else {
            return;
        };
        let Ok(index) = usize::try_from(i) else {
            return;
        };
        let Some(row) = p.rows.get(index) else {
            return;
        };
        // A queued press must still match the row the holder saw.
        let bridge = app.global::<BalanceBridge>();
        if !bridge.get_picker_open()
            || bridge.get_picker_rows().row_data(index)
                != Some(picker_item(row, &c.borrow().recv_expanded))
        {
            return;
        }
        if row.kind == PickerRowKind::Toggle {
            {
                let mut ctl = c.borrow_mut();
                if ctl.recv_expanded.contains(&row.k) {
                    ctl.recv_expanded.retain(|k| *k != row.k);
                } else {
                    ctl.recv_expanded.push(row.k);
                }
            }
            refresh(&app, &c);
            app.global::<BalanceBridge>().set_picker_focus(i);
        } else if row.enabled {
            app.global::<BalanceBridge>().set_picker_open(false);
            open_with_receive(&app, row.k, row.e, &row.refuge);
        }
    });
    let w = app.as_weak();
    b.on_copy(move || {
        let Some(app) = w.upgrade() else { return };
        // The model retains an address across untick/retick. Only the
        // currently visible value can be copied.
        let address = app.global::<BalanceBridge>().get_address();
        if shown_wallet(&app).is_some() && !address.is_empty() {
            app.global::<RoundBridge>().invoke_copy_excluded(address);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_read_ended(move || {
        if let Some(app) = w.upgrade() {
            read_ended(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_receive_ended(move || {
        if let Some(app) = w.upgrade() {
            receive_ended(&app, &c);
        }
    });

    // A change of the node (a job begun or ended, a Connect) or of Restore
    // (a run's progress, its end, an input change) redraws both screens.
    let (c, w) = (ctl.clone(), app.as_weak());
    node.on_change(Rc::new(move || redraw(&w, &c)));
    let (c, w) = (ctl.clone(), app.as_weak());
    restore.on_change(Rc::new(move || redraw(&w, &c)));
    refresh(app, &ctl);
}

/// What the header's Receive does now (SP-9).
fn receive_entry(c: &Shared) -> ReceiveEntry {
    let ctl = c.borrow();
    ctl.restore.with_model(|r| {
        // E18: off until one kit page is made and checked, whatever the read says.
        if let Some(KitGate::Blocked { line, .. }) = (ctl.gate)(&r.card_values()) {
            return ReceiveEntry::Off(line);
        }
        ctl.node
            .with_ref(|n| ctl.model.receive_entry(r, n, &ctl.recv_expanded))
    })
}

/// Open wallet (k, e) of `refuge` with Receive pressed (the shell's entry).
fn open_with_receive(app: &AppWindow, k: usize, e: u64, refuge: &str) {
    let (Ok(k), Ok(e)) = (i32::try_from(k), i32::try_from(e)) else {
        return;
    };
    app.global::<crate::ui::ShellBridge>()
        .invoke_open_wallet_receive(k, e, refuge.into());
}

/// Refresh the wait and Move forward, step 1 (SP-11): the texts, and what its buttons and
/// fields do.
fn install_action(app: &AppWindow, ctl: &Shared) {
    let a = app.global::<ActionBridge>();
    a.set_fee_label(send_model::FEE_LABEL.into());
    a.set_stepper(action_model::STEPPER.into());
    a.set_stepper2(action_model::STEPPER_2.into());
    a.set_cancel_label(action_model::CANCEL_LABEL.into());
    a.set_continue_label(action_model::CONTINUE_LABEL.into());
    a.set_details_heading(action_model::picture::DETAILS_HEADING.into());
    // The wallet's Refresh the wait (0) and Move forward (1) open step 1 on the wallet shown.
    let (c, w) = (ctl.clone(), app.as_weak());
    app.global::<BalanceBridge>().on_action_opened(move |i| {
        if let Some(app) = w.upgrade()
            && let Some((k, e)) = shown_wallet(&app)
        {
            let kind = if i == 0 {
                ActionKind::Refresh
            } else {
                ActionKind::Move
            };
            c.borrow_mut().action.open(kind, k, e);
        }
        redraw(&w, &c);
    });
    // S-8: the move-in of variant s opens step 1 on the wallet shown.
    let (c, w) = (ctl.clone(), app.as_weak());
    app.global::<BalanceBridge>()
        .on_variant_move_in(move |slot| {
            // Slot 0 is no variant: step 1 opens empty, never the action opened before.
            let slot = u64::try_from(slot).unwrap_or(0);
            if let Some(app) = w.upgrade()
                && let Some((k, e)) = shown_wallet(&app)
            {
                c.borrow_mut()
                    .action
                    .open(ActionKind::MoveIn { slot }, k, e);
            }
            redraw(&w, &c);
        });
    // T-AC-20: Move forward's step 1 for the wallet step 1 shows.
    let (c, w) = (ctl.clone(), app.as_weak());
    a.on_move_instead(move || {
        {
            let mut ctl = c.borrow_mut();
            let (k, e) = ctl.action.wallet();
            ctl.action.open(ActionKind::Move, k, e);
        }
        if let Some(app) = w.upgrade() {
            app.global::<crate::ui::ShellBridge>()
                .invoke_navigate(crate::ui::Route::RoundMoveForward);
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    a.on_fee_edited(move |t| {
        c.borrow_mut().action.edit_fee(&t);
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    a.on_sentence_edited(move |t| {
        c.borrow_mut().action.edit_sentence(&t);
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    a.on_fold_toggled(move || {
        let Some(app) = w.upgrade() else { return };
        let on = !app.global::<ActionBridge>().get_fold_open();
        c.borrow_mut().action.set_fold(on);
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    a.on_tick_toggled(move || {
        let Some(app) = w.upgrade() else { return };
        let on = !app.global::<ActionBridge>().get_ticked();
        c.borrow_mut().action.set_tick(on);
        refresh(&app, &c);
    });
    a.set_save_field_label(create::SAVE_FIELD_LABEL.into());
    // Continue: the Build job (E2).
    let (c, w) = (ctl.clone(), app.as_weak());
    a.on_continue_pressed(move || {
        if let Some(app) = w.upgrade() {
            start_continue(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    a.on_continue_ended(move || {
        if let Some(app) = w.upgrade() {
            continue_ended(&app, &c);
        }
    });
    // Esc, and step 2's back button: before a save step 1 (the PSBT dropped), else the wallet.
    let (c, w) = (ctl.clone(), app.as_weak());
    a.on_escaped(move || {
        if let Some(app) = w.upgrade() {
            action_back(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    a.on_back_pressed(move || {
        if let Some(app) = w.upgrade() {
            action_back(&app, &c);
        }
    });
    // The save dialog.
    let (c, w) = (ctl.clone(), app.as_weak());
    a.on_open_save(move || {
        let Some(app) = w.upgrade() else { return };
        {
            let mut ctl = c.borrow_mut();
            if ctl.action.psbt().is_none() {
                return;
            }
            let path = ctl.action.save_dialog_path(&ctl.home);
            ctl.act_save_open = true;
            ctl.act_ask_replace = false;
            ctl.act_save_message.clear();
            app.global::<ActionBridge>()
                .set_save_path(path.display().to_string().into());
        }
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    a.on_save(move || {
        if let Some(app) = w.upgrade() {
            action_save(&app, &c, false);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    a.on_replace(move || {
        if let Some(app) = w.upgrade() {
            action_save(&app, &c, true);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    a.on_cancel_save(move || {
        {
            let mut ctl = c.borrow_mut();
            if ctl.act_ask_replace {
                ctl.act_ask_replace = false;
            } else {
                ctl.act_save_open = false;
            }
            ctl.act_save_message.clear();
        }
        redraw(&w, &c);
    });
}

/// Esc and step 2's back button (T-AC-31, T-AC-32).
fn action_back(app: &AppWindow, c: &Shared) {
    let back = {
        let mut ctl = c.borrow_mut();
        ctl.act_save_open = false;
        ctl.action.at_step2().then(|| ctl.action.back())
    };
    match back {
        Some(Back::Step1) => refresh(app, c),
        Some(Back::Wallet) | None => app.global::<crate::ui::ShellBridge>().invoke_close_page(),
    }
}

/// "Continue": the Build job when its gate is on.
fn start_continue(app: &AppWindow, c: &Shared) {
    let begun = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let (model, action, node) = (&ctl.model, &mut ctl.action, &ctl.node);
        ctl.restore
            .with_model(|r| node.with(|n, _| action.begin_continue(model, r, n)))
    };
    let call = match begun {
        Ok(call) => call,
        Err(g) => {
            diag!("Continue not started: {:?}", g.reason);
            refresh(app, c);
            return;
        }
    };
    let (node, tx, api) = {
        let ctl = c.borrow();
        (ctl.node.clone(), ctl.act_tx.clone(), ctl.api.clone())
    };
    let mut core = node.with(|_, make| make(call.values()));
    let slot = Arc::new(Mutex::new(Some(call)));
    let theirs = slot.clone();
    let started = worker::mr_call(
        app,
        move || {
            let call = theirs.lock().ok()?.take()?;
            Some(action_model::run_continue(
                call,
                core.as_mut(),
                &SystemClock,
                api.as_ref(),
            ))
        },
        move |app: &AppWindow, done: Option<ActionDone>| {
            if let Some(done) = done {
                let _ = tx.send(done);
            }
            app.global::<ActionBridge>().invoke_continue_ended();
        },
    );
    if let Err(e) = started {
        diag!("Continue not started: {e:?}");
        let left = slot.lock().ok().and_then(|mut s| s.take());
        if let Some(call) = left {
            node.with(|n, _| call.abandon(n));
        }
    }
    node.changed();
    refresh(app, c);
}

/// A Continue's result arrived: step 2, step 1 with its text, or the wallet when the action is off.
fn continue_ended(app: &AppWindow, c: &Shared) {
    let (node, left) = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        while let Ok(done) = ctl.act_rx.try_recv() {
            let (model, action, node) = (&mut ctl.model, &mut ctl.action, &ctl.node);
            ctl.restore
                .with_model(|r| node.with(|n, _| action.finish_continue(model, r, n, done)));
        }
        (ctl.node.clone(), ctl.action.left())
    };
    node.changed();
    refresh(app, c);
    if left {
        app.global::<crate::ui::ShellBridge>().invoke_close_page();
    }
}

/// The save dialog's "Save", or the replace question's "Replace" (step 2).
fn action_save(app: &AppWindow, c: &Shared, replace: bool) {
    let path = app.global::<ActionBridge>().get_save_path().to_string();
    {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let replace = replace && ctl.act_asked.as_deref() == Some(path.as_str());
        ctl.act_asked = None;
        let result = if let Some(t) = file::export_refusal(&StdOps, Path::new(&path)) {
            SaveResult::Failed(t)
        } else {
            ctl.action.save(Path::new(&path), replace)
        };
        match result {
            SaveResult::Saved | SaveResult::NothingToSave | SaveResult::Waits => {
                ctl.act_save_open = false;
                ctl.act_ask_replace = false;
                ctl.act_save_message.clear();
            }
            SaveResult::AskReplace => {
                ctl.act_ask_replace = true;
                ctl.act_asked = Some(path.clone());
                ctl.act_save_message.clear();
            }
            SaveResult::Failed(t) => {
                ctl.act_ask_replace = false;
                ctl.act_save_message = t;
            }
        }
    }
    refresh(app, c);
}

/// Push step 1's or step 2's view into `ActionBridge`.
fn refresh_action(app: &AppWindow, v: Option<&ActionView>, drawn: &mut Option<Panel>) {
    let a = app.global::<ActionBridge>();
    a.set_has_view(v.is_some());
    let Some(v) = v else { return };
    let s2 = v.step2.as_ref();
    a.set_has_step2(s2.is_some());
    a.set_review_source(s2.map_or("", |s| s.source.as_str()).into());
    a.set_review_destination(s2.map_or("", |s| s.destination.as_str()).into());
    a.set_review_inputs(s2.map_or("", |s| s.inputs_total.as_str()).into());
    a.set_review_output(s2.map_or("", |s| s.output_total.as_str()).into());
    a.set_review_fee(s2.map_or("", |s| s.network_fee.as_str()).into());
    a.set_step2_text(s2.map_or(String::new(), |s| s.lines.join("\n")).into());
    a.set_save_label(s2.map_or("", |s| s.save_label).into());
    a.set_step2_lead(s2.map_or("", |s| s.lead).into());
    a.set_step2_footer(s2.map_or("", |s| s.footer).into());
    a.set_step2_cancel_label(s2.map_or("", |s| s.cancel_label).into());
    a.set_save_heading(send_model::SAVE_HEADING.into());
    a.set_saved_text(block(s2.map_or(&[][..], |s| s.saved.as_slice())));
    a.set_back_label(s2.map_or("", |s| s.back.as_str()).into());
    a.set_changed(v.changed.unwrap_or_default().into());
    a.set_result(strings(&v.result));
    let shown = s2.map(|s| &s.panel).or(v.shown.as_ref());
    a.set_lead_lines(strings(if s2.is_none() {
        shown.map_or(&[][..], |x| x.lead())
    } else {
        &[]
    }));
    a.set_has_panel(shown.is_some());
    let panel = shown.map(|x| x.panel().clone());
    if *drawn != panel {
        a.set_panel(panel.as_ref().map_or_else(PanelView::default, |p| {
            panel_view(p, LegendContext::Restore)
        }));
        *drawn = panel;
    }
    set_picture(&a, v);
    a.set_title(v.title.into());
    a.set_lead(v.lead.as_str().into());
    a.set_unconfirmed(v.unconfirmed.clone().unwrap_or_default().into());
    let fee = v.fee.text.as_str();
    if a.get_fee().as_str() != fee {
        a.set_fee(fee.into());
    }
    a.set_fee_refusal(v.fee.refusal.clone().unwrap_or_default().into());
    a.set_box_heading(v.box_heading.into());
    match &v.fold {
        Some(f) => {
            let at = f.after.min(v.box_lines.len());
            a.set_box_lines(strings(&v.box_lines[..at]));
            a.set_box_lines_after(strings(&v.box_lines[at..]));
            let rows: Vec<crate::ui::DetailRowView> = f
                .rows
                .iter()
                .map(|(l, v)| crate::ui::DetailRowView {
                    label: l.as_str().into(),
                    value: v.as_str().into(),
                })
                .collect();
            a.set_fold_rows(ModelRc::new(VecModel::from(rows)));
            a.set_fold_open(f.open);
        }
        None => {
            a.set_box_lines(strings(&v.box_lines));
            a.set_box_lines_after(strings::<&str>(&[]));
            a.set_fold_rows(ModelRc::new(VecModel::from(Vec::new())));
            a.set_fold_open(false);
        }
    }
    a.set_has_fold(v.fold.is_some());
    a.set_fee_note(v.fee_note.clone().unwrap_or_default().into());
    a.set_continue_enabled(v.cont.enabled);
    a.set_continue_reason(v.cont.reason.clone().unwrap_or_default().into());
    let block = v.block.as_ref();
    a.set_has_block(block.is_some());
    a.set_block_heading(
        block
            .and_then(|b| b.heading.clone())
            .unwrap_or_default()
            .into(),
    );
    a.set_block_lines(strings(block.map_or(&[][..], |b| b.lines.as_slice())));
    a.set_move_button(
        block
            .and_then(|b| b.move_button.clone())
            .unwrap_or_default()
            .into(),
    );
    let sentence = block.and_then(|b| b.sentence.as_ref());
    a.set_has_sentence(sentence.is_some());
    a.set_sentence_label(sentence.map_or("", |s| s.label).into());
    a.set_sentence(sentence.map_or("", |s| s.sentence).into());
    a.set_sentence_hint(sentence.map_or("", |s| s.hint).into());
    let typed = sentence.map_or("", |s| s.text.as_str());
    if a.get_sentence_text().as_str() != typed {
        a.set_sentence_text(typed.into());
    }
    let tick = block.and_then(|b| b.tick.as_ref());
    a.set_has_tick(tick.is_some());
    a.set_tick_label(tick.map_or("", |t| t.label.as_str()).into());
    a.set_ticked(tick.is_some_and(|t| t.ticked));
}

/// The ring's two small centre lines from the model's "of 12 months left": "of 12 months" and "left"
/// (board SynthConfirm draws the centre as three lines with the number).
fn ring_lines(small: &str) -> (&str, &str) {
    small
        .rsplit_once(' ')
        .filter(|(_, last)| *last == "left")
        .map_or((small, ""), |(a, b)| (a, b))
}

/// The time line's dashed curve on a 600 x 12 box: a quadratic arc from the lower left to the lower
/// right with its crest near the top, drawn as short dashes (Slint paths have no dash style).
pub(crate) fn time_line_curve() -> String {
    const N: u32 = 70;
    let point = |t: f64| {
        let u = 1.0 - t;
        let x = 2.0 * u * t * 300.0 + t * t * 600.0;
        let y = u * u * 12.0 + 2.0 * u * t * -10.0 + t * t * 12.0;
        (x, y)
    };
    let mut d = String::new();
    for i in 0..N {
        let (a, b) = (
            f64::from(i) / f64::from(N),
            (f64::from(i) + 0.55) / f64::from(N),
        );
        let (ax, ay) = point(a);
        let (bx, by) = point(b);
        d.push_str(&format!("M {ax:.2} {ay:.2} L {bx:.2} {by:.2} "));
    }
    let (ex, ey) = point(1.0);
    d.push_str(&format!("M {:.2} {ey:.2} L {ex:.2} {ey:.2}", ex - 1.0));
    d
}

fn pic_tile(t: &action_model::picture::TileView) -> crate::ui::PicTile {
    let frac = t.arc.map(|m| f64::from(m) / 1000.0);
    crate::ui::PicTile {
        ring: t.ring,
        amber: t.amber,
        arc_path: frac
            .filter(|f| *f > 0.0 && *f < 0.9999)
            .map(crate::grid_round::arc_path)
            .unwrap_or_default()
            .into(),
        arc_full: frac.is_some_and(|f| f >= 0.9999),
        big: t.big.as_str().into(),
        small: ring_lines(&t.small).0.into(),
        left: ring_lines(&t.small).1.into(),
        shield: t.shield,
        dot: t.dot,
    }
}

/// The confirm step's picture and Details table.
fn set_picture(a: &ActionBridge<'_>, v: &ActionView) {
    let p = v.picture.as_ref();
    let transfer = p.and_then(|pic| pic.transfer.as_ref());
    a.set_transfer_inputs(transfer.map_or("", |(inputs, _)| inputs.as_str()).into());
    a.set_transfer_output(transfer.map_or("", |(_, output)| output.as_str()).into());
    a.set_has_picture(p.is_some());
    if let Some(p) = p {
        a.set_pic_before_head(p.before_head.as_str().into());
        a.set_pic_before(pic_tile(&p.before));
        a.set_pic_before_caption(p.before_caption.as_str().into());
        a.set_pic_into_head(p.into_head.into());
        a.set_pic_into_refuge(p.into_refuge.as_str().into());
        a.set_pic_into_epoch(p.into_epoch.as_str().into());
        a.set_pic_into_amount(p.into_amount.as_str().into());
        a.set_pic_after_head(p.after_head.as_str().into());
        a.set_pic_after(pic_tile(&p.after));
        a.set_pic_after_caption(p.after_caption.as_str().into());
        let t = p.time_line.as_ref();
        a.set_pic_now_ends(t.map_or("", |t| t.now_ends.as_str()).into());
        a.set_pic_will_end(t.map_or("", |t| t.will_end.as_str()).into());
        a.set_pic_curve_path(time_line_curve().into());
    }
    let rows: Vec<crate::ui::DetailRowView> = v
        .details
        .iter()
        .map(|r| crate::ui::DetailRowView {
            label: r.label.as_str().into(),
            value: r.value.as_str().into(),
        })
        .collect();
    a.set_details(ModelRc::new(VecModel::from(rows)));
}

/// Send's texts and actions (D23-7, §12.3).
fn install_send(app: &AppWindow, ctl: &Shared) {
    let s = app.global::<SendBridge>();
    s.set_title(send_model::SEND_LABEL.into());
    s.set_from_label(send_model::FROM_LABEL.into());
    s.set_pay_to_label(send_model::PAY_TO_LABEL.into());
    s.set_amount_label(send_model::AMOUNT_LABEL.into());
    s.set_fee_label(send_model::FEE_LABEL.into());
    s.set_build_label(send_model::BUILD_LABEL.into());
    s.set_save_label(send_model::SAVE_LABEL.into());
    s.set_amount_suffix(refugium_view::balance::amount::unit().into());
    s.set_fee_suffix("sat/vB".into());
    s.set_save_heading(send_model::SAVE_HEADING.into());
    s.set_save_field_label(create::SAVE_FIELD_LABEL.into());

    // Opening Send makes no call (MD24-10): it only redraws.
    s.set_lead_text(send_model::LEAD_TEXT.into());
    let (c, w) = (ctl.clone(), app.as_weak());
    app.global::<BalanceBridge>().on_send_opened(move || {
        // Wallet (k, e)'s Send binds From to that wallet (SP-10); the dashboard's own Send
        // button has no wallet.
        if let Some(app) = w.upgrade() {
            let wallet = shown_wallet(&app);
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let (model, send, node) = (&ctl.model, &mut ctl.send, &ctl.node);
            match wallet {
                Some((k, e)) => ctl
                    .restore
                    .with_model(|r| node.with_ref(|n| send.open_wallet(model, r, n, k, e))),
                None => send.open_without_wallet(),
            }
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    s.on_opened(move || redraw(&w, &c));
    {
        let (w, c) = (app.as_weak(), ctl.clone());
        app.global::<BalanceBridge>()
            .on_wallet_changed(move || redraw(&w, &c));
    }
    let (c, w) = (ctl.clone(), app.as_weak());
    s.on_drop_result(move || {
        c.borrow_mut().send.drop_result();
        redraw(&w, &c);
    });

    let (c, w) = (ctl.clone(), app.as_weak());
    s.on_choose(move |i| {
        if let Ok(i) = usize::try_from(i) {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let (model, send, node) = (&ctl.model, &mut ctl.send, &ctl.node);
            ctl.restore
                .with_model(|r| node.with_ref(|n| send.choose_from(model, r, n, i)));
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    s.on_choose_signer(move |i| {
        if let Ok(i) = usize::try_from(i) {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let (model, send, node) = (&ctl.model, &mut ctl.send, &ctl.node);
            ctl.restore
                .with_model(|r| node.with_ref(|n| send.choose_signer(model, r, n, i)));
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    s.on_pay_to_edited(move |t| {
        c.borrow_mut().send.edit_pay_to(&t);
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    s.on_amount_edited(move |t| {
        c.borrow_mut().send.edit_amount(&t);
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    s.on_fee_edited(move |t| {
        c.borrow_mut().send.edit_fee(&t);
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    s.on_sentence_edited(move |t| {
        c.borrow_mut().send.edit_sentence(&t);
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    s.on_tick_toggled(move || {
        let Some(app) = w.upgrade() else { return };
        let on = !app.global::<SendBridge>().get_ticked();
        c.borrow_mut().send.set_tick(on);
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    s.on_everything_toggled(move || {
        let Some(app) = w.upgrade() else { return };
        let on = !app.global::<SendBridge>().get_everything();
        c.borrow_mut().send.set_everything(on);
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    s.on_build(move || {
        if let Some(app) = w.upgrade() {
            start_build(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    s.on_build_ended(move || {
        if let Some(app) = w.upgrade() {
            build_ended(&app, &c);
        }
    });

    // The save dialog (PMD-4; D23-3 STOP 7's words).
    let (c, w) = (ctl.clone(), app.as_weak());
    s.on_open_save(move || {
        let Some(app) = w.upgrade() else { return };
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let (model, send, node) = (&ctl.model, &ctl.send, &ctl.node);
            let held = ctl
                .restore
                .with_model(|r| node.with_ref(|n| send.psbt(model, r, n).is_some()));
            if !held {
                return;
            }
            let path = ctl.send.save_dialog_path(&ctl.home);
            ctl.save_open = true;
            ctl.ask_replace = false;
            ctl.save_message.clear();
            app.global::<SendBridge>()
                .set_save_path(path.display().to_string().into());
        }
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    s.on_save(move || {
        if let Some(app) = w.upgrade() {
            save(&app, &c, false);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    s.on_replace(move || {
        if let Some(app) = w.upgrade() {
            save(&app, &c, true);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    s.on_cancel_save(move || {
        {
            let mut ctl = c.borrow_mut();
            if ctl.ask_replace {
                // "Go back" from the replace question writes nothing and
                // returns to the dialog.
                ctl.ask_replace = false;
            } else {
                ctl.save_open = false;
            }
            ctl.save_message.clear();
        }
        redraw(&w, &c);
    });
}

/// "Build PSBT": a Build when its gate is enabled.
fn start_build(app: &AppWindow, c: &Shared) {
    let begun = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let (model, send, node) = (&ctl.model, &mut ctl.send, &ctl.node);
        ctl.restore
            .with_model(|r| node.with(|n, _| send.begin_build(model, r, n)))
    };
    let call = match begun {
        Ok(call) => call,
        Err(g) => {
            diag!("Build not started: {:?}", g.reason);
            refresh(app, c);
            return;
        }
    };
    let (node, tx, api) = {
        let ctl = c.borrow();
        (ctl.node.clone(), ctl.build_tx.clone(), ctl.api.clone())
    };
    let mut core = node.with(|_, make| make(call.values()));
    let slot = Arc::new(Mutex::new(Some(call)));
    let theirs = slot.clone();
    let started = worker::mr_call(
        app,
        move || {
            let call = theirs.lock().ok()?.take()?;
            Some(send_model::run_build(
                call,
                core.as_mut(),
                &SystemClock,
                api.as_ref(),
            ))
        },
        move |app: &AppWindow, done: Option<BuildDone>| {
            if let Some(done) = done {
                let _ = tx.send(done);
            }
            app.global::<SendBridge>().invoke_build_ended();
        },
    );
    if let Err(e) = started {
        diag!("Build not started: {e:?}");
        let left: Option<BuildCall> = slot.lock().ok().and_then(|mut s| s.take());
        if let Some(call) = left {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let send = &mut ctl.send;
            node.with(|n, _| send.abandon_build(n, call));
        }
    }
    node.changed();
}

/// A Build's result arrived.
fn build_ended(app: &AppWindow, c: &Shared) {
    let node = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        while let Ok(done) = ctl.build_rx.try_recv() {
            let send = &mut ctl.send;
            ctl.node.with(|n, _| send.finish_build(n, done));
        }
        ctl.node.clone()
    };
    node.changed();
    refresh(app, c);
}

/// The save dialog's "Save", or the replace question's "Replace".
fn save(app: &AppWindow, c: &Shared, replace: bool) {
    let path = app.global::<SendBridge>().get_save_path().to_string();
    {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        // "Replace" writes only the file the replace question named: a path
        // edited since is asked about again.
        let replace = replace && ctl.asked.as_deref() == Some(path.as_str());
        ctl.asked = None;
        let (model, send, node) = (&ctl.model, &mut ctl.send, &ctl.node);
        // SL-6 "Exports and the open file": refused before the Replace question.
        let result = if let Some(t) = file::export_refusal(&StdOps, Path::new(&path)) {
            SaveResult::Failed(t)
        } else {
            ctl.restore.with_model(|r| {
                node.with_ref(|n| send.save(model, r, n, Path::new(&path), replace))
            })
        };
        match result {
            SaveResult::Saved | SaveResult::NothingToSave | SaveResult::Waits => {
                ctl.save_open = false;
                ctl.ask_replace = false;
                ctl.save_message.clear();
            }
            SaveResult::AskReplace => {
                ctl.ask_replace = true;
                ctl.asked = Some(path.clone());
                ctl.save_message.clear();
            }
            SaveResult::Failed(t) => {
                ctl.ask_replace = false;
                ctl.save_message = t;
            }
        }
    }
    refresh(app, c);
}

fn froms(v: &SendView) -> ModelRc<SdFrom> {
    let rows: Vec<SdFrom> = v
        .from
        .iter()
        .enumerate()
        .map(|(i, f)| SdFrom {
            title: f.title.as_str().into(),
            spoken: f.spoken.as_str().into(),
            label: f.label.as_str().into(),
            plain: f.plain.clone().unwrap_or_default().into(),
            sum: f.confirmed_text().into(),
            selectable: f.selectable,
            reason: f.reason.as_deref().unwrap_or_default().into(),
            chosen: v.chosen == Some(i),
        })
        .collect();
    ModelRc::new(VecModel::from(rows))
}

/// The answers to "Who will sign?". The rows that stand are changed in place, so that the answer
/// pressed keeps the keyboard's focus.
fn draw_signers(s: &SendBridge, v: &SendView) {
    let rows: Vec<SdSigner> = v
        .signers
        .iter()
        .flat_map(|g| &g.choices)
        .map(|c| SdSigner {
            label: c.label.as_str().into(),
            lines: c.lines.join("\n").into(),
            off: c.off.clone().unwrap_or_default().into(),
            chosen: c.chosen,
        })
        .collect();
    s.set_signers_heading(v.signers.as_ref().map_or("", |g| g.heading).into());
    let shown = s.get_signers();
    if shown.row_count() != rows.len() {
        s.set_signers(ModelRc::new(VecModel::from(rows)));
        return;
    }
    for (i, row) in rows.into_iter().enumerate() {
        if shown.row_data(i).as_ref() != Some(&row) {
            shown.set_row_data(i, row);
        }
    }
}

/// Push Send's view into `SendBridge` (and the Send button into
/// `BalanceBridge`).
fn refresh_send(app: &AppWindow, v: &SendView, drawn: &mut Option<Panel>) {
    let b = app.global::<BalanceBridge>();
    b.set_send_enabled(v.gate.enabled);
    b.set_send_reason(v.gate.reason.clone().unwrap_or_default().into());
    let s = app.global::<SendBridge>();
    s.set_enabled(v.gate.enabled);
    s.set_lines(strings(&v.lines));
    s.set_amber(v.amber);
    s.set_lines_rest(rest_block(&v.lines, v.amber));
    s.set_elapsed(strings(&v.elapsed));
    // With the fixed card (SP-10) From is not a list.
    s.set_from(if v.from_card.is_some() {
        ModelRc::new(VecModel::from(Vec::<SdFrom>::new()))
    } else {
        froms(v)
    });
    draw_signers(&s, v);
    s.set_from_none(v.from_none.unwrap_or_default().into());
    s.set_has_card(v.from_card.is_some());
    let card = v.from_card.clone().unwrap_or_default();
    s.set_card_line(card.line.as_str().into());
    s.set_card_plain(card.plain.clone().unwrap_or_default().into());
    s.set_card_label(card.label.as_str().into());
    s.set_card_note(card.note.into());
    s.set_card_stays(strings(&card.stays));
    // A field is set only when the model holds other text, so typing keeps
    // its cursor.
    if s.get_pay_to().as_str() != v.pay_to.text {
        s.set_pay_to(v.pay_to.text.as_str().into());
    }
    if s.get_amount().as_str() != v.amount.text {
        s.set_amount(v.amount.text.as_str().into());
    }
    if s.get_fee().as_str() != v.fee.text {
        s.set_fee(v.fee.text.as_str().into());
    }
    s.set_pay_to_refusal(v.pay_to.refusal.clone().unwrap_or_default().into());
    s.set_amount_refusal(v.amount.refusal.clone().unwrap_or_default().into());
    s.set_fee_refusal(v.fee.refusal.clone().unwrap_or_default().into());
    s.set_ismine(v.ismine.unwrap_or_default().into());
    s.set_everything(v.everything);
    s.set_everything_label(v.everything_label.into());
    // SP-10's change fallback block.
    s.set_has_fallback(v.fallback.is_some());
    let fb = v.fallback.clone();
    s.set_fallback_heading(fb.as_ref().map_or("", |f| f.heading.as_str()).into());
    s.set_fallback_lines(strings(fb.as_ref().map_or(&[][..], |f| f.lines.as_slice())));
    let sentence = fb.as_ref().and_then(|f| f.sentence.clone());
    s.set_has_sentence(sentence.is_some());
    s.set_sentence_label(sentence.as_ref().map_or("", |x| x.label).into());
    s.set_sentence(sentence.as_ref().map_or("", |x| x.sentence).into());
    s.set_sentence_hint(sentence.as_ref().map_or("", |x| x.hint).into());
    let typed = sentence.as_ref().map_or("", |x| x.text.as_str());
    if s.get_sentence_text().as_str() != typed {
        s.set_sentence_text(typed.into());
    }
    let tick = fb.as_ref().and_then(|f| f.tick.clone());
    s.set_has_tick(tick.is_some());
    s.set_tick_label(tick.as_ref().map_or("", |t| t.label.as_str()).into());
    s.set_ticked(tick.as_ref().is_some_and(|t| t.ticked));
    s.set_read_only(v.read_only);
    s.set_building(v.building.unwrap_or_default().into());
    s.set_build_enabled(v.build.enabled);
    s.set_build_reason(v.build.reason.clone().unwrap_or_default().into());
    s.set_result(strings(&v.result));
    s.set_lead(strings(
        v.shown.as_ref().map(|x| x.lead()).unwrap_or_default(),
    ));
    s.set_has_panel(v.shown.is_some());
    let panel = v.shown.as_ref().map(|x| x.panel().clone());
    if *drawn != panel {
        s.set_panel(panel.as_ref().map_or_else(PanelView::default, |p| {
            panel_view(p, LegendContext::Restore)
        }));
        *drawn = panel;
    }
    s.set_has_review(v.review.is_some());
    let review = v
        .review
        .as_ref()
        .map(|r| r.lines.as_slice())
        .unwrap_or_default();
    s.set_review(strings(review));
    let above = v.review.as_ref().and_then(|r| r.above.clone());
    s.set_review_above(above.unwrap_or_default().into());
    s.set_review_text(review.join("\n").into());
    s.set_saved(strings(&v.saved));
    // R1 board (G4-R1-10): the same-coins line is the amber notice, the other saved lines one plain block.
    let (warn, plain): (Vec<&String>, Vec<&String>) = v
        .saved
        .iter()
        .partition(|l| l.as_str() == refugium_view::send::SAME_COINS_TEXT);
    s.set_saved_text(block(&plain));
    s.set_saved_warn(block(&warn));
    // R1 board (G4-R1-11): after a save from a wallet, the foot button is "Back to <E>", <E> the wallet's epoch
    // as action step 2's own "Back to ..." writes it (T-AC-31).
    let sb = app.global::<crate::ui::ShellBridge>();
    let back = if !v.saved.is_empty() && sb.get_send_from_wallet() {
        format!(
            "{}{}",
            refugium_view::action::BACK_AFTER_SAVE,
            refugium_view::dashboard::format::epoch_title(
                u64::try_from(sb.get_wallet_e()).unwrap_or(0)
            )
        )
    } else {
        String::new()
    };
    s.set_back_label(back.into());
    s.set_footer(v.footer.unwrap_or_default().into());
}

fn redraw(w: &slint::Weak<AppWindow>, c: &Shared) {
    if let Some(app) = w.upgrade() {
        refresh(&app, c);
    }
}

/// Opening Balance, or its Refresh: a Balance read when Refresh is enabled.
fn start_read(app: &AppWindow, c: &Shared) {
    let begun = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let (model, node) = (&mut ctl.model, &ctl.node);
        ctl.restore
            .with_model(|r| node.with(|n, _| model.begin_read(r, n)))
    };
    let call = match begun {
        Ok(call) => call,
        Err(g) => {
            diag!("Balance read not started: {:?}", g.reason);
            c.borrow_mut().model.set_chain(None);
            refresh(app, c);
            return;
        }
    };
    let (node, tx, api) = {
        let ctl = c.borrow();
        (ctl.node.clone(), ctl.read_tx.clone(), ctl.api.clone())
    };
    let mut core = node.with(|_, make| make(call.values()));
    let slot = Arc::new(Mutex::new(Some(call)));
    let theirs = slot.clone();
    let weak = app.as_weak();
    let started = worker::spawn_blocking(
        move || {
            let call = theirs.lock().ok()?.take()?;
            Some(balance::run_read(
                call,
                core.as_mut(),
                &SystemClock,
                api.as_ref(),
            ))
        },
        move |done: Option<ReadDone>| {
            if let Some(done) = done {
                let _ = tx.send(done);
            }
            if let Some(app) = weak.upgrade() {
                app.global::<BalanceBridge>().invoke_read_ended();
            }
        },
    );
    if let Err(e) = started {
        diag!("Balance read not started: {e:?}");
        let left: Option<ReadCall> = slot.lock().ok().and_then(|mut s| s.take());
        if let Some(call) = left {
            node.with(|n, _| call.abandon(n));
        }
    }
    node.changed();
}

/// The wallet (k, e) the wallet screen shows now, `None` on any other screen.
fn shown_wallet(app: &AppWindow) -> Option<(usize, u64)> {
    let sb = app.global::<crate::ui::ShellBridge>();
    if sb.get_route() != crate::ui::Route::Wallet {
        return None;
    }
    Some((
        usize::try_from(sb.get_wallet_k()).ok()?,
        u64::try_from(sb.get_wallet_e()).ok()?,
    ))
}

fn sync_comparisons(ctl: &mut Ctl) {
    let stamp = ctl
        .restore
        .with_model(|r| ctl.node.with_ref(|n| r.watch_stamp(n)));
    if stamp.is_some() && stamp != ctl.recv_stamp {
        ctl.recv_compared.clear();
        ctl.recv_stamp = stamp;
    }
}

/// A Receive read for wallet (k, e), started by `start`: when its gate is on.
fn start_receive_wallet(app: &AppWindow, c: &Shared, k: usize, e: u64, start: ReceiveStart) {
    let begun = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let (model, node) = (&mut ctl.model, &ctl.node);
        ctl.restore
            .with_model(|r| node.with(|n, _| model.begin_receive_wallet(r, n, k, e, start)))
    };
    let mut call = match begun {
        Ok(call) => call,
        Err(g) => {
            diag!("Receive read not started: {:?}", g.reason);
            c.borrow_mut().model.set_chain(None);
            refresh(app, c);
            return;
        }
    };
    // The walk's limit (3.3.8, D8, D9): while it holds the read hands out index 0 only.
    {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let card = ctl.restore.with_model(|r| r.card_values());
        sync_comparisons(ctl);
        ctl.recv_note = (ctl.limits)(&card, k, e).filter(|note| {
            note.condition != RcvCondition::OtherWallet || !ctl.recv_compared.contains(&(k, e))
        });
        if ctl.recv_note.is_some() {
            call.pin_first();
        }
    }
    let (node, tx, api) = {
        let ctl = c.borrow();
        (ctl.node.clone(), ctl.recv_tx.clone(), ctl.api.clone())
    };
    let mut core = node.with(|_, make| make(call.values()));
    let slot = Arc::new(Mutex::new(Some(call)));
    let theirs = slot.clone();
    let started = worker::mr_call(
        app,
        move || {
            let call = theirs.lock().ok()?.take()?;
            Some(balance::run_receive(
                call,
                core.as_mut(),
                &SystemClock,
                api.as_ref(),
            ))
        },
        move |app: &AppWindow, done: Option<ReceiveDone>| {
            if let Some(done) = done {
                let _ = tx.send(done);
            }
            app.global::<BalanceBridge>().invoke_receive_ended();
        },
    );
    if let Err(e) = started {
        diag!("Receive read not started: {e:?}");
        let left: Option<ReceiveCall> = slot.lock().ok().and_then(|mut s| s.take());
        if let Some(call) = left {
            node.with(|n, _| call.abandon(n));
        }
    }
    node.changed();
}

/// A Balance read's result arrived; when it was the first job of a Recheck balance press on a
/// wallet that shows an address and it ended with amounts, the Receive read follows (SP-7).
fn read_ended(app: &AppWindow, c: &Shared) {
    let (node, follow) = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        while let Ok(done) = ctl.read_rx.try_recv() {
            let (model, action) = (&mut ctl.model, &mut ctl.action);
            ctl.restore.with_model(|r| {
                ctl.node.with(|n, _| {
                    // A read can land under an open step 1: what he confirmed there is asked
                    // for again when it changed.
                    let before = action.consent_basis(model, r, n);
                    model.finish_read(n, done, local_time());
                    action.read_landed(&before, model, r, n);
                });
            });
        }
        let follow = ctl
            .restore
            .with_model(|r| ctl.node.with_ref(|n| ctl.model.chain_follow_up(r, n)));
        (ctl.node.clone(), follow)
    };
    node.changed();
    match follow {
        Some((k, e)) => start_receive_wallet(app, c, k, e, ReceiveStart::Recheck),
        None => refresh(app, c),
    }
}

/// A Receive read's result arrived.
fn receive_ended(app: &AppWindow, c: &Shared) {
    let node = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        while let Ok(done) = ctl.recv_rx.try_recv() {
            let (model, node) = (&mut ctl.model, &ctl.node);
            ctl.restore
                .with_model(|r| node.with(|n, _| model.finish_receive(r, n, done)));
        }
        ctl.node.clone()
    };
    node.changed();
    refresh(app, c);
}

/// The lines after the amber first one (every line when none is amber),
/// joined with line breaks: one selectable block (R-4, D24-E30).
fn rest_block<S: AsRef<str>>(lines: &[S], amber: bool) -> SharedString {
    let skip = usize::from(amber);
    lines
        .iter()
        .skip(skip)
        .map(AsRef::as_ref)
        .collect::<Vec<&str>>()
        .join("\n")
        .into()
}

/// Lines joined with line breaks: one selectable block (D24-E30).
fn block<S: AsRef<str>>(lines: &[S]) -> SharedString {
    lines
        .iter()
        .map(AsRef::as_ref)
        .collect::<Vec<&str>>()
        .join("\n")
        .into()
}

fn strings<S: AsRef<str>>(v: &[S]) -> ModelRc<SharedString> {
    let v: Vec<SharedString> = v.iter().map(|s| s.as_ref().into()).collect();
    ModelRc::new(VecModel::from(v))
}

fn deadline_choice(
    model: &BalanceModel,
    r: &refugium_view::restore::RestoreModel,
    n: &Node,
    k: usize,
    e: u64,
    refuge: &str,
) -> Option<(Kind, String)> {
    let v = model.epoch_values(r, n)?;
    let kind = receive_kind(e, v.d.get(k)?, v.o.get(k)?)?;

    let kept = r.kept(n)?;
    if !choosable(&kept.descriptors, v, k).contains(&e) {
        return None;
    }
    let desc = wallet_descriptor(&kept.descriptors, k, e)?;
    let label = &desc.label;
    let locked = refugium_view::wallet::locked::Locked::read(&desc.descriptor, label);
    if !needs_tick(kind) && locked.is_none() {
        return None;
    }
    let tip = Tip {
        height: i64::try_from(v.blocks).ok()?,
        time: i64::try_from(v.mediantime).ok()?,
    };
    if locked.is_some_and(|l| {
        l.opens(refugium_view::wallet::locked::CoinAt::New, tip)
            == refugium_view::wallet::locked::Opens::Never
    }) {
        return None;
    }
    let text = choice_text(
        &ChoiceInput {
            k,
            e,
            kind,
            refuge,
            suggested: false,
            label,
            descriptor: &desc.descriptor,
            roles_known: kept.roles_known,
            blocks: v.blocks,
            mediantime: v.mediantime,
            date_passed: v.date_passed(k, e),
        },
        &|h| when(h, Dating::Live(tip)),
    );
    Some((kind, text))
}

/// Push the model's state into `BalanceBridge`.
fn refresh(app: &AppWindow, c: &Shared) {
    let mut guard = c.borrow_mut();
    let ctl = &mut *guard;
    // A Receive result stays until the holder leaves the wallet screen it was handed out on.
    ctl.model.keep_receive_for(shown_wallet(app));
    sync_comparisons(ctl);
    let mut tick_for = None;
    let mut skip_auto = false;
    let expanded = &ctl.recv_expanded;
    let rows = &ctl.picker_rows;
    let compared = &ctl.recv_compared;
    let now = ctl.clock.since_start();
    // A wallet opened with Receive pressed starts its hand-out once its card is drawn with
    // Receive on and no address shows (SP-9).
    let shown = shown_wallet(app);
    let mut press = false;
    let ctl_auto_done = ctl.auto_done;
    let gate = ctl.gate.clone();
    let (model, node, drawn) = (&ctl.model, &ctl.node, &mut ctl.drawn);
    let (send, send_drawn) = (&ctl.send, &mut ctl.send_drawn);
    let act_drawn = &mut ctl.act_drawn;
    let action = &ctl.action;
    let warns = ctl.warns.clone();
    let note = ctl.recv_note.clone();
    let s = app.global::<SendBridge>();
    s.set_save_open(ctl.save_open);
    s.set_save_ask_replace(ctl.ask_replace);
    s.set_save_question(create::replace_question(s.get_save_path().as_str()).into());
    s.set_save_message(ctl.save_message.as_str().into());
    let ab = app.global::<ActionBridge>();
    ab.set_save_open(ctl.act_save_open);
    ab.set_save_ask_replace(ctl.act_ask_replace);
    ab.set_save_question(create::replace_question(ab.get_save_path().as_str()).into());
    ab.set_save_message(ctl.act_save_message.as_str().into());
    let b = app.global::<BalanceBridge>();
    let seen = shown.map(|at| {
        ctl.restore
            .with_model(|r| node.with_ref(|n: &Node| policy::see(model, r, n, at)))
    });
    let refuge = app.global::<crate::ui::ShellBridge>().get_wallet_title();
    policy::draw(app, &mut ctl.policy, shown, refuge.as_str(), seen);
    ctl.restore.with_model(|r| {
        node.with_ref(|n: &Node| {
            let v = model.balance(r, n, now);
            let sv = send.view(model, r, n, now);
            let av = action.view(model, r, n);
            b.set_refresh_enabled(v.refresh.enabled);
            // Not shown twice when it is the text in place of the amounts
            // (walk1 N-2).
            // While its own read runs the button dims with no other text (SP-7).
            b.set_refresh_reason_shown(
                v.refresh.reason.as_deref() != Some(&v.lines.join("\n"))
                    && v.refresh.reason.as_deref()
                        != Some(refugium_node::job::JobKind::BalanceRead.line()),
            );
            b.set_total_line(v.total_line.as_str().into());
            // "Total in this Refugium: X, of which Y unconfirmed", or "...\nNot read yet".
            let (head, rest) = v
                .total_line
                .split_once(": ")
                .or_else(|| v.total_line.split_once('\n'))
                .unwrap_or((v.total_line.as_str(), ""));
            let (figure, tail) = match rest.split_once(", ") {
                _ if !v.total_line.contains(": ") => ("", rest),
                Some(parts) => parts,
                None => (rest, ""),
            };
            b.set_total_head(head.into());
            b.set_total_figure(figure.into());
            b.set_total_tail(tail.into());
            b.set_enter_label(v.enter_button.clone().unwrap_or_default().into());
            b.set_refresh_reason(v.refresh.reason.unwrap_or_default().into());
            b.set_lines(strings(&v.lines));
            b.set_amber(v.amber);
            b.set_lines_rest(rest_block(&v.lines, v.amber));
            b.set_elapsed(strings(&v.elapsed));
            b.set_has_sums(v.sums.is_some());
            let card = r.card_values();
            let theme = app.global::<crate::ui::Theme>();
            let owner_heir = r.is_owner_heir();
            if owner_heir && !theme.get_owner_heir() {
                // No view switcher on this route. Keep the saved choice for other wallets.
                theme.set_dashboard_view("Map".into());
            } else if !owner_heir && theme.get_owner_heir() {
                theme.set_dashboard_view(crate::app_settings::appearance().0.into());
            }
            theme.set_owner_heir(owner_heir);
            // The grid (design/SPEC_grid.md): drawn only with a read with amounts (GR-3.1).
            crate::grid_round::show(app, model.grid_read(r, n).as_ref());
            wallet_body(app, model, r, n);
            // E18 (review rw#326 s1 C1): the wallet page's Receive is off too, and nothing
            // presses it, until one kit page is made and checked.
            let e18 = match (gate)(&card) {
                Some(KitGate::Blocked { line, .. }) => Some(line),
                _ => None,
            };
            if let Some(line) = &e18 {
                gate_wallet_receive(app, line);
            }
            let mut allowed = false;
            b.set_recv_choice_text(Default::default());
            if let Some((k, e)) = shown
                && e18.is_none()
            {
                let sb = app.global::<crate::ui::ShellBridge>();
                let actions = model.wallet_actions(r, n, k, e, sb.get_wallet_title().as_str());
                allowed = actions.controls.first().is_some_and(|c| c.enabled);
                if let Some((kind, text)) =
                    deadline_choice(model, r, n, k, e, sb.get_wallet_title().as_str())
                {
                    b.set_recv_choice_text(text.into());
                    if needs_tick(kind) {
                        let at = (k, e, kind);
                        tick_for = Some(at);
                        b.set_recv_tick_label(
                            refugium_view::wallet::texts::receive_anyway(epoch_title(e)).into(),
                        );
                        b.set_recv_ticked(model.receive_ack() == Some(at));
                        skip_auto = sb.get_receive_pressed() && !allowed;
                    }
                }
                press = sb.get_receive_pressed()
                    && ctl_auto_done != Some((k, e))
                    && model.receive_gate(r, n).enabled
                    && allowed;
            }
            b.set_recv_tick_shown(tick_for.is_some());
            if tick_for.is_none() {
                b.set_recv_ticked(false);
            }
            let gated = (gate)(&card);
            let (reminder, needs, offers) = match &gated {
                Some(KitGate::Reminder(line)) => {
                    (line.as_str(), balance::RECEIVE_NEEDS_TEXT, false)
                }
                Some(KitGate::Blocked { line, offers_kits }) => ("", line.as_str(), *offers_kits),
                None => ("", balance::RECEIVE_NEEDS_TEXT, false),
            };
            b.set_kit_line(reminder.into());
            b.set_receive_needs_kits(offers);
            b.set_header_receive_needs(needs.into());
            header_receive(
                &b,
                rows,
                expanded,
                match gated {
                    Some(KitGate::Blocked { line, .. }) => ReceiveEntry::Off(line),
                    _ => model.receive_entry(r, n, expanded),
                },
            );
            if let Some(s) = &v.sums {
                b.set_confirmed(balance::sbtc(s.confirmed).into());
                b.set_unconfirmed(balance::sbtc(s.unconfirmed).into());
                b.set_unplaced_lines(strings(&s.unplaced));
                b.set_core_line(s.core_line.clone().unwrap_or_default().into());
                b.set_read_line(s.read_line.as_str().into());
            }

            let receive = model.receive(r, n, now);
            let device = receive
                .wallet
                .and_then(|at| refugium_view::restore::policy::script_notice(r, n, at));
            let mut r = receive;
            if (!allowed || r.wallet != shown) && r.address.take().is_some() {
                r.shown = None;
                r.until = None;
                r.amber_block.clear();
            }
            let other = note
                .as_ref()
                .filter(|t| t.condition == RcvCondition::OtherWallet && r.address.is_some());
            b.set_recv_compared_shown(other.is_some());
            b.set_recv_compared(shown.is_some_and(|at| compared.contains(&at)));
            b.set_recv_other_note(other.map_or("", |t| t.text.as_str()).into());
            b.set_recv_refresh_enabled(r.refresh.enabled);
            let refresh_reason = r.refresh.reason;
            b.set_recv_refresh_reason_shown(refresh_reason.as_deref() != Some(&r.lines.join("\n")));
            b.set_recv_refresh_reason(refresh_reason.unwrap_or_default().into());
            b.set_recv_lines(strings(&r.lines));
            b.set_recv_amber(r.amber);
            b.set_recv_lines_rest(rest_block(&r.lines, r.amber));
            b.set_recv_elapsed(strings(&r.elapsed));
            // W2-V-07, above the address, only while a Receive read shows one.
            // The walk's limit note (3.3.8) shows with the address its limit pinned.
            let held = if r.address.is_some() {
                let mut v: Vec<String> = note
                    .iter()
                    .filter(|n| n.condition != RcvCondition::OtherWallet)
                    .flat_map(|n| {
                        std::iter::once(n.text.clone())
                            .chain(n.skip_note.clone())
                            .chain(n.unchecked_note.clone())
                    })
                    .collect();
                v.extend(refugium_view::restore::policy::receive_notes(
                    r.address.is_some(),
                    warns(&card),
                    device,
                ));
                v
            } else {
                Vec::new()
            };
            b.set_recv_warnings(strings(&held));
            b.set_address(r.address.unwrap_or_default().into());
            b.set_recv_lead(strings(
                r.shown.as_ref().map(|s| s.lead()).unwrap_or_default(),
            ));
            b.set_has_panel(r.shown.is_some());
            let panel = r.shown.as_ref().map(|s| s.panel().clone());
            if *drawn != panel {
                b.set_panel(panel.as_ref().map_or_else(PanelView::default, |p| {
                    panel_view(p, LegendContext::Restore)
                }));
                *drawn = panel;
            }
            b.set_amber_block(strings(&r.amber_block));
            b.set_until(r.until.unwrap_or_default().into());

            refresh_send(app, &sv, send_drawn);
            refresh_action(app, av.as_ref(), act_drawn);
        })
    });
    ctl.tick_for = tick_for;
    if skip_auto {
        ctl.auto_done = shown;
    }
    if shown.is_none() || !app.global::<crate::ui::ShellBridge>().get_receive_pressed() {
        ctl.auto_done = None;
    }
    if press {
        ctl.auto_done = shown;
        let w = app.as_weak();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(app) = w.upgrade()
                && shown_wallet(&app) == shown
                && app.global::<crate::ui::ShellBridge>().get_receive_pressed()
            {
                app.global::<BalanceBridge>().invoke_show_address();
            }
        });
    }
}

fn picker_item(r: &PickerRow, expanded: &[usize]) -> crate::ui::PickerItem {
    crate::ui::PickerItem {
        text: r.text.as_str().into(),
        label: r.label.as_str().into(),
        hover: r.hover.as_str().into(),
        refuge: r.heading.as_str().into(),
        tag: r.tag.as_str().into(),
        toggle: r.kind == PickerRowKind::Toggle,
        expanded: r.kind == PickerRowKind::Toggle && expanded.contains(&r.k),
        kind: match r.wait {
            Some(true) => 1,
            Some(false) => 2,
            None => 0,
        },
        enabled: r.enabled,
    }
}

/// The header's Receive (off with the panel's text, or on) and the picker's rows (SP-9); the
/// picker closes when it is no longer what Receive opens.
fn header_receive(
    b: &BalanceBridge,
    model: &VecModel<crate::ui::PickerItem>,
    expanded: &[usize],
    entry: ReceiveEntry,
) {
    let (enabled, reason, picker) = match entry {
        ReceiveEntry::Off(text) => (false, text, None),
        ReceiveEntry::Open { .. } => (true, String::new(), None),
        ReceiveEntry::Pick(p) => (true, String::new(), Some(p)),
    };
    b.set_header_receive_enabled(enabled);
    b.set_header_receive_reason(reason.into());
    if picker.is_none() {
        b.set_picker_open(false);
    }
    let p = picker.unwrap_or_default();
    b.set_picker_title(p.title.as_str().into());
    b.set_picker_lead(p.lead.as_str().into());
    b.set_picker_cancel(p.cancel.as_str().into());
    let rows: Vec<crate::ui::PickerItem> =
        p.rows.iter().map(|r| picker_item(r, expanded)).collect();
    b.set_picker_first(
        rows.iter()
            .position(|r| r.enabled)
            .and_then(|i| i32::try_from(i).ok())
            .unwrap_or(-1),
    );
    // Preserve the controls before and after an expanded group (including keyboard focus).
    let old = model.row_count();
    let common = old.min(rows.len());
    let start = (0..common)
        .take_while(|&i| model.row_data(i).as_ref() == Some(&rows[i]))
        .count();
    let end = (0..common - start)
        .take_while(|&i| model.row_data(old - 1 - i).as_ref() == Some(&rows[rows.len() - 1 - i]))
        .count();
    for i in (rows.len()..old).rev() {
        model.remove(i - end);
    }
    for (i, row) in rows.iter().enumerate().take(rows.len() - end).skip(start) {
        if i >= old - end {
            model.insert(i, row.clone());
        } else if model.row_data(i).as_ref() != Some(row) {
            model.set_row_data(i, row.clone());
        }
    }
}

/// The wallet screen's body (SP-8): drawn only while the wallet screen is shown and a read
/// with amounts exists; cleared otherwise.
fn wallet_body(
    app: &AppWindow,
    model: &BalanceModel,
    r: &refugium_view::restore::RestoreModel,
    n: &Node,
) {
    let sb = app.global::<crate::ui::ShellBridge>();
    let screen = (sb.get_route() == crate::ui::Route::Wallet && sb.get_wallet_k() >= 0)
        .then(|| {
            model.wallet_screen(
                r,
                n,
                usize::try_from(sb.get_wallet_k()).unwrap_or(0),
                u64::try_from(sb.get_wallet_e()).unwrap_or(0),
                sb.get_wallet_title().as_str(),
            )
        })
        .flatten();
    sb.set_wallet_body(screen.is_some());
    // Canvas Q10 (boards win): the wallet's title is "<R>, <E>".
    let (refuge, epoch) = (
        sb.get_wallet_title(),
        refugium_view::dashboard::format::epoch_title(
            u64::try_from(sb.get_wallet_e()).unwrap_or(0),
        ),
    );
    sb.set_wallet_heading(if refuge.is_empty() {
        epoch.into()
    } else {
        format!("{refuge}, {epoch}").into()
    });
    let s = screen.unwrap_or_default();
    sb.set_wallet_subtitle_full(s.subtitle.as_str().into());
    sb.set_wallet_plain(s.plain.clone().unwrap_or_default().into());
    sb.set_wallet_label(s.label.as_str().into());
    wallet_visuals(&sb, &s);
    sb.set_wallet_has_note(s.note.is_some());
    let note = s.note.unwrap_or_default();
    sb.set_wallet_note_heading(note.heading.unwrap_or_default().into());
    sb.set_wallet_note(note.body.as_str().into());
    sb.set_wallet_note_solid(note.solid);
    sb.set_wallet_card(strings(&s.card));
    sb.set_wallet_deposits(strings(&s.deposits));
    sb.set_wallet_rows(strings(&s.rows));
    wallet_actions(&sb, model, r, n);
}

/// The wallet visuals (boards D3, D4): total, ring or tile with its state, lanes, Activity, table.
fn wallet_visuals(sb: &crate::ui::ShellBridge, s: &refugium_view::wallet::WalletScreen) {
    use slint::{ModelRc, VecModel};
    sb.set_wallet_total(s.total.as_str().into());
    let v = s.visual.as_ref();
    sb.set_wallet_visual(v.is_some());
    sb.set_wallet_is_wait(v.is_some_and(|v| v.is_wait));
    sb.set_wallet_arc_path(
        v.and_then(|v| v.arc)
            .map(crate::grid_round::arc_path)
            .unwrap_or_default()
            .into(),
    );
    sb.set_wallet_arc_full(v.and_then(|v| v.arc).is_some_and(|f| f >= 0.9999));
    sb.set_wallet_ring_amber(v.is_some_and(|v| v.amber));
    sb.set_wallet_tag(
        v.and_then(|v| v.tag)
            .map(refugium_view::dashboard::grid::texts::tag_word)
            .unwrap_or_default()
            .into(),
    );
    sb.set_wallet_tag_kind(crate::grid_round::tag_kind(v.and_then(|v| v.tag)));
    sb.set_wallet_state(v.map_or("", |v| v.state()).into());
    sb.set_wallet_left(v.map(|v| v.left.as_str()).unwrap_or_default().into());
    sb.set_wallet_ring_n(v.map(|v| v.ring_n.as_str()).unwrap_or_default().into());
    sb.set_wallet_ring_of(v.map(|v| v.ring_of.as_str()).unwrap_or_default().into());
    sb.set_wallet_dot(v.is_some_and(|v| v.dot()));
    let e = u64::try_from(sb.get_wallet_e()).unwrap_or(0);
    sb.set_wallet_numeral(refugium_view::dashboard::format::epoch_numeral(e).into());
    sb.set_wallet_origin(e == 0);
    let lanes: Vec<crate::ui::WalletLane> = s
        .lanes
        .iter()
        .map(|l| crate::ui::WalletLane {
            amount: l.amount.as_str().into(),
            note: l.note.as_str().into(),
            oldest: l.oldest,
            bar: l.bar,
            x0: l.x0 as f32,
            x1: l.x1 as f32,
            near: l.near,
        })
        .collect();
    sb.set_wallet_lanes(ModelRc::new(VecModel::from(lanes)));
    let activity: Vec<crate::ui::WalletActivity> = s
        .activity
        .iter()
        .map(|a| crate::ui::WalletActivity {
            what: a.what.as_str().into(),
            received: a.received,
            when: a.when.as_str().into(),
            block: a.block.as_str().into(),
            amount: a.amount.as_str().into(),
            opens: a.opens.as_str().into(),
            opens_hover: a.opens_hover.as_str().into(),
        })
        .collect();
    sb.set_wallet_activity(ModelRc::new(VecModel::from(activity)));
    sb.set_wallet_activity_heading(s.activity_heading.as_str().into());
    sb.set_wallet_activity_note(s.activity_note.as_str().into());
    let who: Vec<crate::ui::WalletWho> = s
        .who
        .iter()
        .map(|(w, t)| crate::ui::WalletWho {
            who: w.as_str().into(),
            when: t.as_str().into(),
        })
        .collect();
    sb.set_wallet_who(ModelRc::new(VecModel::from(who)));
    sb.set_wallet_tile_caption(s.tile_caption.as_str().into());
    sb.set_wallet_tile_state(s.tile_state.as_str().into());
    sb.set_wallet_who_lead(s.who_lead.as_str().into());
    sb.set_wallet_lanes_caption(s.lanes_caption.as_str().into());
}

/// The actions card (SP-8 item 6) of the wallet shown; cleared on any other route.
fn wallet_actions(
    sb: &crate::ui::ShellBridge,
    model: &BalanceModel,
    r: &refugium_view::restore::RestoreModel,
    n: &Node,
) {
    let card = (sb.get_route() == crate::ui::Route::Wallet && sb.get_wallet_k() >= 0).then(|| {
        model.wallet_actions(
            r,
            n,
            usize::try_from(sb.get_wallet_k()).unwrap_or(0),
            u64::try_from(sb.get_wallet_e()).unwrap_or(0),
            sb.get_wallet_title().as_str(),
        )
    });
    let card = card.unwrap_or_default();
    let notices = (sb.get_route() == crate::ui::Route::Wallet && sb.get_wallet_k() >= 0)
        .then(|| {
            model.variant_notices(
                r,
                n,
                usize::try_from(sb.get_wallet_k()).unwrap_or(0),
                u64::try_from(sb.get_wallet_e()).unwrap_or(0),
                sb.get_wallet_title().as_str(),
            )
        })
        .flatten()
        .unwrap_or_default();
    sb.set_wallet_variant_line(notices.header_line.clone().unwrap_or_default().into());
    let views: Vec<crate::ui::VariantNoticeView> = notices
        .notices
        .iter()
        .map(|v| crate::ui::VariantNoticeView {
            slot: i32::try_from(v.slot).unwrap_or(0),
            heading: v.heading.as_str().into(),
            body: v.body.as_str().into(),
            unconfirmed: v.unconfirmed.clone().unwrap_or_default().into(),
            details: v.details.clone().unwrap_or_default().into(),
            button_label: v.button.label.into(),
            button_enabled: v.button.enabled,
            button_reason: v.button.reason.clone().unwrap_or_default().into(),
        })
        .collect();
    sb.set_wallet_variants(slint::ModelRc::new(slint::VecModel::from(views)));
    let notice_panel = notices.notices.iter().any(|v| v.button.panel);
    // mr's panel: the failure line d(k) was refused with, once, under the buttons.
    let panel = if card.panel || notice_panel {
        model
            .wallet_refusal(r, n, usize::try_from(sb.get_wallet_k()).unwrap_or(0))
            .unwrap_or_default()
    } else {
        String::new()
    };
    let controls: Vec<crate::ui::WalletControl> = card
        .controls
        .iter()
        .map(|c| crate::ui::WalletControl {
            // The button's own number, whatever its place in the card (G2-W3: a date wallet lists
            // Move forward before Refresh the wait).
            idx: match c.label.as_str() {
                "Receive" => 0,
                "Send" => 1,
                "Refresh the wait" => 2,
                _ => 3,
            },
            label: c.label.as_str().into(),
            enabled: c.enabled,
            line: c.line.as_str().into(),
            open_label: c
                .open_epoch
                .as_ref()
                .map_or_else(Default::default, |(t, _)| t.as_str().into()),
            open_epoch: c
                .open_epoch
                .as_ref()
                .map_or(0, |(_, e)| i32::try_from(*e).unwrap_or(0)),
            note: c.note.clone().unwrap_or_default().into(),
        })
        .collect();
    sb.set_wallet_action_controls(slint::ModelRc::new(slint::VecModel::from(
        controls.iter().skip(2).cloned().collect::<Vec<_>>(),
    )));
    sb.set_wallet_controls(slint::ModelRc::new(slint::VecModel::from(controls)));
    sb.set_wallet_panel(mr_panel_text(&panel).into());
    sb.set_wallet_foot(card.foot.as_str().into());
}

/// Turns the wallet page's Receive off with E18's line (the control numbered 0).
fn gate_wallet_receive(app: &AppWindow, line: &str) {
    let sb = app.global::<crate::ui::ShellBridge>();
    let controls: Vec<crate::ui::WalletControl> = slint::Model::iter(&sb.get_wallet_controls())
        .map(|mut c| {
            if c.idx == 0 {
                c.enabled = false;
                c.line = line.into();
            }
            c
        })
        .collect();
    sb.set_wallet_controls(slint::ModelRc::new(slint::VecModel::from(controls)));
}

fn mr_panel_text(line: &str) -> String {
    refugium_view::mr_panel::for_mono(line)
}

#[cfg(test)]
mod confirm_timeline_tests {
    use super::{ring_lines, time_line_curve};

    /// The model's "of 12 months left" is split into the ring's two small lines.
    #[test]
    fn ring_lines_split_the_model_text() {
        assert_eq!(ring_lines("of 12 months left"), ("of 12 months", "left"));
        assert_eq!(ring_lines("of 1 month left"), ("of 1 month", "left"));
        assert_eq!(ring_lines(""), ("", ""));
        assert_eq!(ring_lines("open now"), ("open now", ""));
    }

    /// The dashes run from the lower left (0, 12) to the lower right (600, 12), stay inside the 600 x 12 box
    /// and rise to a crest near the top.
    #[test]
    fn time_line_curve_spans_the_box() {
        let d = time_line_curve();
        assert!(d.starts_with("M 0.00 12.00 L "), "{d}");
        assert!(d.ends_with("M 599.00 12.00 L 600.00 12.00"), "{d}");
        let nums: Vec<f64> = d
            .split_whitespace()
            .filter_map(|w| w.parse::<f64>().ok())
            .collect();
        let (mut miny, mut maxy) = (f64::MAX, f64::MIN);
        for p in nums.chunks(2) {
            assert!((0.0..=600.0).contains(&p[0]), "x {} in {d}", p[0]);
            miny = miny.min(p[1]);
            maxy = maxy.max(p[1]);
        }
        assert!(miny >= 0.0 && maxy <= 12.0, "y range {miny}..{maxy}");
        assert!(miny < 3.0, "crest near the top: {miny}");
    }
}
