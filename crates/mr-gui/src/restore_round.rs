//! The round's Restore controller (plan lane D23, D23-4; UI §12.1 steps 1
//! to 5): binds refugium-view's [`RestoreModel`] to `RestoreBridge`. Every
//! rule and text is the model's; this module converts and forwards. Every
//! Check job runs on an mr worker thread with `STACK_BYTES` of stack
//! ([`worker::mr_call`]), its result coming back on the UI thread. Check is a
//! job of the session's node ([`NodeHandle`]). Step 6 ("Watch this setup"'s
//! run) is D23-5's. No timer.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use refugium_node::node::{Node, SystemClock};
use refugium_view::mr_panel::{LegendContext, Panel};
use refugium_view::restore::{
    self, CheckCall, CheckDone, RealApi, RestoreApi, RestoreModel, Step5State,
};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::node_screen::NodeHandle;
use crate::round_fields::panel_view;
use crate::ui::{AppWindow, CrRail, PanelView, RestoreBridge, RsCall, RsEntry};
use crate::{diag, worker};

struct Ctl {
    model: RestoreModel,
    node: NodeHandle,
    api: Arc<dyn RestoreApi>,
    tx: Sender<CheckDone>,
    rx: Receiver<CheckDone>,
    plates: Rc<VecModel<RsEntry>>,
    seat_checks: Rc<VecModel<RsEntry>>,
    /// The panels last drawn, so a refresh redraws them only when they
    /// changed.
    drawn: Option<Vec<Panel>>,
    drawn_interrupted: Option<Panel>,
}

type Shared = Rc<RefCell<Ctl>>;

/// Install the round's Restore on the window, over the session's node.
/// Makes no call.
pub fn install(app: &AppWindow, node: NodeHandle) {
    let (tx, rx) = channel();
    let plates = Rc::new(VecModel::default());
    let seat_checks = Rc::new(VecModel::default());
    let ctl: Shared = Rc::new(RefCell::new(Ctl {
        model: RestoreModel::new(),
        node: node.clone(),
        api: Arc::new(RealApi),
        tx,
        rx,
        plates: plates.clone(),
        seat_checks: seat_checks.clone(),
        drawn: None,
        drawn_interrupted: None,
    }));
    let b = app.global::<RestoreBridge>();
    b.set_plates(ModelRc::from(plates));
    b.set_seat_checks(ModelRc::from(seat_checks));
    set_texts(&b);

    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_opened(move || {
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let model = &mut ctl.model;
            ctl.node.with_ref(|n| model.open(n));
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_open_step(move |n| {
        let n = u8::try_from(n).unwrap_or(0);
        let ok = c.borrow_mut().model.open_step(n);
        redraw(&w, &c);
        ok
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_edit_card(move |t| {
        if editable(&c) {
            c.borrow_mut().model.edit_card(&t);
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_edit_digest(move |t| {
        if editable(&c) {
            c.borrow_mut().model.edit_digest(&t);
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_add_plate(move || {
        if !editable(&c) {
            redraw(&w, &c);
            return -1;
        }
        let i = c.borrow_mut().model.add_plate();
        redraw(&w, &c);
        i32::try_from(i).unwrap_or(i32::MAX)
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_edit_plate(move |i, t| {
        if editable(&c)
            && let Ok(i) = usize::try_from(i)
        {
            c.borrow_mut().model.edit_plate(i, &t);
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_add_seat_check(move || {
        if !editable(&c) {
            redraw(&w, &c);
            return -1;
        }
        let i = c.borrow_mut().model.add_seat_check();
        redraw(&w, &c);
        i32::try_from(i).unwrap_or(i32::MAX)
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_edit_seat_check(move |i, t| {
        if editable(&c)
            && let Ok(i) = usize::try_from(i)
        {
            c.borrow_mut().model.edit_seat_check(i, &t);
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_check(move || {
        if let Some(app) = w.upgrade() {
            start_check(&app, &c);
        }
    });
    b.on_watch(|| {
        // Step 6's run is built in D23-5 (plan lane D23).
        diag!("Watch this setup: step 6 is not built in this phase");
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_job_ended(move || {
        if let Some(app) = w.upgrade() {
            check_ended(&app, &c);
        }
    });

    // A change of the node (a Connect or another job) redraws the gates and
    // step 5 (rows E18 and E25 clear its results).
    let (c, w) = (ctl.clone(), app.as_weak());
    node.on_change(Rc::new(move || redraw(&w, &c)));
    refresh(app, &ctl);
}

/// Whether steps 2 to 4's fields may be edited now (row E2: not while a job
/// runs).
fn editable(c: &Shared) -> bool {
    let ctl = c.borrow();
    ctl.node.with_ref(|n| ctl.model.inputs_gate(n).enabled)
}

fn redraw(w: &slint::Weak<AppWindow>, c: &Shared) {
    if let Some(app) = w.upgrade() {
        refresh(&app, c);
    }
}

/// Start a Check job (row E4).
fn start_check(app: &AppWindow, c: &Shared) {
    let begun = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let model = &mut ctl.model;
        ctl.node.with(|n, _| model.begin_check(n))
    };
    let call = match begun {
        Ok(call) => call,
        Err(g) => {
            diag!("Check not started: {:?}", g.reason);
            refresh(app, c);
            return;
        }
    };
    let (node, api, tx) = {
        let ctl = c.borrow();
        (ctl.node.clone(), ctl.api.clone(), ctl.tx.clone())
    };
    let mut core = node.with(|_, make| make(call.values()));
    // The worker takes the call out; if its thread cannot start, the call is
    // still here and gives the lock back.
    let slot = Arc::new(Mutex::new(Some(call)));
    let theirs = slot.clone();
    let started = worker::mr_call(
        app,
        move || {
            let call = theirs.lock().ok()?.take()?;
            Some(restore::run_check(
                call,
                core.as_mut(),
                &SystemClock,
                api.as_ref(),
            ))
        },
        move |app: &AppWindow, done: Option<CheckDone>| {
            if let Some(done) = done {
                let _ = tx.send(done);
            }
            app.global::<RestoreBridge>().invoke_job_ended();
        },
    );
    if let Err(e) = started {
        diag!("Check not started: {e:?}");
        let left: Option<CheckCall> = slot.lock().ok().and_then(|mut s| s.take());
        if let Some(call) = left {
            node.with(|n, _| call.abandon(n));
        }
    }
    node.changed();
}

/// A Check job's result arrived.
fn check_ended(app: &AppWindow, c: &Shared) {
    let node = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let model = &mut ctl.model;
        while let Ok(done) = ctl.rx.try_recv() {
            ctl.node.with(|n, _| model.finish_check(n, done));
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

/// The texts set once.
fn set_texts(b: &RestoreBridge) {
    b.set_card_label(restore::CARD_LABEL.into());
    b.set_digest_label(restore::DIGEST_LABEL.into());
    b.set_plate_label(restore::PLATE_LABEL.into());
    b.set_seat_check_label(restore::SEAT_CHECK_LABEL.into());
    b.set_add_another(restore::ADD_ANOTHER.into());
    b.set_check_label(restore::CHECK_LABEL.into());
    b.set_watch_label(restore::WATCH_LABEL.into());
    b.set_set_id_label(restore::SET_ID_LABEL.into());
    b.set_card_digest_label(restore::CARD_DIGEST_LABEL.into());
}

/// Sync a row model with `want`, setting only rows that changed (a field the
/// holder is typing in keeps its cursor).
fn sync<T: Clone + PartialEq + 'static>(m: &VecModel<T>, want: Vec<T>) {
    while m.row_count() > want.len() {
        m.remove(m.row_count() - 1);
    }
    for (i, w) in want.into_iter().enumerate() {
        if i < m.row_count() {
            if m.row_data(i).as_ref() != Some(&w) {
                m.set_row_data(i, w);
            }
        } else {
            m.push(w);
        }
    }
}

/// Push the model's state into `RestoreBridge`.
fn refresh(app: &AppWindow, c: &Shared) {
    let mut guard = c.borrow_mut();
    let ctl = &mut *guard;
    let b = app.global::<RestoreBridge>();
    let m = &ctl.model;
    let (drawn, drawn_interrupted) = (&mut ctl.drawn, &mut ctl.drawn_interrupted);
    let (plates, seat_checks) = (&ctl.plates, &ctl.seat_checks);
    ctl.node.with_ref(|node: &Node| {
        let rail: Vec<CrRail> = m
            .rail()
            .into_iter()
            .map(|r| CrRail {
                number: i32::from(r.number),
                title: r.title.into(),
                open: r.open,
                current: r.current,
                reason: r.reason.unwrap_or_default().into(),
            })
            .collect();
        b.set_rail(ModelRc::new(VecModel::from(rail)));
        b.set_step(i32::from(m.current_step()));
        let inputs = m.inputs_gate(node);
        b.set_inputs_enabled(inputs.enabled);
        b.set_inputs_reason(inputs.reason.unwrap_or_default().into());

        // Step 2.
        if b.get_card_text().as_str() != m.card_field().text() {
            b.set_card_text(m.card_field().text().into());
        }
        b.set_card_refusals(strings(&m.card_refusals()));
        if b.get_digest_text().as_str() != m.digest_field().text() {
            b.set_digest_text(m.digest_field().text().into());
        }
        b.set_digest_refusal(m.digest_refusal().unwrap_or_default().into());

        // Steps 3 and 4.
        let ps: Vec<RsEntry> = m
            .plates()
            .iter()
            .enumerate()
            .map(|(i, f)| RsEntry {
                text: f.text().into(),
                refusal: m.plate_refusal(i).unwrap_or_default().into(),
            })
            .collect();
        sync(plates, ps);
        let ss: Vec<RsEntry> = m
            .seat_checks()
            .iter()
            .enumerate()
            .map(|(i, f)| RsEntry {
                text: f.text().into(),
                refusal: m.seat_check_refusal(i).unwrap_or_default().into(),
            })
            .collect();
        sync(seat_checks, ss);
        b.set_step4_continue(m.continue_enabled(4));

        // Step 5.
        let gate = m.check_gate(node);
        b.set_check_enabled(gate.enabled);
        b.set_check_reason(gate.reason.unwrap_or_default().into());
        let s = m.step5(node);
        b.set_s5_kind(match s.state {
            Step5State::WaitsForCheck => 0,
            Step5State::Working => 1,
            Step5State::Checked | Step5State::NotEveryTied | Step5State::NothingToWatch => 2,
            Step5State::ExportRefused(_) | Step5State::VerifyRefused(_) => 3,
        });
        b.set_s5_amber(s.state.amber());
        b.set_s5_text(s.text.unwrap_or_default().into());
        b.set_s5_lead(strings(&s.lead));
        b.set_set_id(s.set_id.clone().unwrap_or_default().into());
        b.set_card_digest(s.card_digest.clone().unwrap_or_default().into());
        let panels: Vec<Panel> = s.panels.iter().map(|p| p.shown.panel().clone()).collect();
        if drawn.as_ref() != Some(&panels) {
            let views: Vec<RsCall> = panels
                .iter()
                .map(|p| RsCall {
                    panel: panel_view(p, LegendContext::Restore),
                })
                .collect();
            b.set_panels(ModelRc::new(VecModel::from(views)));
            *drawn = Some(panels);
        }
        b.set_has_interrupted(s.interrupted.is_some());
        b.set_interrupted_text(
            s.interrupted
                .as_ref()
                .map_or("", |i| i.text.as_str())
                .into(),
        );
        let ip = s
            .interrupted
            .as_ref()
            .map(|i| i.verify.shown.panel().clone());
        if *drawn_interrupted != ip {
            b.set_interrupted_panel(ip.as_ref().map_or_else(PanelView::default, |p| {
                panel_view(p, LegendContext::Restore)
            }));
            *drawn_interrupted = ip;
        }
        let watch = m.watch_gate(node);
        b.set_watch_enabled(watch.enabled);
        b.set_watch_reason(watch.reason.unwrap_or_default().into());
    });
}
