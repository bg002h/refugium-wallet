//! The round's Restore controller (plan lane D23, D23-4 and D23-5; UI §12.1
//! steps 1 to 6): binds refugium-view's [`RestoreModel`] to `RestoreBridge`.
//! Every rule and text is the model's; this module converts and forwards.
//! Every Check job runs on an mr worker thread with `STACK_BYTES` of stack
//! ([`worker::mr_call`]), and every step 6 run on a worker thread
//! ([`worker::spawn_blocking`]), their progress and results coming back on
//! the UI thread, where the run's progress is stamped with the monotonic
//! clock given to `shell::install`. Both are jobs of the session's node
//! ([`NodeHandle`]). Its one timer is the elapsed-time display's redraw
//! ([`crate::round_timers::ElapsedRedraw`]), which makes no call.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use refugium_node::node::{Clock, Node, NodeState, SystemClock};
use refugium_view::create::warnings::warning_lines;
use refugium_view::create::{Gate, RailStatus};
use refugium_view::local::{ItemKey, LocalWallet};
use refugium_view::mr_panel::{LegendContext, Panel};
use refugium_view::restore::device::DeviceAction;
use refugium_view::restore::{
    self, CheckCall, CheckDone, HeldInputs, Progress, RealApi, RestoreApi, RestoreModel, RunCall,
    RunDone, Step5State, Step6State,
};
use refugium_view::saveload::file::Registration;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::clock::MonotonicClock;
use crate::node_screen::NodeHandle;
use crate::round_fields::panel_view;
use crate::round_timers::ElapsedRedraw;
use crate::ui::{AppWindow, CrRail, PanelView, RestoreBridge, RsAction, RsCall, RsEntry};
use crate::{diag, worker};

mod public_scan;
mod saved_kits;

/// Where Create's finish is (SP-4 item 3): its Check runs, then step 6's run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Finish {
    Checking,
    Running,
    OpeningCheck,
    OpeningWatch,
}

/// What a step 6 run sends back to the UI thread, in order.
enum RunMsg {
    Progress(Progress),
    Done(Box<RunDone>),
}

/// How often, at the most, step 6 is told of a block that was read.
const BLOCK_LINE_EVERY: Duration = Duration::from_millis(50);

/// How a run starts: "Watch this setup", "Go on" or Retry, or "Read the chain again".
type Begin = fn(&mut RestoreModel, &mut Node) -> Result<RunCall, Gate>;

struct Ctl {
    model: RestoreModel,
    saved_kits: saved_kits::SavedKits,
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
    clock: Rc<dyn MonotonicClock>,
    run_tx: Sender<RunMsg>,
    run_rx: Receiver<RunMsg>,
    elapsed: ElapsedRedraw,
    /// Told after every redraw (Balance and Receive, D23-6).
    listeners: Listeners,
    /// Create's finish, while it checks or runs.
    finish: Option<Finish>,
    /// MOH R5: W4's first-address job.
    dev_tx: Sender<refugium_view::create::walk_address::WalkAddressDone>,
    dev_rx: Receiver<refugium_view::create::walk_address::WalkAddressDone>,
    dev_running: bool,
    /// Where a run finds the open item and its record of the chain.
    held_source: Option<HeldSource>,
    /// Opens the save dialog for a device's registration file.
    device_saver: Option<DeviceSaver>,
}

/// Gives the open item's record of the chain, and which item that is.
pub(crate) type HeldSource = Rc<dyn Fn() -> (Option<Vec<u8>>, Option<ItemKey>)>;

/// Called with the path once the file is saved.
pub(crate) type SavedAt = Rc<dyn Fn(&AppWindow, &str)>;

/// Opens the save dialog at a file name for these bytes; the last one is called once they are saved.
pub(crate) type DeviceSaver = Rc<dyn Fn(&AppWindow, &str, Vec<u8>, SavedAt)>;

type Shared = Rc<RefCell<Ctl>>;

/// Who is told after every redraw of Restore.
type Listeners = Rc<RefCell<Vec<Rc<dyn Fn()>>>>;

/// The round's Restore, shared with Balance and Receive (D23-6): they read
/// its kept results and run state, and redraw when it changes.
#[derive(Clone)]
pub struct RestoreHandle {
    ctl: Shared,
    listeners: Listeners,
}

impl RestoreHandle {
    /// Read the Restore model.
    pub fn with_model<R>(&self, f: impl FnOnce(&RestoreModel) -> R) -> R {
        f(&self.ctl.borrow().model)
    }

    /// Change the Restore model (save/load: an opened item fills it, Close
    /// clears it); [`RestoreHandle::redraw`] shows the change.
    pub(crate) fn with_model_mut<R>(&self, f: impl FnOnce(&mut RestoreModel) -> R) -> R {
        f(&mut self.ctl.borrow_mut().model)
    }

    /// The set id step 5 shows, once a check gave one.
    pub(crate) fn set_id(&self) -> Option<String> {
        let ctl = self.ctl.borrow();
        ctl.node.with_ref(|n| ctl.model.step5(n).set_id)
    }

    /// Check's set id when step 6 shows Watching now (SL-10's finishing).
    pub(crate) fn watching_set_id(&self) -> Option<String> {
        let ctl = self.ctl.borrow();
        let now = ctl.clock.since_start();
        ctl.node.with_ref(|n| ctl.model.watching_set_id(n, now))
    }

    /// Create's finish (SP-4 item 3, text (1')): `held` is what it gives Restore, or the refusal
    /// of `api::record_plates` (then nothing is given and the refusal shows). With inputs, runs
    /// Restore's Check, then step 6's run only when step 5 is Checked; at Watching it opens the
    /// dashboard and starts a Recheck read, as Restore step 6's button does.
    pub(crate) fn finish(&self, app: &AppWindow, held: Result<HeldInputs, String>) {
        {
            let mut ctl = self.ctl.borrow_mut();
            ctl.finish = None;
            match held {
                Ok(h) => ctl.model.hold(h),
                Err(refusal) => ctl.model.set_finish_note(Some(refusal)),
            }
        }
        let held = self.ctl.borrow().model.held();
        if held {
            self.ctl.borrow_mut().finish = Some(Finish::Checking);
            if !start_check(app, &self.ctl) {
                self.ctl.borrow_mut().finish = None;
            }
        }
        refresh(app, &self.ctl);
    }

    /// Revalidate a saved wallet using the regular Restore gates. Leave any
    /// refusal or wallet creation decision on the corresponding Restore step.
    pub(crate) fn open_saved_wallet(&self, app: &AppWindow) -> bool {
        let ready = {
            let ctl = self.ctl.borrow();
            ctl.node.with_ref(|n| ctl.model.check_gate(n).enabled)
        };
        if !ready {
            return false;
        }
        app.global::<crate::ui::ShellBridge>()
            .invoke_navigate(crate::ui::Route::Restore);
        self.ctl.borrow_mut().model.open_step(5);
        self.ctl.borrow_mut().finish = Some(Finish::OpeningCheck);
        if !start_check(app, &self.ctl) {
            self.ctl.borrow_mut().finish = None;
        }
        refresh(app, &self.ctl);
        true
    }

    /// Whether Restore holds Create's finish inputs, so Create's finish block shows (fold rw181).
    /// MOH A5: the name the Save dialog's file takes on a Watch.
    pub(crate) fn file_name(&self) -> String {
        self.ctl.borrow().model.file_name()
    }

    pub(crate) fn finish_held(&self) -> bool {
        self.ctl.try_borrow().is_ok_and(|ctl| ctl.model.held())
    }

    /// Whether Create's finish run stands at Watching with Create's inputs held (C9-8 item 3).
    pub(crate) fn finish_watching(&self) -> bool {
        let Ok(ctl) = self.ctl.try_borrow() else {
            return false;
        };
        let now = ctl.clock.since_start();
        ctl.model.held()
            && ctl
                .node
                .with_ref(|n| ctl.model.step6(n, now).state == Step6State::Watching)
    }

    /// Create's inputs go (a new Mint, SP-4 item 3): the holder's own come back.
    pub(crate) fn release_finish(&self, app: &AppWindow) {
        {
            let mut ctl = self.ctl.borrow_mut();
            ctl.finish = None;
            ctl.model.release_held();
        }
        refresh(app, &self.ctl);
    }

    /// Show the model on the window, and tell the listeners.
    pub(crate) fn redraw(&self, app: &AppWindow) {
        refresh(app, &self.ctl);
    }

    /// Call `f` after every redraw of Restore (a run's progress and end, a
    /// Check's end, an input change).
    pub fn on_change(&self, f: Rc<dyn Fn()>) {
        self.listeners.borrow_mut().push(f);
    }

    /// Keep what is read from the chain in `local`, which the node's factory shares.
    pub fn set_local_wallet(&self, local: LocalWallet) {
        self.ctl.borrow_mut().model.set_local_wallet(local);
    }

    /// Where a run finds the open item and its record of the chain.
    pub(crate) fn set_held_source(&self, source: HeldSource) {
        self.ctl.borrow_mut().held_source = Some(source);
    }

    /// Who opens the save dialog for a device's registration file.
    pub(crate) fn set_device_saver(&self, saver: DeviceSaver) {
        self.ctl.borrow_mut().device_saver = Some(saver);
    }

    /// The open work, until now the file item `before`'s, belongs to the save file's `item` from now
    /// on; `None`: to no file.
    pub(crate) fn set_item(&self, before: Option<&ItemKey>, item: Option<ItemKey>) {
        let mut guard = self.ctl.borrow_mut();
        let ctl = &mut *guard;
        let model = &mut ctl.model;
        ctl.node.with_ref(|n| model.set_item(n, before, item));
    }
}

#[cfg(debug_assertions)]
thread_local! {
    static TEST_API: std::cell::RefCell<Option<Arc<dyn RestoreApi>>> = const { std::cell::RefCell::new(None) };
}

/// Tests only (debug builds): the verify and export API the next window installed on this thread
/// uses in place of the real one; `None` restores the real one.
#[cfg(debug_assertions)]
pub fn set_test_api(api: Option<Arc<dyn RestoreApi>>) {
    TEST_API.with(|t| *t.borrow_mut() = api);
}

/// The restore API a window uses: the real one, or (debug builds) the test's.
pub(crate) fn api_in_use() -> Arc<dyn RestoreApi> {
    #[cfg(debug_assertions)]
    if let Some(a) = TEST_API.with(|t| t.borrow().clone()) {
        return a;
    }
    Arc::new(RealApi)
}

/// Install the round's Restore on the window, over the session's node; the
/// elapsed-time display reads `clock`. Makes no call.
pub fn install(
    app: &AppWindow,
    node: NodeHandle,
    clock: Rc<dyn MonotonicClock>,
    clipboard: Rc<dyn crate::clipboard::Clipboard>,
) -> RestoreHandle {
    let (tx, rx) = channel();
    let (run_tx, run_rx) = channel();
    let (dev_tx, dev_rx) = channel();
    let plates = Rc::new(VecModel::default());
    let seat_checks = Rc::new(VecModel::default());
    let ctl: Shared = Rc::new(RefCell::new(Ctl {
        model: RestoreModel::new(),
        saved_kits: Default::default(),
        node: node.clone(),
        api: api_in_use(),
        tx,
        rx,
        plates: plates.clone(),
        seat_checks: seat_checks.clone(),
        drawn: None,
        drawn_interrupted: None,
        clock,
        run_tx,
        dev_tx,
        dev_rx,
        dev_running: false,
        held_source: None,
        device_saver: None,
        run_rx,
        elapsed: ElapsedRedraw::default(),
        listeners: Rc::default(),
        finish: None,
    }));
    let b = app.global::<RestoreBridge>();
    b.set_plates(ModelRc::from(plates));
    b.set_seat_checks(ModelRc::from(seat_checks));
    set_texts(&b);
    public_scan::install(app, &ctl, clipboard);

    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_opened(move || {
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let model = &mut ctl.model;
            ctl.node.with_ref(|n| model.open(n));
        }
        redraw(&w, &c);
        search_nodes(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_r2_try_again(move || search_nodes(&w, &c));
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_r2_select(move |i| {
        if let Ok(i) = usize::try_from(i) {
            c.borrow_mut().model.r2_select(i);
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_r2_connect(move || {
        let node = c.borrow().node.clone();
        {
            let mut guard = c.borrow_mut();
            let model = &mut guard.model;
            node.with(|n, _| model.r2_connect(n));
        }
        node.persist_remembered();
        node.changed();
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
        let mut refused = false;
        if editable(&c) {
            refused = c.borrow_mut().model.edit_card(&t);
        }
        redraw(&w, &c);
        if !refused {
            auto_check(&w, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_edit_digest(move |t| {
        let mut refused = false;
        if editable(&c) {
            refused = c.borrow_mut().model.edit_digest(&t);
        }
        redraw(&w, &c);
        if !refused {
            auto_check(&w, &c);
        }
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
        let mut refused = false;
        if editable(&c)
            && let Ok(i) = usize::try_from(i)
        {
            refused = c.borrow_mut().model.edit_plate(i, &t);
        }
        redraw(&w, &c);
        if !refused {
            auto_check(&w, &c);
        }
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
        let mut refused = false;
        if editable(&c)
            && let Ok(i) = usize::try_from(i)
        {
            refused = c.borrow_mut().model.edit_seat_check(i, &t);
        }
        redraw(&w, &c);
        if !refused {
            auto_check(&w, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_check(move || {
        if let Some(app) = w.upgrade()
            && start_check(&app, &c)
            && app.global::<crate::ui::ShellBridge>().get_route() == crate::ui::Route::CreateSetup
            && c.borrow().model.held()
        {
            c.borrow_mut().finish = Some(Finish::Checking);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_watch(move || {
        if let Some(app) = w.upgrade() {
            // MOH R4: A5's Save dialog first; the reading starts once it saves.
            let held = app.global::<crate::ui::SaveLoadBridge>().get_save_open();
            if !held {
                app.global::<crate::ui::SaveLoadBridge>()
                    .invoke_watch_save_first();
            }
            refresh(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_watch_screen(move || {
        if let Some(app) = w.upgrade() {
            if start_run(&app, &c, RestoreModel::begin_watch) {
                c.borrow_mut().model.open_step(6);
            }
            refresh(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_device_setup(move || {
        c.borrow_mut().model.device_open();
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_device_edit(move |t| {
        c.borrow_mut().model.device_edit(&t);
        redraw(&w, &c);
    });
    let w = app.as_weak();
    b.on_device_copy(move |t| {
        if let Some(app) = w.upgrade() {
            app.global::<crate::ui::RoundBridge>().invoke_copy(t);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_device_press(move |i| {
        if let Some(app) = w.upgrade() {
            let file = {
                let mut guard = c.borrow_mut();
                let ctl = &mut *guard;
                let model = &mut ctl.model;
                let now = refugium_node::node::Clock::now(&SystemClock);
                let button = usize::try_from(i).unwrap_or(usize::MAX);
                ctl.node.with(|n, _| {
                    if model.device_press(n, button, now) != DeviceAction::SaveRegistration {
                        return None;
                    }
                    match model.device_registration_file(n) {
                        Ok(file) => Some(file),
                        Err(line) => {
                            model.device_note(line);
                            None
                        }
                    }
                })
            };
            refresh(&app, &c);
            if let Some(file) = file {
                save_registration(&app, &c, file);
            }
            maybe_start_device_address(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_device_ended(move || {
        if let Some(app) = w.upgrade() {
            {
                let mut guard = c.borrow_mut();
                let ctl = &mut *guard;
                ctl.dev_running = false;
                while let Ok(done) = ctl.dev_rx.try_recv() {
                    let model = &mut ctl.model;
                    ctl.node.with(|n, _| model.finish_device_address(n, done));
                }
            }
            refresh(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_missing_scan_again(move || {
        if let Some(app) = w.upgrade() {
            start_run(&app, &c, RestoreModel::begin_scan_again_from_floor);
            refresh(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_missing_nothing(move || {
        if let Some(app) = w.upgrade() {
            start_run(&app, &c, RestoreModel::begin_nothing_is_missing);
            refresh(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_month(move |m, y| {
        let m = u8::try_from(m).unwrap_or(0);
        c.borrow_mut().model.set_month(m, &y);
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_watch_saved(move || {
        if let Some(app) = w.upgrade() {
            if start_run(&app, &c, RestoreModel::begin_watch) {
                c.borrow_mut().model.open_step(6);
            }
            refresh(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_s6_action(move |i| {
        if let Some(app) = w.upgrade() {
            step6_action(&app, &c, i);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_back(move || {
        c.borrow_mut().model.back();
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_run_progress(move || {
        if let Some(app) = w.upgrade() {
            run_messages(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_run_ended(move || {
        if let Some(app) = w.upgrade() {
            run_messages(&app, &c);
        }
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
    let listeners = ctl.borrow().listeners.clone();
    RestoreHandle { ctl, listeners }
}

/// Whether steps 2 to 4's fields may be edited now (row E2: not while a job
/// runs).
fn editable(c: &Shared) -> bool {
    let ctl = c.borrow();
    ctl.node.with_ref(|n| ctl.model.inputs_gate(n).enabled)
}

/// R2: search this computer for nodes while the node is not connected ("At start-up and when R2
/// opens"; "Try again" repeats it). Nothing happens without a discovery host (a test's node).
fn search_nodes(w: &slint::Weak<AppWindow>, c: &Shared) {
    let node = c.borrow().node.clone();
    // A node the start-up try connected is searched past: R2 may list a second one.
    if node.with_ref(|n| n.state() == &NodeState::Synced && !n.connected_by_start_up()) {
        return;
    }
    {
        let mut guard = c.borrow_mut();
        let model = &mut guard.model;
        node.with_ref(|n| model.begin_search(n));
    }
    let (c2, w2, node2) = (c.clone(), w.clone(), node.clone());
    node.discover(Box::new(move |d| {
        {
            let mut guard = c2.borrow_mut();
            let model = &mut guard.model;
            node2.with(|n, _| {
                let network = n.network();
                model.apply_discovery(n, network, d);
            });
        }
        node2.persist_remembered();
        node2.changed();
        redraw(&w2, &c2);
    }));
}

fn redraw(w: &slint::Weak<AppWindow>, c: &Shared) {
    if let Some(app) = w.upgrade() {
        refresh(&app, c);
    }
}

/// MOH R3: the check runs by itself once the last code is read (the Check button stays for a
/// repeat). Only on Restore's own route, with no Create finish under way.
fn auto_check(w: &slint::Weak<AppWindow>, c: &Shared) {
    let Some(app) = w.upgrade() else { return };
    if c.borrow().finish.is_some()
        || app.global::<crate::ui::ShellBridge>().get_route() != crate::ui::Route::Restore
        || !c.borrow().model.auto_check_due()
    {
        return;
    }
    start_check(&app, c);
}

/// Start a Check job (row E4); whether it started.
fn start_check(app: &AppWindow, c: &Shared) -> bool {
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
            return false;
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
    let ok = started.is_ok();
    if let Err(e) = started {
        diag!("Check not started: {e:?}");
        let left: Option<CheckCall> = slot.lock().ok().and_then(|mut s| s.take());
        if let Some(call) = left {
            node.with(|n, _| call.abandon(n));
        }
    }
    node.changed();
    ok
}

/// Step 6's button `i`, by the state step 6 shows.
fn step6_action(app: &AppWindow, c: &Shared, i: i32) {
    let state = {
        let ctl = c.borrow();
        let now = ctl.clock.since_start();
        ctl.node.with_ref(|n| ctl.model.step6(n, now).state)
    };
    match (state, i) {
        (Step6State::Ready, 0) => {
            if start_run(app, c, RestoreModel::begin_watch)
                && app.global::<crate::ui::ShellBridge>().get_route()
                    == crate::ui::Route::CreateSetup
                && c.borrow().model.held()
            {
                c.borrow_mut().finish = Some(Finish::Running);
            }
        }
        // "Go on" and Retry.
        (Step6State::Stopped | Step6State::CoreRefused, 0) => {
            start_run(app, c, RestoreModel::begin_again);
        }
        (Step6State::Watching, 0) => {
            start_run(app, c, RestoreModel::begin_read_again);
        }
        (Step6State::InProgress, 0) => {
            c.borrow_mut().model.cancel_run();
        }
        _ => {}
    }
    refresh(app, c);
}

/// Start (or go on with) a step 6 run on a worker thread. Returns whether
/// it started.
fn start_run(app: &AppWindow, c: &Shared, begin: Begin) -> bool {
    // Asked before anything of Restore is borrowed: it reads the save session.
    let source = c.borrow().held_source.clone();
    if let Some(source) = source {
        let (record, item) = source();
        c.borrow_mut().model.set_held(record, item);
    }
    let begun = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let model = &mut ctl.model;
        ctl.node.with(|n, _| begin(model, n))
    };
    let call = match begun {
        Ok(call) => call,
        Err(g) => {
            diag!("step 6 not started: {:?}", g.reason);
            return false;
        }
    };
    let (node, tx) = {
        let ctl = c.borrow();
        (ctl.node.clone(), ctl.run_tx.clone())
    };
    let mut core = node.with(|_, make| make(call.values()));
    let slot = Arc::new(Mutex::new(Some(call)));
    let theirs = slot.clone();
    let (weak, weak_done) = (app.as_weak(), app.as_weak());
    let done_tx = tx.clone();
    let started = worker::spawn_blocking(
        move || {
            let call = theirs.lock().ok()?.take()?;
            // A node that answers at once would have the window drawn for every batch of blocks.
            let mut shown: Option<Instant> = None;
            let done = restore::run_watch(call, core.as_mut(), &SystemClock, &mut |p| {
                if matches!(p, Progress::Block { .. }) {
                    if shown.is_some_and(|at| at.elapsed() < BLOCK_LINE_EVERY) {
                        return;
                    }
                    shown = Some(Instant::now());
                }
                let _ = tx.send(RunMsg::Progress(p));
                let w = weak.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(app) = w.upgrade() {
                        app.global::<RestoreBridge>().invoke_run_progress();
                    }
                });
            });
            Some(done)
        },
        move |done: Option<RunDone>| {
            if let Some(done) = done {
                let _ = done_tx.send(RunMsg::Done(Box::new(done)));
            }
            if let Some(app) = weak_done.upgrade() {
                app.global::<RestoreBridge>().invoke_run_ended();
            }
        },
    );
    if let Err(e) = started {
        diag!("step 6 not started: {e:?}");
        let left: Option<RunCall> = slot.lock().ok().and_then(|mut s| s.take());
        if let Some(call) = left {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let model = &mut ctl.model;
            ctl.node.with(|n, _| model.abandon_run(n, call));
        }
        node.changed();
        return false;
    }
    node.changed();
    true
}

/// A run's progress or its end arrived: each, in order, to the model, the
/// progress stamped with the monotonic clock.
fn run_messages(app: &AppWindow, c: &Shared) {
    let (node, any, ended) = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let model = &mut ctl.model;
        let (mut any, mut ended) = (false, false);
        while let Ok(msg) = ctl.run_rx.try_recv() {
            any = true;
            match msg {
                RunMsg::Progress(p) => model.run_progress(p, ctl.clock.since_start()),
                RunMsg::Done(done) => {
                    ctl.node.with(|n, _| model.finish_run(n, *done));
                    ended = true;
                }
            }
        }
        (ctl.node.clone(), any, ended)
    };
    if !any {
        // An event before this one took the message along: a reading can report faster than a
        // window is drawn.
        return;
    }
    if ended {
        node.changed();
    }
    refresh(app, c);
    if ended {
        finish_run_ended(app, c);
    }
}

/// Create's finish: its run ended. It stays on Create's step 9 whatever the end is: at Watching the
/// ready note and T-EN-01 show there (C9-8), which opens the dashboard.
fn finish_run_ended(app: &AppWindow, c: &Shared) {
    if c.borrow().finish == Some(Finish::OpeningWatch) {
        c.borrow_mut().finish = None;
        let watching = {
            let ctl = c.borrow();
            ctl.node.with_ref(|n| {
                ctl.model.step6(n, ctl.clock.since_start()).state == Step6State::Watching
            })
        };
        if watching
            && app.global::<crate::ui::ShellBridge>().get_route() == crate::ui::Route::Restore
        {
            app.global::<crate::ui::BalanceBridge>().invoke_opened();
            app.global::<crate::ui::ShellBridge>()
                .invoke_navigate(crate::ui::Route::Dashboard);
        }
        return;
    }
    if c.borrow().finish != Some(Finish::Running) {
        return;
    }
    c.borrow_mut().finish = None;
    refresh(app, c);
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
    finish_checked(app, c);
    // MOH R3: a check that ran by itself shows its result at R4, a refusal too, and the node's
    // reason when the node ended it. A node no longer reachable (row E18) leaves no result: step 5
    // then says what Check waits for.
    let (idle, step5, synced) = {
        let ctl = c.borrow();
        (
            ctl.finish.is_none(),
            ctl.node.with_ref(|n| ctl.model.step5(n)),
            ctl.node.with_ref(|n| n.state() == &NodeState::Synced),
        )
    };
    // Only from the entry steps (2 to 4): a holder who moved to step 1 or 6 stays there.
    let entry = c.borrow().model.current_step();
    if idle && should_show_check(entry, synced, step5.interrupted.is_some(), step5.state) {
        c.borrow_mut().model.open_step(5);
        refresh(app, c);
    }
}

/// Create's finish: its Check ended. Only 'Checked' goes on to step 6's run; in the amber states
/// nothing runs: 'Checked, not every seat tied' shows T-EN-05, and not everything compared shows
/// Restore step 5's sentence (mr's lines follow either); every other state watches nothing and
/// shows Restore's text for it (D1b Q2).
fn finish_checked(app: &AppWindow, c: &Shared) {
    let opening = c.borrow().finish == Some(Finish::OpeningCheck);
    if opening && app.global::<crate::ui::ShellBridge>().get_route() != crate::ui::Route::Restore {
        c.borrow_mut().finish = None;
        return;
    }
    if !opening && c.borrow().finish != Some(Finish::Checking) {
        return;
    }
    let (state, text) = {
        let ctl = c.borrow();
        let s = ctl.node.with_ref(|n| ctl.model.step5(n));
        (s.state, s.text)
    };
    match state {
        Step5State::Checked => {
            c.borrow_mut().finish = Some(if opening {
                Finish::OpeningWatch
            } else {
                Finish::Running
            });
            if start_run(app, c, RestoreModel::begin_watch) {
                c.borrow_mut().model.open_step(6);
            } else {
                c.borrow_mut().finish = None;
            }
        }
        s if s.amber() && !opening => {
            let mut ctl = c.borrow_mut();
            ctl.finish = None;
            let note = if s == Step5State::NotEverythingCompared {
                text.unwrap_or(restore::NOT_COMPARED_TEXT)
            } else {
                restore::T_EN_05
            };
            ctl.model.set_finish_note(Some(note.to_owned()));
        }
        _ => c.borrow_mut().finish = None,
    }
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
    b.set_seat_check_intro(restore::SEAT_CHECK_INTRO.into());
    b.set_r3_instruction(restore::R3_SCAN_INSTRUCTION.into());
    b.set_r3_never_scan(restore::R3_NEVER_SCAN_LINE.into());
    b.set_step6_intro(restore::STEP6_INTRO.into());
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

/// W3's registration file: the holder says where it goes, and the panel then shows the path.
fn save_registration(app: &AppWindow, c: &Shared, file: Registration) {
    let saver = c.borrow().device_saver.clone();
    let weak = Rc::downgrade(c);
    let done = move |app: &AppWindow, path: &str| {
        if let Some(c) = weak.upgrade() {
            let line = refugium_view::restore::texts::registration_saved(path);
            c.borrow_mut().model.device_note(line);
            refresh(app, &c);
        }
    };
    if let Some(open) = saver {
        open(app, &file.file_name(), file.bytes, Rc::new(done));
    }
}

/// W4's first address (MOH R5): read through the node once the panel stands on W4 and mr-gui is
/// connected, like the Open walk's.
fn maybe_start_device_address(app: &AppWindow, c: &Shared) {
    let begun = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        if ctl.dev_running {
            return;
        }
        let model = &mut ctl.model;
        ctl.node.with(|n, _| model.begin_device_address(n))
    };
    let Some(call) = begun else { return };
    let (node, clock, tx, api, export) = {
        let mut ctl = c.borrow_mut();
        ctl.dev_running = true;
        (
            ctl.node.clone(),
            Arc::new(SystemClock),
            ctl.dev_tx.clone(),
            crate::balance_round::api_in_use(),
            api_in_use(),
        )
    };
    let mut core = node.with(|_, make| make(call.values()));
    let slot = Arc::new(Mutex::new(Some(call)));
    let theirs = slot.clone();
    let started = worker::mr_call(
        app,
        move || {
            let call = theirs.lock().ok()?.take()?;
            Some(refugium_view::create::walk_address::run_walk_address(
                call,
                core.as_mut(),
                clock.as_ref(),
                api.as_ref(),
                export.as_ref(),
            ))
        },
        move |app: &AppWindow,
              done: Option<refugium_view::create::walk_address::WalkAddressDone>| {
            if let Some(done) = done {
                let _ = tx.send(done);
            }
            app.global::<RestoreBridge>().invoke_device_ended();
        },
    );
    if started.is_err() {
        c.borrow_mut().dev_running = false;
        if let Some(call) = slot.lock().ok().and_then(|mut s| s.take()) {
            let guard = c.borrow_mut();
            guard.node.with(|n, _| call.abandon(n));
        }
    }
}

/// Push the model's state into `RestoreBridge`, then tell Balance and
/// Receive.
fn refresh(app: &AppWindow, c: &Shared) {
    draw(app, c);
    let listeners: Vec<Rc<dyn Fn()>> = c.borrow().listeners.borrow().clone();
    for l in listeners {
        l();
    }
}

fn draw(app: &AppWindow, c: &Shared) {
    let (weak, again) = (app.as_weak(), c.clone());
    let mut guard = c.borrow_mut();
    let ctl = &mut *guard;
    let b = app.global::<RestoreBridge>();
    // MOH R5 (spec 5.3): d(0) at the session tip, read again when the tip or the card changed.
    ctl.node
        .with_ref(|node: &Node| ctl.model.device_epoch_refresh(node));
    let m = &ctl.model;
    ctl.saved_kits.sync(app, m.saved_public_reference());
    let (drawn, drawn_interrupted) = (&mut ctl.drawn, &mut ctl.drawn_interrupted);
    let (plates, seat_checks) = (&ctl.plates, &ctl.seat_checks);
    ctl.node.with_ref(|node: &Node| {
        let rail: Vec<CrRail> = m
            .rail()
            .into_iter()
            .map(|r| CrRail {
                number: i32::from(r.number),
                numeral: r.numeral.into(),
                status: match m.rail_status(node, r.number) {
                    RailStatus::None => 0,
                    RailStatus::Done => 1,
                    RailStatus::Attention => 2,
                },
                title: r.title.into(),
                open: r.open,
                current: r.current,
                reason: r.reason.unwrap_or_default().into(),
            })
            .collect();
        b.set_rail(ModelRc::new(VecModel::from(rail)));
        b.set_step(i32::from(m.current_step()));
        match m.r2_page(node) {
            refugium_view::restore::r2::R2Page::List { instruction, rows } => {
                b.set_r2_instruction(instruction.into());
                b.set_r2_selected(rows.iter().position(|r| r.selected).map_or(0, |i| i as i32));
                b.set_r2_rows(strings(
                    &rows.into_iter().map(|r| r.label).collect::<Vec<_>>(),
                ));
                b.set_r2_lines(strings::<&str>(&[]));
            }
            refugium_view::restore::r2::R2Page::Form { lines } => {
                b.set_r2_rows(strings::<&str>(&[]));
                b.set_r2_lines(strings(&lines));
            }
            refugium_view::restore::r2::R2Page::Connected => {
                b.set_r2_rows(strings::<&str>(&[]));
                b.set_r2_lines(strings::<&str>(&[]));
            }
        }
        b.set_kicker(refugium_view::restore::texts::kicker(m.current_step()).into());
        b.set_kicker_spoken(refugium_view::restore::texts::kicker_spoken(m.current_step()).into());
        let inputs = m.inputs_gate(node);
        b.set_inputs_enabled(inputs.enabled);
        b.set_inputs_reason(inputs.reason.unwrap_or_default().into());
        b.set_finish_shown(m.held() || m.finish_note().is_some());
        b.set_finish_note(m.finish_note().unwrap_or_default().into());
        b.set_own_key_help(m.own_key_help().unwrap_or_default().into());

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
        b.set_key_entry_count(ps.iter().filter(|p| !p.text.trim().is_empty()).count() as i32);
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
        b.set_seat_entry_count(ss.iter().filter(|p| !p.text.trim().is_empty()).count() as i32);
        sync(seat_checks, ss);
        b.set_step4_continue(m.continue_enabled(4));

        // Step 5.
        let gate = m.check_gate(node);
        b.set_check_enabled(gate.enabled);
        let check_reason = gate.reason.unwrap_or_default();
        b.set_finish_check_reason(check_reason.as_str().into());
        b.set_check_reason(check_reason.into());
        let s = m.step5(node);
        b.set_s5_kind(match s.state {
            Step5State::WaitsForCheck => 0,
            Step5State::Working => 1,
            Step5State::Checked
            | Step5State::NotEveryTied
            | Step5State::NotEverythingCompared
            | Step5State::NothingToWatch => 2,
            Step5State::ExportRefused(_) | Step5State::VerifyRefused(_) => 3,
        });
        b.set_s5_amber(s.state.amber());
        b.set_s5_text(s.text.unwrap_or_default().into());
        b.set_s5_lead(strings(&s.lead));
        b.set_set_id(s.set_id.clone().unwrap_or_default().into());
        b.set_card_digest(s.card_digest.clone().unwrap_or_default().into());
        let panels: Vec<Panel> = s.panels.iter().map(|p| p.shown.panel().clone()).collect();
        // [W3a-E2] Above "Show details": in the amber states, mr's lines that
        // name what was not compared, then verify's last `verify: passed, but `
        // line (all verbatim), and the warning lines of verify's, export's and
        // an interrupted Check's verify panel (UI §4.1.1; no tip note: the tip
        // is the node's).
        let (tie, named) = s
            .lines
            .split_last()
            .map_or(("", &[][..]), |(last, named)| (last.as_str(), named));
        // Before them, the plates of another wallet and the seats no key plate or key record was
        // compared for.
        let named: Vec<&str> = (s.strays.iter().chain(&s.seats).chain(named))
            .map(String::as_str)
            .collect();
        b.set_s5_lines(strings(&named));
        b.set_s5_tie(tie.into());
        // A warning both verify and the export print, or one shown above, once.
        let mut warnings: Vec<String> = Vec::new();
        for w in panels.iter().flat_map(warning_lines) {
            if !s.lines.contains(&w.text) && !warnings.contains(&w.text) {
                warnings.push(w.text);
            }
        }
        if let Some(i) = &s.interrupted {
            warnings.extend(
                warning_lines(i.verify.shown.panel())
                    .into_iter()
                    .map(|w| w.text),
            );
        }
        b.set_s5_warnings(strings(&warnings));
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
        b.set_month_prompt(m.month_prompt().unwrap_or_default().into());
        b.set_month(i32::from(m.month_chosen().0));
        b.set_year(m.month_chosen().1.into());
        b.set_watch_enabled(watch.enabled);
        let offer = m
            .device_offer()
            .filter(|_| m.rail_status(node, 6) == RailStatus::Done);
        b.set_device_offered(offer.is_some());
        b.set_device_line(offer.as_ref().and_then(|o| o.line).unwrap_or("").into());
        b.set_device_primary(offer.as_ref().is_some_and(|o| o.primary));
        b.set_device_shown(offer.as_ref().is_some_and(|o| o.open));
        let dv = m.device_view(node).unwrap_or_default();
        b.set_device_title(dv.title.into());
        b.set_device_text(strings(&dv.text));
        b.set_device_more(dv.more.into());
        b.set_device_rows(ModelRc::new(VecModel::from(
            dv.rows
                .into_iter()
                .map(|r| crate::ui::DeviceRow {
                    spends: r.spends.into(),
                    command: r.command.into(),
                })
                .collect::<Vec<_>>(),
        )));
        b.set_device_guide_line(dv.guide_line.into());
        b.set_device_field(dv.field);
        b.set_device_typed(dv.typed.into());
        b.set_device_lines(strings(&dv.lines));
        b.set_device_buttons(strings(&dv.buttons));
        let missing = m.missing_line(node);
        b.set_missing_line(missing.as_ref().map_or("", |l| l.text.as_str()).into());
        b.set_missing_scan_label(
            missing
                .as_ref()
                .map_or("", |l| l.scan_again.as_str())
                .into(),
        );
        // A month that has not come is refused as soon as it is typed, whatever Watch waits for.
        let watch_reason = watch
            .reason
            .or_else(|| m.month_refusal(node, SystemClock.now()).map(str::to_owned))
            .unwrap_or_default();
        b.set_finish_watch_reason(watch_reason.as_str().into());
        b.set_watch_reason(watch_reason.into());

        // Step 6.
        let s6 = m.step6(node, ctl.clock.since_start());
        b.set_s6_kind(match s6.state {
            Step6State::Ready => 0,
            Step6State::InProgress => 1,
            Step6State::Stopped => 2,
            Step6State::CoreRefused => 3,
            Step6State::Watching => 4,
            Step6State::AddressMismatch => 5,
        });
        b.set_s6_state_name(
            if s6.state == Step6State::Watching {
                restore::WATCHING
            } else {
                ""
            }
            .into(),
        );
        b.set_s6_lines(strings(&s6.lines));
        b.set_s6_rest(rest_block(&s6.lines, false));
        b.set_s6_elapsed(strings(&s6.elapsed));
        let actions: Vec<RsAction> = s6
            .actions
            .iter()
            .map(|a| RsAction {
                label: a.label.into(),
                enabled: a.gate.enabled,
                reason: a.gate.reason.clone().unwrap_or_default().into(),
            })
            .collect();
        b.set_s6_actions(ModelRc::new(VecModel::from(actions)));
        b.set_s6_continue(s6.continue_enabled);
        b.set_s6_continue_reason(s6.continue_reason.unwrap_or_default().into());
        b.set_s6_found(s6.found.clone().unwrap_or_default().into());
        // The elapsed-time display's once-a-minute redraw, while it runs.
        ctl.elapsed
            .keep(m.elapsed_runs(), move || redraw(&weak, &again));
    });
}

fn should_show_check(entry: u8, synced: bool, interrupted: bool, state: Step5State) -> bool {
    (2..=4).contains(&entry) && check_result_visible(synced, interrupted, state)
}

fn check_result_visible(synced: bool, interrupted: bool, state: Step5State) -> bool {
    !synced
        || interrupted
        || matches!(
            state,
            Step5State::Checked
                | Step5State::NotEveryTied
                | Step5State::NotEverythingCompared
                | Step5State::VerifyRefused(_)
                | Step5State::ExportRefused(_)
                | Step5State::NothingToWatch
        )
}

#[test]
fn revalidation_shows_every_refusal_and_an_empty_export() {
    use refugium_view::mr_panel::CallState;
    for state in [
        Step5State::VerifyRefused(CallState::Refused),
        Step5State::ExportRefused(CallState::Refused),
        Step5State::NothingToWatch,
    ] {
        assert!(check_result_visible(true, false, state));
    }
    assert!(!check_result_visible(true, false, Step5State::Working));
    assert!(!check_result_visible(
        true,
        false,
        Step5State::WaitsForCheck
    ));
}

#[test]
fn automatic_check_only_leaves_an_entry_step_for_a_result_or_interruption() {
    use refugium_view::mr_panel::CallState;
    for step in 1..=6 {
        let entering = (2..=4).contains(&step);
        for state in [
            Step5State::ExportRefused(CallState::Refused),
            Step5State::NothingToWatch,
        ] {
            assert_eq!(should_show_check(step, true, false, state), entering);
        }
        assert_eq!(
            should_show_check(step, true, true, Step5State::WaitsForCheck),
            entering
        );
        assert_eq!(
            should_show_check(step, false, false, Step5State::WaitsForCheck),
            entering
        );
        assert!(!should_show_check(
            step,
            true,
            false,
            Step5State::WaitsForCheck
        ));
    }
}
