//! The round's Balance and Receive controller (plan lane D23, D23-6; UI
//! §12.2): binds refugium-view's [`BalanceModel`] to `BalanceBridge`. Every
//! rule and text is the model's; this module converts and forwards. A
//! Balance read runs on a worker thread ([`worker::spawn_blocking`]) and a
//! Receive read on an mr worker thread with `STACK_BYTES` of stack
//! ([`worker::mr_call`]: it ends with `api::address`), each a job of the
//! session's node, its result coming back on the UI thread. A read runs only
//! when its screen opens or the holder presses Refresh (ruling S1): this
//! module has no timer. "Copy" goes through the round fields' clipboard
//! (`RoundBridge.copy-excluded`), whose 60-second clear is in
//! [`crate::round_timers`].
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use chrono::Timelike;
use refugium_node::node::{Node, SystemClock};
use refugium_view::balance::{
    self, AddressApi, BalanceModel, ClockTime, MemberRow, ReadCall, ReadDone, RealAddressApi,
    ReceiveCall, ReceiveDone,
};
use refugium_view::mr_panel::{LegendContext, Panel};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::clock::MonotonicClock;
use crate::node_screen::NodeHandle;
use crate::restore_round::RestoreHandle;
use crate::round_fields::panel_view;
use crate::ui::{AppWindow, BalanceBridge, BlMember, PanelView, RoundBridge};
use crate::{diag, worker};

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
}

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
) {
    let (read_tx, read_rx) = channel();
    let (recv_tx, recv_rx) = channel();
    let ctl: Shared = Rc::new(RefCell::new(Ctl {
        model: BalanceModel::new(),
        node: node.clone(),
        restore: restore.clone(),
        api: Arc::new(RealAddressApi),
        clock,
        read_tx,
        read_rx,
        recv_tx,
        recv_rx,
        drawn: None,
    }));
    let b = app.global::<BalanceBridge>();
    b.set_balance_title(balance::BALANCE_TITLE.into());
    b.set_receive_label(balance::RECEIVE_LABEL.into());
    b.set_refresh_label(balance::REFRESH_LABEL.into());
    b.set_copy_label(balance::COPY_LABEL.into());
    b.set_confirmed_label(balance::CONFIRMED_LABEL.into());
    b.set_unconfirmed_label(balance::UNCONFIRMED_LABEL.into());

    let read = |c: Shared, w: slint::Weak<AppWindow>| {
        move || {
            if let Some(app) = w.upgrade() {
                start_read(&app, &c);
            }
        }
    };
    b.on_opened(read(ctl.clone(), app.as_weak()));
    b.on_refresh(read(ctl.clone(), app.as_weak()));
    let receive = |c: Shared, w: slint::Weak<AppWindow>| {
        move || {
            if let Some(app) = w.upgrade() {
                start_receive(&app, &c);
            }
        }
    };
    b.on_receive_opened(receive(ctl.clone(), app.as_weak()));
    b.on_receive_refresh(receive(ctl.clone(), app.as_weak()));
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_copy(move || {
        let Some(app) = w.upgrade() else { return };
        let address = {
            let ctl = c.borrow();
            let now = ctl.clock.since_start();
            ctl.restore
                .with_model(|r| ctl.node.with_ref(|n| ctl.model.receive(r, n, now).address))
        };
        if let Some(a) = address {
            app.global::<RoundBridge>().invoke_copy_excluded(a.into());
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
            refresh(app, c);
            return;
        }
    };
    let (node, tx) = {
        let ctl = c.borrow();
        (ctl.node.clone(), ctl.read_tx.clone())
    };
    let mut core = node.with(|_, make| make(call.values()));
    let slot = Arc::new(Mutex::new(Some(call)));
    let theirs = slot.clone();
    let weak = app.as_weak();
    let started = worker::spawn_blocking(
        move || {
            let call = theirs.lock().ok()?.take()?;
            Some(balance::run_read(call, core.as_mut(), &SystemClock))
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

/// Opening Receive, or its Refresh: a Receive read when its Refresh is
/// enabled.
fn start_receive(app: &AppWindow, c: &Shared) {
    let begun = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let (model, node) = (&mut ctl.model, &ctl.node);
        ctl.restore
            .with_model(|r| node.with(|n, _| model.begin_receive(r, n)))
    };
    let call = match begun {
        Ok(call) => call,
        Err(g) => {
            diag!("Receive read not started: {:?}", g.reason);
            refresh(app, c);
            return;
        }
    };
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

/// A Balance read's result arrived.
fn read_ended(app: &AppWindow, c: &Shared) {
    let node = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        while let Ok(done) = ctl.read_rx.try_recv() {
            let model = &mut ctl.model;
            ctl.node
                .with(|n, _| model.finish_read(n, done, local_time()));
        }
        ctl.node.clone()
    };
    node.changed();
    refresh(app, c);
}

/// A Receive read's result arrived.
fn receive_ended(app: &AppWindow, c: &Shared) {
    let node = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        while let Ok(done) = ctl.recv_rx.try_recv() {
            let model = &mut ctl.model;
            ctl.node.with(|n, _| model.finish_receive(n, done));
        }
        ctl.node.clone()
    };
    node.changed();
    refresh(app, c);
}

fn strings<S: AsRef<str>>(v: &[S]) -> ModelRc<SharedString> {
    let v: Vec<SharedString> = v.iter().map(|s| s.as_ref().into()).collect();
    ModelRc::new(VecModel::from(v))
}

fn members(rows: &[MemberRow]) -> ModelRc<BlMember> {
    let v: Vec<BlMember> = rows
        .iter()
        .map(|m| BlMember {
            label: m.label.as_str().into(),
            confirmed: m.confirmed_text().into(),
            unconfirmed: m.unconfirmed_text().into(),
        })
        .collect();
    ModelRc::new(VecModel::from(v))
}

/// Push the model's state into `BalanceBridge`.
fn refresh(app: &AppWindow, c: &Shared) {
    let mut guard = c.borrow_mut();
    let ctl = &mut *guard;
    let now = ctl.clock.since_start();
    let (model, node, drawn) = (&ctl.model, &ctl.node, &mut ctl.drawn);
    let b = app.global::<BalanceBridge>();
    ctl.restore.with_model(|r| {
        node.with_ref(|n: &Node| {
            let v = model.balance(r, n, now);
            b.set_refresh_enabled(v.refresh.enabled);
            b.set_refresh_reason(v.refresh.reason.unwrap_or_default().into());
            b.set_lines(strings(&v.lines));
            b.set_amber(v.amber);
            b.set_elapsed(strings(&v.elapsed));
            b.set_has_sums(v.sums.is_some());
            if let Some(s) = &v.sums {
                b.set_confirmed(balance::sbtc(s.confirmed).into());
                b.set_unconfirmed(balance::sbtc(s.unconfirmed).into());
                b.set_members(members(&s.members));
                b.set_empty_members(members(&s.empty));
                b.set_fold_label(s.fold.clone().unwrap_or_default().into());
                b.set_core_line(s.core_line.clone().unwrap_or_default().into());
                b.set_read_line(s.read_line.as_str().into());
            }

            let r = model.receive(r, n, now);
            b.set_recv_refresh_enabled(r.refresh.enabled);
            b.set_recv_refresh_reason(r.refresh.reason.unwrap_or_default().into());
            b.set_recv_lines(strings(&r.lines));
            b.set_recv_amber(r.amber);
            b.set_recv_elapsed(strings(&r.elapsed));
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
        })
    });
}
