//! Save and load v0, the bridge (plan_gui_save_load_v0, P1c): binds
//! refugium-view's `saveload` models (the Save and Open dialogs, the session's
//! open file and its save line, the close question) to `SaveLoadBridge`. Every
//! rule and text is the models'; this module converts, forwards and starts the
//! jobs. Create, open and later saves run on a worker thread
//! ([`worker::spawn_blocking`]), never on the event loop, and come back
//! through a channel and `SaveLoadBridge.job-ended`, as a Mint does.
//!
//! The autosave's one-shot is `round_timers::AutosaveDelay`; this module
//! starts it on the first due change of Create's draft.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::mpsc::{Receiver, Sender, channel};

use refugium_view::restore::RestoreModel;
use refugium_view::restore::session_network;
use refugium_view::saveload::file::{self, CreateError, OpenError, OpenFile, SaveServices};
use refugium_view::saveload::format::{KIND_CHAIN_READ, KIND_GRID_SETTINGS};
use refugium_view::saveload::items::ItemRow;
use refugium_view::saveload::model::{
    Closing, ContinueDone, NewWork, OpenDialog, SaveDialog, SaveDone, SaveLine, SaveSession, Then,
    close_question_with, dashboard_eyebrow, file_line, header_close_question_minting,
    header_close_question_with, holds_work, window_title, work_on_restore,
};
use refugium_view::saveload::texts;
use slint::{CloseRequestResponse, ComponentHandle, ModelRc, VecModel};

use crate::create_round::{Ctl, Shared, refresh};
use crate::restore_round::RestoreHandle;
use crate::round_timers::AutosaveDelay;
use crate::ui::{
    AppWindow, CreateBridge, RestoreBridge, RoundBridge, Route, SaveLoadBridge, ShellBridge,
    SlItemRow,
};
use crate::{diag, worker};

mod overview;
pub(crate) use overview::refuge_removed;

/// What a worker thread hands back.
pub(crate) enum JobDone {
    Create(Result<OpenFile, CreateError>),
    Open(Result<OpenFile, OpenError>),
    Save(SaveDone),
    /// The save a Close does first (SL-9).
    Close(SaveDone),
    /// The question's Continue: the Mint's call made again (SL-11).
    Continue(ContinueDone),
    /// A kits record save (spec 5.4).
    Kits(SaveDone),
    /// The save of a record of this kind that the app writes by itself (SPEC_no_trace 4.7).
    Own(u16, SaveDone),
}

/// What a question's "Save" goes on to do once everything it counts is saved (SL-5, SL-6).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum After {
    /// The window closes.
    CloseWindow,
    /// The file closes and the Open dialog shows.
    OpenAnother,
    /// The open item ends as a header Close ends it (SL-9): the failed header Close's question.
    EndItem,
    /// The file closes and new work starts (FIX D4): the New question's Save.
    StartNew(NewWork),
}

/// Create's save state: the services, the session (the open file), the two
/// dialogs, the autosave timer and the jobs' channel.
pub(crate) struct SaveState {
    /// Shared with the bridge's pure callback, which may run while the
    /// controller is borrowed.
    svc: Rc<RefCell<SaveServices>>,
    pub(crate) session: SaveSession,
    save_dialog: Option<SaveDialog>,
    open_dialog: Option<OpenDialog>,
    /// The overview's per-refuge state: the refuge whose Delete asked FH-17, and the rows,
    /// check lines and choices last pushed to the bridge (so a redraw keeps a field's focus).
    ov: overview::Ov,
    timer: AutosaveDelay,
    tx: Sender<JobDone>,
    rx: Receiver<JobDone>,
    /// Jobs started and not yet drained.
    jobs: u32,
    /// A later save runs (the session holds the file on the worker).
    saving: bool,
    save_not_started: bool,
    /// A window close waits for the running save and the due save.
    closing: bool,
    /// The header Close waits for the running save.
    closing_item: bool,
    /// The list row whose Delete asked T22.
    delete_row: Option<usize>,
    /// The rows last pushed to the bridge.
    list_drawn: Option<Vec<ItemRow>>,
    /// The Kits page.
    pub(crate) kits: crate::kits_round::Kits,
    /// The round's Restore, once the shell has installed it (SL-10).
    restore: Option<RestoreHandle>,
    /// The open Save dialog was opened from Restore's screen.
    save_from_restore: bool,
    /// A question's Save runs: what follows once everything it counts is saved. The question
    /// is out of the way while this is set.
    after: Option<After>,
    /// A save job of that Save ended and its result is not yet judged.
    judge: bool,
    /// "Open saved work" (`Then::Open`) or a start screen's New (`Then::New`) waits for a
    /// running save and writes the due save before it asks.
    opening: Option<Then>,
    /// The open Save dialog is the Save as dialog (FIX D5).
    save_as: bool,
    /// Save as was pressed while a save ran: it presses again when that save ends.
    save_as_waiting: bool,
    /// The failure of the Save a question started, for the question's message line.
    question_message: String,
    /// The close question was asked by a failed header Close (SL-9): its Save and Close without
    /// saving end the item, never the window. The window's own close clears it.
    from_header: bool,
    /// SH-5: "Approve and start sitting" was pressed with no save file open: the Save dialog came
    /// first, and the approval goes on once the save succeeds (RF-G10 when it is cancelled).
    pub(crate) approve_after_save: bool,
    /// MOH A5: Export was pressed on a preset route with no save file open: the Save dialog came
    /// first, and the export goes on once the save succeeds (nothing is exported when cancelled).
    pub(crate) export_after_save: bool,
    /// MOH R4: "Watch this Refugium" was pressed on Restore with no save file open: A5's Save
    /// dialog came first, and the watch goes on once the save succeeds (nothing is created when
    /// it is cancelled).
    pub(crate) watch_after_save: bool,
    /// The kinds of the app's own records that are not tried again: their save failed.
    own_tried: Vec<u16>,
    /// The kinds saved for the closing that waits: each is saved once for one closing.
    own_closed: Vec<u16>,
    /// What was read from the chain when an own save was last looked for ([`LocalWallet::revision`]).
    ///
    /// [`LocalWallet::revision`]: refugium_view::local::LocalWallet::revision
    own_seen: Option<u64>,
    /// How often the grid's settings had changed then ([`crate::grid_round::changes`]).
    own_grid: u64,
    /// Whether a run was in progress then.
    own_reading: bool,
}

impl SaveState {
    /// Whether the Save dialog makes its file now. An autosave into the open file waits for it:
    /// after Save as the new file is the open one.
    fn dialog_saves(&self) -> bool {
        self.save_dialog.as_ref().is_some_and(SaveDialog::busy)
    }

    /// Whether a save runs.
    pub(crate) fn is_saving(&self) -> bool {
        self.saving
    }

    /// Whether any job of the save screens runs: a dialog's save (Save as) is one that
    /// [`SaveState::is_saving`] does not count.
    pub(crate) fn job_runs(&self) -> bool {
        self.jobs > 0
    }

    /// Whether a closing, of the item or of the window, or an opening waits for a save.
    fn ends(&self) -> bool {
        self.closing_item || self.closing || self.opening.is_some() || self.after.is_some()
    }

    /// The save services.s clock and random source, which the Kits page uses too.
    pub(crate) fn clock_and_random(
        &self,
    ) -> (
        std::sync::Arc<dyn refugium_view::saveload::file::Clock>,
        std::sync::Arc<dyn refugium_view::saveload::file::Random>,
    ) {
        let svc = self.svc.borrow();
        (svc.clock.clone(), svc.random.clone())
    }

    /// The round's Restore, once the shell has installed it (Create's finish gives it inputs).
    pub(crate) fn restore_handle(&self) -> Option<RestoreHandle> {
        self.restore.clone()
    }

    /// The limit on Receive of `card` at refuge `refuge`, from the open file's saved items.
    pub(crate) fn receive_limit(
        &self,
        card: &[String],
        refuge: usize,
        epoch: u64,
    ) -> Option<refugium_view::create::walk::ReceiveNote> {
        self.session.receive_limit(card, refuge, epoch)
    }

    /// E18 and E17 for `card` from the open file's saved kits record.
    pub(crate) fn receive_gate(&self, card: &[String]) -> Option<(bool, String)> {
        self.session.receive_gate(card)
    }

    /// W2-V-07 for a Receive read of `card`, from the open file's saved minted items.
    pub(crate) fn receive_warnings(&self, card: &[String]) -> Vec<String> {
        self.session.receive_warnings(card)
    }

    pub(crate) fn new() -> Self {
        let (tx, rx) = channel();
        SaveState {
            svc: Rc::new(RefCell::new(SaveServices::production())),
            session: SaveSession::new(),
            save_dialog: None,
            open_dialog: None,
            ov: overview::Ov::default(),
            timer: AutosaveDelay::default(),
            tx,
            rx,
            jobs: 0,
            saving: false,
            save_not_started: false,
            closing: false,
            closing_item: false,
            delete_row: None,
            list_drawn: None,
            restore: None,
            save_from_restore: false,
            kits: Default::default(),
            after: None,
            judge: false,
            opening: None,
            save_as: false,
            save_as_waiting: false,
            question_message: String::new(),
            from_header: false,
            approve_after_save: false,
            export_after_save: false,
            watch_after_save: false,
            own_tried: Vec::new(),
            own_closed: Vec::new(),
            own_seen: None,
            own_grid: 0,
            own_reading: false,
        }
    }

    /// A closing begins, or another item is open: each record of the app's own is tried anew.
    fn own_begins(&mut self) {
        self.own_tried.clear();
        self.own_closed.clear();
    }

    /// Whether a question's Save runs, so the question stays out of the way.
    pub(crate) fn question_hidden(&self) -> bool {
        self.after.is_some()
    }

    /// The failure of the Save a question started, for its message line.
    pub(crate) fn question_message(&self) -> &str {
        &self.question_message
    }

    /// The close question's "Go back" (or a new question): no failure text is left over.
    pub(crate) fn clear_question_message(&mut self) {
        self.question_message.clear();
    }

    /// The refusal text when an export's `path` must not be written (SL-6 "Exports and the open
    /// file"): T29, T49 or T50.
    pub(crate) fn export_refused(&self, path: &std::path::Path) -> Option<String> {
        file::export_refusal(&*self.svc.borrow().ops, path)
    }

    /// Replace the services (tests give their own).
    pub(crate) fn set_services(&self, services: SaveServices) {
        *self.svc.borrow_mut() = services;
    }
}

/// Run `f` with the Restore model; a scratch one before the shell has installed Restore.
fn with_restore<R>(restore: &Option<RestoreHandle>, f: impl FnOnce(&mut RestoreModel) -> R) -> R {
    match restore {
        Some(h) => h.with_model_mut(f),
        None => f(&mut RestoreModel::new()),
    }
}

/// A save job's thread did not start: the open file went with the job (its lock is released), and
/// the session starts over with no file.
fn file_lost(c: &Shared) {
    let mut ctl = c.borrow_mut();
    ctl.save.saving = false;
    let before = ctl.save.session.item_key();
    ctl.save.session.close();
    ctl.drop_chooser_answers();
    if let Some(r) = &ctl.save.restore {
        r.set_item(before.as_ref(), None);
    }
}

/// Redraw Restore after the save state changed what it holds.
fn redraw_restore(app: &AppWindow, c: &Shared) {
    let restore = c.borrow().save.restore.clone();
    if let Some(h) = restore {
        h.redraw(app);
    }
}

/// Whether the window shows Restore's screen.
fn on_restore_screen(app: &AppWindow) -> bool {
    app.global::<ShellBridge>().get_route() == Route::Restore
}

/// Give Create's save state Restore's model, and follow its changes: the save
/// line, the autosave and the finishing (SL-10).
pub(crate) fn attach_restore(app: &AppWindow, c: &Shared, restore: &RestoreHandle) {
    c.borrow_mut().save.restore = Some(restore.clone());
    let source = Rc::downgrade(c);
    restore.set_held_source(Rc::new(move || {
        source.upgrade().map_or((None, None), |c| {
            let ctl = c.borrow();
            let session = &ctl.save.session;
            (session.held_record(KIND_CHAIN_READ), session.item_key())
        })
    }));
    crate::kits_round::wire(app, c);
    let (w, weak) = (app.as_weak(), Rc::downgrade(c));
    restore.on_change(Rc::new(move || {
        if let (Some(app), Some(c)) = (w.upgrade(), weak.upgrade()) {
            after_refresh(&app, &c);
        }
    }));
}

/// Install the bridge's callbacks and fixed texts.
pub(crate) fn wire(app: &AppWindow, ctl: &Shared) {
    let b = app.global::<SaveLoadBridge>();
    b.set_save_warning(texts::T3.into());
    b.set_save_reason(texts::T4.into());
    b.set_open_reason(texts::T9.into());

    overview::wire(app, ctl);
    let svc = ctl.borrow().save.svc.clone();
    b.on_names_a_file(move |text| {
        let mut probe = SaveDialog::new(&svc.borrow());
        probe.set_path(&text);
        probe.save_enabled()
    });
    let svc = ctl.borrow().save.svc.clone();
    b.on_save_to_warning(move |text| {
        let mut probe = SaveDialog::new(&svc.borrow());
        probe.set_path(&text);
        probe.synced_warning().unwrap_or_default().into()
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_save_edited(move || {
        if let Some(app) = w.upgrade()
            && let Some(d) = c.borrow_mut().save.save_dialog.as_mut()
            && d.edited()
        {
            app.global::<SaveLoadBridge>().set_save_message("".into());
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_open_edited(move || {
        if let Some(app) = w.upgrade()
            && let Some(d) = c.borrow_mut().save.open_dialog.as_mut()
            && d.edited()
        {
            app.global::<SaveLoadBridge>().set_open_message("".into());
        }
    });
    b.on_password_warning(|text| {
        SaveDialog::weak_warning_for(text.as_str(), session_network())
            .unwrap_or_default()
            .into()
    });

    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_watch_save_first(move || {
        if let Some(app) = w.upgrade() {
            save_first_for_watch(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_header_save(move || {
        if let Some(app) = w.upgrade() {
            header_save(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_open_saved_work(move || {
        if let Some(app) = w.upgrade() {
            open_saved_work(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_save_press(move || {
        if let Some(app) = w.upgrade() {
            save_press(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_save_cancel(move || {
        if let Some(app) = w.upgrade() {
            let cancelled_approve;
            {
                let mut ctl = c.borrow_mut();
                ctl.save.save_dialog = None;
                ctl.save.save_as = false;
                ctl.save.save_as_waiting = false;
                // A question's Save was cancelled: the question shows again, nothing written.
                ctl.save.after = None;
                cancelled_approve = std::mem::take(&mut ctl.save.approve_after_save);
                ctl.save.export_after_save = false;
                ctl.save.watch_after_save = false;
            }
            clear_save_fields(&app);
            app.global::<SaveLoadBridge>().set_save_open(false);
            if cancelled_approve {
                app.global::<CreateBridge>()
                    .set_offline_message(texts::RF_G10.into());
            }
            refresh(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_open_press(move || {
        if let Some(app) = w.upgrade() {
            open_press(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_open_in_restore(move || {
        if let Some(app) = w.upgrade() {
            open_press_as(&app, &c, true);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_open_cancel(move || {
        if let Some(app) = w.upgrade() {
            c.borrow_mut().save.open_dialog = None;
            clear_open_fields(&app);
            app.global::<SaveLoadBridge>().set_open_open(false);
            refresh(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_open_start_new(move || {
        // SH-0: the RF-G9 dialog's "Start a new Refugium": the dialog goes, Create opens at Start.
        if let Some(app) = w.upgrade() {
            c.borrow_mut().save.open_dialog = None;
            clear_open_fields(&app);
            app.global::<SaveLoadBridge>().set_open_open(false);
            refresh(&app, &c);
            app.global::<SaveLoadBridge>().invoke_start_create();
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_job_ended(move || {
        if let Some(app) = w.upgrade() {
            jobs_ended(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_header_close(move || {
        if let Some(app) = w.upgrade() {
            c.borrow_mut().save.own_begins();
            close_item(&app, &c, false);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_mint_save(move || {
        if let Some(app) = w.upgrade() {
            // T24's Save is the first-save flow for Create's work, whatever
            // screen T24 shows over; the question closes (SL-11).
            c.borrow_mut().save.session.mint_not_now();
            header_save_for(&app, &c, false);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_mint_not_now(move || {
        if let Some(app) = w.upgrade() {
            c.borrow_mut().save.session.mint_not_now();
            refresh(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_reopen_continue(move || {
        if let Some(app) = w.upgrade() {
            reopen_continue(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_reopen_restore(move || {
        if let Some(app) = w.upgrade() {
            reopen_restore(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_reopen_back(move || {
        if let Some(app) = w.upgrade() {
            c.borrow_mut().save.session.reopen_go_back();
            refresh(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_open_question_save(move || {
        if let Some(app) = w.upgrade() {
            let then = c.borrow().save.session.open_question_then();
            let after = match then {
                Some(Then::New(what)) => After::StartNew(what),
                _ => After::OpenAnother,
            };
            save_then(&app, &c, after);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_open_question_close(move || {
        if let Some(app) = w.upgrade() {
            let then = c.borrow().save.session.open_question_then();
            if matches!(then, Some(Then::New(_))) {
                close_and_start(&app, &c);
            } else {
                close_and_open(&app, &c);
            }
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_start_create(move || {
        if let Some(app) = w.upgrade() {
            start_new(&app, &c, NewWork::Create);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_start_restore(move || {
        if let Some(app) = w.upgrade() {
            start_new(&app, &c, NewWork::Restore);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_return_to_work(move || {
        if let Some(app) = w.upgrade() {
            return_to_work(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_header_save_as(move || {
        if let Some(app) = w.upgrade() {
            header_save_as(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_open_question_back(move || {
        if let Some(app) = w.upgrade() {
            {
                let mut ctl = c.borrow_mut();
                ctl.save.session.open_question_back();
                ctl.save.clear_question_message();
            }
            refresh(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_list_open_item(move |i| {
        if let Some(app) = w.upgrade() {
            list_open_item(&app, &c, i);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_list_delete(move |i| {
        if let Some(app) = w.upgrade() {
            {
                let mut ctl = c.borrow_mut();
                let row = usize::try_from(i).ok();
                ctl.save.delete_row =
                    row.filter(|r| ctl.save.session.delete_question(*r).is_some());
            }
            refresh(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_delete_cancel(move || {
        if let Some(app) = w.upgrade() {
            c.borrow_mut().save.delete_row = None;
            refresh(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_delete_confirm(move || {
        if let Some(app) = w.upgrade() {
            delete_confirm(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_list_go_back(move || {
        if let Some(app) = w.upgrade() {
            {
                let mut ctl = c.borrow_mut();
                ctl.save.delete_row = None;
                ctl.save.session.list_go_back();
            }
            refresh(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_list_open_another(move || {
        if let Some(app) = w.upgrade() {
            {
                let mut guard = c.borrow_mut();
                let ctl = &mut *guard;
                ctl.save.delete_row = None;
                let svc = ctl.save.svc.borrow().clone();
                if let Some(dialog) = ctl.save.session.list_open_another(&svc) {
                    install_open_dialog(&app, ctl, dialog);
                }
            }
            refresh(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_left_start(move || {
        // Leaving the start screen clears a closed list's T20 (SL-5), also on the bridge: the
        // start screen shows the bridge's text when it comes back.
        if let Ok(mut ctl) = c.try_borrow_mut() {
            ctl.save.session.leave_start();
        }
        if let Some(app) = w.upgrade() {
            app.global::<SaveLoadBridge>().set_open_refusal("".into());
        }
    });
}

fn clear_save_fields(app: &AppWindow) {
    let b = app.global::<SaveLoadBridge>();
    b.set_save_password("".into());
    b.set_save_again("".into());
}

fn clear_open_fields(app: &AppWindow) {
    app.global::<SaveLoadBridge>().set_open_password("".into());
}

/// Push the save line, the dialogs' message lines and the autosave timer
/// after every redraw of Create.
pub(crate) fn after_refresh(app: &AppWindow, c: &Shared) {
    {
        let Ok(mut guard) = c.try_borrow_mut() else {
            return;
        };
        push_state(app, c, &mut guard);
    }
    start_finish(app, c);
    crate::kits_round::sync(app, c);
}

/// The saves a screen's state starts at once: the Restore draft at Watching
/// becomes a finished setup (SL-10); a Minted card becomes one too (SL-11).
fn start_finish(app: &AppWindow, c: &Shared) {
    let restore = c.borrow().save.restore.clone();
    let watching = restore.as_ref().and_then(|r| r.watching_set_id());
    let job = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        if ctl.save.saving {
            return;
        }
        let finish = match (&restore, watching) {
            (Some(r), Some(set_id)) => {
                r.with_model_mut(|m| ctl.save.session.begin_finish(m, &set_id))
            }
            _ => None,
        };
        let job = finish
            .or_else(|| with_restore(&restore, |r| ctl.save.session.begin_minted(&ctl.model, r)));
        ctl.save.saving = job.is_some();
        job
    };
    if let Some(job) = job
        && !spawn_write(app, c, move || JobDone::Save(job.run()))
    {
        file_lost(c);
    }
}

fn push_state(app: &AppWindow, c: &Shared, ctl: &mut Ctl) {
    let b = app.global::<SaveLoadBridge>();
    ctl.save.session.note_create(&ctl.model);
    let restore = ctl.save.restore.clone();
    let on_restore = on_restore_screen(app);
    let line = with_restore(&restore, |r| {
        ctl.save.session.save_line_with(on_restore, &ctl.model, r)
    });
    if line.text().is_none() {
        ctl.save.save_not_started = false;
    }
    b.set_save_line(if ctl.save.save_not_started {
        texts::SAVE_NOT_STARTED.into()
    } else {
        line.text().unwrap_or_default().into()
    });
    // One Refugium per file: the title, the file line, whether work is held, the Save as
    // dialog's first line, the list's first line and the question's first button.
    with_restore(&restore, |r| {
        b.set_window_title(
            with_live_preview_marker(
                window_title(&ctl.model, r, &ctl.save.session),
                option_env!("MR_GUI_LIVE_PREVIEW").is_some(),
            )
            .into(),
        );
        b.set_file_line(file_line(&ctl.model, r, &ctl.save.session).into());
        b.set_dashboard_eyebrow(dashboard_eyebrow(&ctl.save.session).into());
        b.set_work_held(holds_work(&ctl.model, r, &ctl.save.session));
    });
    b.set_save_intro(
        if ctl.save.approve_after_save && ctl.save.save_dialog.is_some() {
            texts::SAVE_FIRST_TITLE.to_owned()
        } else if ctl.save.save_as && ctl.save.save_dialog.is_some() {
            ctl.save.session.save_as_intro()
        } else {
            String::new()
        }
        .into(),
    );
    b.set_list_intro(ctl.save.session.list_intro().unwrap_or_default().into());
    b.set_open_question_go_label(
        match ctl.save.session.open_question_then() {
            Some(Then::New(_)) => texts::LABEL_CLOSE_AND_START,
            _ => "Close and open",
        }
        .into(),
    );
    // After a Delete found the file changed (the list closed), T20 shows under the button.
    let session = &ctl.save.session;
    let refusal = session
        .list()
        .is_none()
        .then(|| session.list_message())
        .flatten();
    b.set_open_refusal(refusal.unwrap_or_default().into());
    b.set_file_open(session.is_open());
    // The close-and-open question; out of the way while its Save runs.
    let shown = !ctl.save.question_hidden();
    b.set_open_question(
        if !shown {
            None
        } else if minting(ctl) {
            session.open_question_minting(&ctl.model)
        } else {
            session.open_question().map(str::to_owned)
        }
        .unwrap_or_default()
        .into(),
    );
    let another = with_restore(&restore, |r| session.another_card_line(r));
    app.global::<crate::ui::RestoreBridge>()
        .set_another_card(another.unwrap_or_default().into());
    b.set_open_question_saved(session.open_question_saved());
    b.set_open_question_message(if shown {
        ctl.save.question_message.as_str().into()
    } else {
        "".into()
    });
    b.set_list_message(
        session
            .list()
            .and(session.list_message())
            .unwrap_or_default()
            .into(),
    );
    b.set_mint_warning(session.mint_warning().unwrap_or_default().into());
    b.set_mint_question(session.mint_question(&ctl.model).unwrap_or_default().into());
    b.set_reopen_question(session.reopen_question().unwrap_or_default().into());
    b.set_reopen_continue_label(session.reopen_continue_label().unwrap_or_default().into());
    b.set_reopen_message(session.reopen_message().unwrap_or_default().into());
    let buttons = session.reopen_buttons();
    b.set_reopen_continue_enabled(buttons.continue_enabled);
    b.set_reopen_restore_enabled(buttons.restore_enabled);
    b.set_reopen_back_enabled(buttons.back_enabled);
    // H-2: Back waits exactly while Continue's call runs (`reopen_buttons`).
    let mut open_busy = false;
    let reopen_busy = session.reopen_question().is_some() && !buttons.back_enabled;
    b.set_reopen_busy(reopen_busy);
    let asked = ctl.save.delete_row.and_then(|r| session.delete_question(r));
    if asked.is_none() {
        ctl.save.delete_row = None;
    }
    b.set_delete_question(asked.unwrap_or_default().into());
    draw_list(&b, &mut ctl.save);
    overview::push(app, ctl);
    if let Some(d) = &ctl.save.save_dialog {
        if ctl.save.save_as_waiting {
            // Save as waits for the save that runs (D5): T7 shows, the buttons wait.
            b.set_save_message(texts::T7.into());
            b.set_save_busy(true);
        } else {
            b.set_save_message(d.message().unwrap_or_default().into());
            b.set_save_busy(d.busy());
        }
    }
    if let Some(d) = &ctl.save.open_dialog {
        b.set_open_message(d.message().unwrap_or_default().into());
        b.set_open_old_draft(
            d.message() == Some(texts::RF_G9) || d.message() == Some(texts::RF_G9B),
        );
        b.set_open_restore_offered(d.restore_offered());
        b.set_open_busy(d.busy());
        open_busy = d.busy();
    }
    if reopen_busy || open_busy {
        // Open's job is no mr call, so nothing else has set the line.
        app.global::<RoundBridge>()
            .set_working_text(refugium_view::mr_panel::WORKING.into());
    }
    // The first due change starts the timer; changes after it wait for it.
    let due = with_restore(&restore, |r| {
        ctl.save.session.autosave_due_with(&ctl.model, r)
    });
    let free = !ctl.save.saving && !ctl.save.dialog_saves() && !ctl.save.timer.running();
    if free && (due || own_waits(ctl)) {
        let (w, weak_ctl) = (app.as_weak(), Rc::downgrade(c));
        ctl.save.timer.start(move || {
            autosave(&w, &weak_ctl);
        });
    }
}

/// Whether a record of the app's own is due, asked once for each change of what was read or of the
/// grid's settings.
fn own_waits(ctl: &mut Ctl) -> bool {
    let (revision, reading) = with_restore(&ctl.save.restore, |r| {
        (r.local_wallet().revision(), r.run_in_progress())
    });
    let save = &mut ctl.save;
    if std::mem::replace(&mut save.own_reading, reading) && !reading {
        // A run has ended.
        save.own_seen = None;
        save.own_tried.clear();
    }
    let changes = crate::grid_round::changes();
    let grid = std::mem::replace(&mut save.own_grid, changes) != changes;
    if grid {
        save.own_tried.clear();
    }
    if save.own_seen.replace(revision) == Some(revision) && !grid {
        return false;
    }
    own_due(ctl, false).is_some()
}

/// The record that the app itself has to write into the open item, and its kind. While a run
/// reads, a long part of it only, unless the item or the window closes (`closing`).
fn own_due(ctl: &Ctl, closing: bool) -> Option<(u16, Vec<u8>)> {
    let save = &ctl.save;
    let item = save.session.item_key()?;
    if save.job_runs() || save.saving || save.session.save_failed() || save.session.is_read_only() {
        return None;
    }
    let chain_read = |r: &RestoreModel| {
        let held = save.session.held_record(KIND_CHAIN_READ);
        let reading = !closing && r.run_in_progress();
        (r.local_wallet()).due_for(&item, held.as_deref(), reading)
    };
    let (new_file, read) = with_restore(&save.restore, |r| {
        let new_file = save.session.new_file_needed(&ctl.model, r).is_some();
        (new_file, chain_read(r))
    });
    if new_file {
        return None;
    }
    let tried = |kind| save.own_tried.contains(&kind) || closing && save.own_closed.contains(&kind);
    if let Some(data) = read.filter(|_| !tried(KIND_CHAIN_READ)) {
        return Some((KIND_CHAIN_READ, data));
    }
    if tried(KIND_GRID_SETTINGS) {
        return None;
    }
    // The grid's settings are the item's own only when the Refugium shown is Restore's or the
    // minted card's.
    let shown = crate::grid_round::set_id()?;
    let restored = save.restore.as_ref().and_then(|r| r.set_id());
    let minted = ctl.model.minted().map(|m| &m.set_id);
    if restored.as_ref() != Some(&shown) && minted != Some(&shown) {
        return None;
    }
    let held = save.session.held_record(KIND_GRID_SETTINGS);
    crate::grid_round::due(held.as_deref()).map(|data| (KIND_GRID_SETTINGS, data))
}

/// Start the save of the app's own record that is due. `None`: none is; `Some(false)`: the thread
/// did not start, and the file is lost to the session.
fn own_save(app: &AppWindow, c: &Shared, closing: bool) -> Option<bool> {
    let (kind, job) = {
        let mut ctl = c.borrow_mut();
        let (kind, data) = own_due(&ctl, closing)?;
        let job = ctl.save.session.begin_record(kind, data)?;
        ctl.save.saving = true;
        (kind, job)
    };
    let started = spawn_write(app, c, move || JobDone::Own(kind, job.run()));
    if !started {
        file_lost(c);
    }
    Some(started)
}

/// First in every closing: the app's own record, before a save that can end the item. `true`: the
/// caller ends nothing now; the job's end goes on with the same step.
fn own_save_first(app: &AppWindow, c: &Shared) -> bool {
    let Some(started) = own_save(app, c, true) else {
        return false;
    };
    if !started {
        // Nothing ends: the work is on the screen, and the save line says that no save ran.
        let mut ctl = c.borrow_mut();
        ctl.save.closing_item = false;
        ctl.save.closing = false;
        ctl.save.opening = None;
        ctl.save.after = None;
    }
    refresh(app, c);
    true
}

/// Push the list's rows to the bridge when they changed.
fn draw_list(b: &SaveLoadBridge<'_>, save: &mut SaveState) {
    let rows = save.session.list().map(<[ItemRow]>::to_vec);
    if rows != save.list_drawn {
        let shown: Vec<SlItemRow> = rows
            .iter()
            .flatten()
            .map(|r| SlItemRow {
                name: r.name.as_str().into(),
                kind: r.kind.into(),
                step: r.step.as_deref().unwrap_or_default().into(),
                last_saved: r.last_saved.as_str().into(),
                deletable: r.deletable,
            })
            .collect();
        b.set_list_rows(ModelRc::new(VecModel::from(shown)));
        save.list_drawn = rows;
    }
    b.set_list_open(save.list_drawn.is_some());
}

fn autosave(w: &slint::Weak<AppWindow>, c: &Weak<RefCell<Ctl>>) {
    let (Some(app), Some(c)) = (w.upgrade(), c.upgrade()) else {
        return;
    };
    // A timer armed before a failed save does not retry the same draft (SL-7).
    let due = {
        let ctl = c.borrow();
        !ctl.save.dialog_saves()
            && with_restore(&ctl.save.restore, |r| {
                ctl.save.session.autosave_due_with(&ctl.model, r)
            })
    };
    if due && start_save(&app, &c) || own_save(&app, &c, false).is_some() {
        refresh(&app, &c);
    }
}

/// Start a later save of the current draft, unless one runs or no file is
/// open. `true` when a job started.
fn start_save(app: &AppWindow, c: &Shared) -> bool {
    let job = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        if ctl.save.saving {
            return false;
        }
        let restore = ctl.save.restore.clone();
        let job = with_restore(&restore, |r| {
            ctl.save.session.begin_save_with(&ctl.model, r)
        });
        ctl.save.saving = job.is_some();
        job
    };
    let Some(job) = job else {
        return false;
    };
    if spawn_write(app, c, move || JobDone::Save(job.run())) {
        return true;
    }
    // The thread did not start: the file went with the job (its lock is
    // released); the session starts over.
    file_lost(c);
    false
}

/// Start the save of the Kits page.s record, unless a save runs or no file takes it. `true` when
/// a job started; its result goes to [`crate::kits_round::saved`].
pub(crate) fn start_kits_save(app: &AppWindow, c: &Shared, record: Vec<u8>) -> bool {
    let job = {
        let mut ctl = c.borrow_mut();
        if ctl.save.saving {
            return false;
        }
        let job = ctl.save.session.begin_kits(record);
        ctl.save.saving = job.is_some();
        job
    };
    let Some(job) = job else {
        return false;
    };
    if spawn_write(app, c, move || JobDone::Kits(job.run())) {
        return true;
    }
    // The thread did not start: the file went with the job (its lock is released); the session
    // starts over.
    file_lost(c);
    false
}

/// Close: any due save is written first (a running save is waited for), then
/// the item ends and the start screen shows; a failed save ends nothing. While a Mint runs for the
/// item it asks first, unless the question was answered (`told`).
fn close_item(app: &AppWindow, c: &Shared, told: bool) {
    let saving = {
        let mut ctl = c.borrow_mut();
        ctl.save.closing_item = true;
        ctl.save.saving
    };
    if saving || own_save_first(app, c) {
        return;
    }
    let mut asks = false;
    let job = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        ctl.save.closing_item = false;
        let restore = ctl.save.restore.clone();
        let stops = !told && minting(ctl) && !ctl.save.session.item_on_restore();
        let closing = if stops {
            Closing::Asks
        } else {
            with_restore(&restore, |r| {
                ctl.save.session.press_close_with(&mut ctl.model, r)
            })
        };
        match closing {
            Closing::Ended => None,
            Closing::Asks => {
                asks = true;
                None
            }
            Closing::Save(job) => {
                ctl.save.saving = true;
                Some(job)
            }
        }
    };
    if asks {
        // D3: work the file cannot take (D6, D8) is asked about, never dropped.
        ask_after_failed_close(app, c);
        refresh(app, c);
        return;
    }
    let Some(job) = job else {
        item_ended(app, c);
        return;
    };
    if !spawn_write(app, c, move || JobDone::Close(job.run())) {
        // The thread did not start: the file went with the job (its lock is
        // released); the session starts over.
        file_lost(c);
    }
    refresh(app, c);
}

/// The item ended and Create is fresh: the start screen.
fn item_ended(app: &AppWindow, c: &Shared) {
    c.borrow_mut().save.save_not_started = false;
    c.borrow_mut().save.own_begins();
    crate::kits_round::item_changed(app, c);
    c.borrow_mut().drop_chooser_answers();
    app.invoke_switch_profile();
    redraw_restore(app, c);
    refresh(app, c);
}

/// The list's "Open" on row `i`: that draft is in Create.
fn list_open_item(app: &AppWindow, c: &Shared, i: i32) {
    let opened = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let restore = ctl.save.restore.clone();
        usize::try_from(i).is_ok_and(|row| {
            with_restore(&restore, |r| {
                ctl.save.session.open_item_with(row, &mut ctl.model, r)
            })
        })
    };
    if opened {
        show_opened_item(app, c);
    }
    refresh(app, c);
}

/// An item was opened: its screen shows. A Restore item opens Restore where it
/// was saved, not at its first step, so Restore's `opened` is not called.
fn show_opened_item(app: &AppWindow, c: &Shared) {
    show_opened(app, c, true);
}

/// `show_opened_item`; `dashboard` false for T30's "Open in Restore".
fn show_opened(app: &AppWindow, c: &Shared, dashboard: bool) {
    crate::grid_round::item_opened(c.borrow().save.session.held_record(KIND_GRID_SETTINGS));
    c.borrow_mut().save.save_not_started = false;
    c.borrow_mut().save.own_begins();
    crate::kits_round::item_changed(app, c);
    c.borrow_mut().drop_chooser_answers();
    {
        // Another window or computer may have written the item's record since: it counts, and not
        // what is in memory from an earlier opening.
        let ctl = c.borrow();
        if ctl.save.session.held_record(KIND_CHAIN_READ).is_some() {
            with_restore(&ctl.save.restore, |r| r.local_wallet().clear());
        }
    }
    let on_restore = c.borrow().save.session.item_on_restore();
    let ready_setup = {
        let ctl = c.borrow();
        let restore = ctl.save.restore.clone();
        ctl.save.session.item_is_setup_on_restore()
            && with_restore(&restore, |r| r.current_step()) == 5
    };
    if ready_setup {
        let restore = c.borrow().save.restore_handle();
        if restore.is_some_and(|h| h.open_saved_wallet(app)) {
            return;
        }
    }
    if ready_setup && dashboard {
        app.global::<ShellBridge>()
            .invoke_navigate(Route::Dashboard);
        redraw_restore(app, c);
    } else if on_restore {
        app.global::<ShellBridge>().invoke_navigate(Route::Restore);
        redraw_restore(app, c);
    } else {
        app.global::<ShellBridge>()
            .invoke_navigate(Route::CreateSetup);
        crate::create_round::sitting::arm_watch(app, c);
        crate::create_round::start_due_path_call(app, c);
    }
}

/// The question's "Continue at <step>": the Mint's call made again on a worker thread
/// with the codec's stack, with no node call (SL-11).
fn reopen_continue(app: &AppWindow, c: &Shared) {
    let (job, api) = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        (ctl.save.session.press_continue(), ctl.api.clone())
    };
    if let Some(job) = job
        && !spawn_mr(app, c, move || JobDone::Continue(job.run(api.as_ref())))
    {
        // The thread did not start: the buttons come back, a press tries again.
        c.borrow_mut().save.session.abandon_continue();
    }
    refresh(app, c);
}

/// The question's "Open in Restore": the item opens as a finished setup does there (SL-10).
fn reopen_restore(app: &AppWindow, c: &Shared) {
    let opened = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let restore = ctl.save.restore.clone();
        with_restore(&restore, |r| ctl.save.session.open_in_restore(r))
    };
    if opened {
        show_opened(app, c, false);
    }
    refresh(app, c);
}

/// T22's "Delete": the job that removes the row's item.
fn delete_confirm(app: &AppWindow, c: &Shared) {
    let job = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let job = ctl
            .save
            .delete_row
            .take()
            .and_then(|row| ctl.save.session.delete_item(row));
        ctl.save.saving = job.is_some();
        job
    };
    if let Some(job) = job
        && !spawn_write(app, c, move || JobDone::Save(job.run()))
    {
        file_lost(c);
    }
    refresh(app, c);
}

// A failure to start has no completion callback. Publish it now (an autosave
// need not cause a redraw) and keep it across the cancel path until a retry.
fn spawn_write(
    app: &AppWindow,
    c: &Shared,
    work: impl FnOnce() -> JobDone + Send + 'static,
) -> bool {
    let started = spawn(app, c, work);
    c.borrow_mut().save.save_not_started = !started;
    if !started {
        app.global::<SaveLoadBridge>()
            .set_save_line(texts::SAVE_NOT_STARTED.into());
    }
    started
}

/// Run `work` on a worker thread; its result comes back through `jobs_ended`.
fn spawn(app: &AppWindow, c: &Shared, work: impl FnOnce() -> JobDone + Send + 'static) -> bool {
    if crate::test_hooks::on(crate::test_hooks::SAVE_JOB_NOT_STARTED) {
        diag!("save job not started: test hook");
        return false;
    }
    let tx = c.borrow().save.tx.clone();
    let weak = app.as_weak();
    let started = worker::spawn_blocking(work, move |done| {
        let _ = tx.send(done);
        if let Some(app) = weak.upgrade() {
            app.global::<SaveLoadBridge>().invoke_job_ended();
        }
    });
    match started {
        Ok(()) => {
            c.borrow_mut().save.jobs += 1;
            app.global::<SaveLoadBridge>().set_running(true);
            true
        }
        Err(e) => {
            diag!("save job not started: {e:?}");
            false
        }
    }
}

/// As [`spawn`], for an mr `api` call: the thread has the codec's stack (UI §4.1.1).
fn spawn_mr(app: &AppWindow, c: &Shared, work: impl FnOnce() -> JobDone + Send + 'static) -> bool {
    let tx = c.borrow().save.tx.clone();
    let started = worker::mr_call(app, work, move |app: &AppWindow, done| {
        let _ = tx.send(done);
        app.global::<SaveLoadBridge>().invoke_job_ended();
    });
    match started {
        Ok(()) => {
            c.borrow_mut().save.jobs += 1;
            app.global::<SaveLoadBridge>().set_running(true);
            true
        }
        Err(e) => {
            diag!("continue job not started: {e:?}");
            false
        }
    }
}

/// MOH R4: open A5's Save dialog on Restore before the watch (no save file is open), at
/// `<config dir>/<name>.refugium` (code 1's name, else `refugium`); the reading starts once the save
/// succeeds. Returns whether the dialog opened.
pub(crate) fn save_first_for_watch(app: &AppWindow, c: &Shared) {
    // A save file is already open (the draft): no dialog, the reading starts now.
    if c.borrow().save.session.is_open() {
        app.global::<crate::ui::RestoreBridge>()
            .invoke_watch_saved();
        return;
    }
    c.borrow_mut().save.watch_after_save = true;
    open_save_dialog(app, c, true, false);
    let b = app.global::<SaveLoadBridge>();
    {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let name = ctl.save.restore.as_ref().map(RestoreHandle::file_name);
        let svc = ctl.save.svc.borrow().clone();
        if let (Some(d), Some(name)) = (ctl.save.save_dialog.as_mut(), name) {
            d.use_default_wallet_name(&svc, &name);
            b.set_save_to(d.path().into());
        }
    }
    refresh(app, c);
}

fn header_save(app: &AppWindow, c: &Shared) {
    header_save_for(app, c, on_restore_screen(app));
}

/// Save for Restore's work (`on_restore`) or Create's.
/// SH-5: open the Save dialog for Create's work before an approval (no save file is open).
pub(crate) fn save_first_for_approval(app: &AppWindow, c: &Shared) {
    c.borrow_mut().save.approve_after_save = true;
    header_save_for(app, c, false);
}

/// MOH A5: open the Save dialog for Create's work before an Export (no save file is open), at
/// `<owner> and <heir>.refugium`; the export goes on once the save succeeds.
pub(crate) fn save_first_for_export(app: &AppWindow, c: &Shared) {
    c.borrow_mut().save.export_after_save = true;
    open_save_dialog(app, c, false, false);
    let b = app.global::<SaveLoadBridge>();
    {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let (owner, heir) = ctl.model.a5_names();
        let svc = ctl.save.svc.borrow().clone();
        if let Some(d) = ctl.save.save_dialog.as_mut() {
            d.use_default_name(&svc, &owner, &heir);
            b.set_save_to(d.path().into());
        }
    }
    refresh(app, c);
}

fn header_save_for(app: &AppWindow, c: &Shared, on_restore: bool) {
    let (open, other, save_as) = {
        let guard = c.borrow();
        let ctl = &*guard;
        let s = &ctl.save.session;
        (
            s.is_open(),
            // A failed Close's text shows on both screens (SL-E32): its "save again" works on both.
            s.item_open() && s.item_on_restore() != on_restore && !s.close_failed(),
            // D5: work the open file cannot take (D6, D8), and a read-only file always, saves
            // into a new file: Save opens the Save as dialog.
            s.is_read_only()
                || with_restore(&ctl.save.restore, |r| {
                    s.new_file_needed(&ctl.model, r).is_some()
                }),
        )
    };
    if open && save_as {
        open_save_dialog(app, c, on_restore, true);
        return;
    }
    if open {
        // With a file open, Save saves at once; a screen whose item is the
        // other screen's saves nothing (T8b), unless a failed Close's text shows.
        if !other {
            start_save(app, c);
        }
        refresh(app, c);
        return;
    }
    open_save_dialog(app, c, on_restore, false);
}

/// The header "Save as…" (FIX D5): the Save dialog in Save as mode, while a file is open.
fn header_save_as(app: &AppWindow, c: &Shared) {
    if !c.borrow().save.session.is_open() {
        return;
    }
    open_save_dialog(app, c, on_restore_screen(app), true);
}

/// Show the Save dialog for Restore's work (`on_restore`) or Create's; `save_as` is the Save as
/// dialog, whose first line is T38.
fn open_save_dialog(app: &AppWindow, c: &Shared, on_restore: bool, save_as: bool) {
    {
        let mut ctl = c.borrow_mut();
        ctl.save.save_from_restore = on_restore;
        ctl.save.save_as = save_as;
        ctl.save.save_as_waiting = false;
        let dialog = SaveDialog::new(&ctl.save.svc.borrow());
        let b = app.global::<SaveLoadBridge>();
        b.set_save_to(dialog.path().into());
        b.set_save_message("".into());
        b.set_save_busy(false);
        clear_save_fields(app);
        b.set_save_open(true);
        ctl.save.save_dialog = Some(dialog);
    }
    refresh(app, c);
}

fn save_press(app: &AppWindow, c: &Shared) {
    let b = app.global::<SaveLoadBridge>();
    let job = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let svc = ctl.save.svc.borrow().clone();
        let (from_restore, restore) = (ctl.save.save_from_restore, ctl.save.restore.clone());
        let (save_as, saving) = (ctl.save.save_as, ctl.save.saving);
        let Some(d) = ctl.save.save_dialog.as_mut() else {
            return;
        };
        d.set_path(b.get_save_to().as_str());
        d.set_password(b.get_save_password().as_str());
        d.set_again(b.get_save_again().as_str());
        let job = if save_as {
            let job = with_restore(&restore, |r| {
                d.press_save_as(&svc, &ctl.save.session, &ctl.model, r)
            });
            // A save runs (it holds the file): T7 shows and the press repeats when it ends.
            if job.is_none() && saving {
                ctl.save.save_as_waiting = true;
            }
            job
        } else if from_restore {
            with_restore(&restore, |r| d.press_save_restore(&svc, r))
        } else {
            d.press_save_create(&svc, &ctl.model)
        };
        // T5 clears both fields.
        b.set_save_password(d.password().into());
        b.set_save_again(d.again().into());
        job
    };
    if let Some(job) = job
        && !spawn_write(app, c, move || JobDone::Create(job.run()))
    {
        // The failed job cannot finish. Take the cancel path so the pending
        // approval cannot be resumed by a later, unrelated successful Save.
        b.invoke_save_cancel();
        return;
    }
    refresh(app, c);
}

/// "Open saved work": any running save ends and any due save is written first (§SL-4), then the
/// dialog, the list or the close-and-open question shows (§SL-5).
fn open_saved_work(app: &AppWindow, c: &Shared) {
    {
        let mut ctl = c.borrow_mut();
        ctl.save.opening = Some(Then::Open);
        ctl.save.own_begins();
    }
    continue_open(app, c);
}

/// After a job: an "Open saved work" that waits goes on.
fn continue_open(app: &AppWindow, c: &Shared) {
    {
        let ctl = c.borrow();
        if ctl.save.opening.is_none() || ctl.save.saving {
            return;
        }
    }
    if own_save_first(app, c) {
        return;
    }
    let due = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        !ctl.save.session.save_failed()
            && with_restore(&ctl.save.restore, |r| {
                ctl.save.session.is_due_with(&ctl.model, r)
            })
    };
    if due && start_save(app, c) {
        return;
    }
    let then = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let then = ctl.save.opening.take().unwrap_or(Then::Open);
        // A due save that failed (T20 included): its text shows in the question's message line.
        ctl.save.question_message =
            failure_text(&mut ctl.save.session, &ctl.model, &ctl.save.restore);
        then
    };
    match then {
        Then::Open => show_open(app, c),
        Then::New(what) => show_new(app, c, what),
    }
}

fn show_open(app: &AppWindow, c: &Shared) {
    {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let svc = ctl.save.svc.borrow().clone();
        let restore = ctl.save.restore.clone();
        let dialog = with_restore(&restore, |r| {
            ctl.save.session.press_open_with(&svc, &ctl.model, r)
        });
        if let Some(dialog) = dialog {
            install_open_dialog(app, ctl, dialog);
        }
    }
    refresh(app, c);
}

/// The start screen's "Create a Refugium" or "Open a Refugium from its plates" (FIX D4): any
/// running save ends and any due save is written first, then new work starts, or the New
/// question asks.
fn start_new(app: &AppWindow, c: &Shared, what: NewWork) {
    {
        let mut ctl = c.borrow_mut();
        ctl.save.opening = Some(Then::New(what));
        ctl.save.own_begins();
    }
    continue_open(app, c);
}

/// The New question, or the new work at once when the window holds none.
fn show_new(app: &AppWindow, c: &Shared, what: NewWork) {
    let go = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let restore = ctl.save.restore.clone();
        with_restore(&restore, |r| {
            ctl.save.session.press_new(&ctl.model, r, what)
        })
    };
    if go {
        begin_new(app, c, what);
    } else {
        refresh(app, c);
    }
}

/// New work shows its first step: Create's step 1, or Restore's after its `opened`.
fn begin_new(app: &AppWindow, c: &Shared, what: NewWork) {
    c.borrow_mut().drop_chooser_answers();
    match what {
        NewWork::Create => {
            // MOH A2: step 1 opens with "Owner and heir" already picked.
            {
                let mut ctl = c.borrow_mut();
                if ctl.model.refuges().is_empty() {
                    let _ = ctl.model.start_toggle_preset("owner-heir");
                }
            }
            app.global::<ShellBridge>()
                .invoke_navigate(Route::CreateSetup);
        }
        NewWork::Restore => {
            app.global::<RestoreBridge>().invoke_opened();
            app.global::<ShellBridge>().invoke_navigate(Route::Restore);
        }
    }
    redraw_restore(app, c);
    refresh(app, c);
}

/// The New question's "Close and start" or "Close without saving", and the end of its Save: the
/// work ends, the file closes and the new work starts (FIX D4).
fn close_and_start(app: &AppWindow, c: &Shared) {
    if question_asked_again(app, c) {
        return;
    }
    let what = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        ctl.save.after = None;
        ctl.save.question_message.clear();
        ctl.drop_chooser_answers();
        let restore = ctl.save.restore.clone();
        with_restore(&restore, |r| {
            ctl.save.session.close_and_start(&mut ctl.model, r)
        })
    };
    if let Some(what) = what {
        begin_new(app, c, what);
    } else {
        refresh(app, c);
    }
}

/// "Return to your work" (FIX D12): the screen that holds the work, at its current step.
fn return_to_work(app: &AppWindow, c: &Shared) {
    let on_restore = {
        let ctl = c.borrow();
        with_restore(&ctl.save.restore, |r| work_on_restore(r, &ctl.save.session))
    };
    let route = if on_restore {
        Route::Restore
    } else {
        Route::CreateSetup
    };
    app.global::<ShellBridge>().invoke_navigate(route);
    redraw_restore(app, c);
    refresh(app, c);
}

/// Show the Open dialog `dialog`.
fn install_open_dialog(app: &AppWindow, ctl: &mut Ctl, dialog: OpenDialog) {
    let b = app.global::<SaveLoadBridge>();
    b.set_open_from(dialog.path().into());
    b.set_open_message("".into());
    b.set_open_busy(false);
    clear_open_fields(app);
    b.set_open_open(true);
    ctl.save.open_dialog = Some(dialog);
}

fn open_press(app: &AppWindow, c: &Shared) {
    open_press_as(app, c, false);
}

/// "Open", or with `in_restore` RF-G9b's "Open in Restore".
fn open_press_as(app: &AppWindow, c: &Shared, in_restore: bool) {
    let b = app.global::<SaveLoadBridge>();
    let job = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let svc = ctl.save.svc.borrow().clone();
        let Some(d) = ctl.save.open_dialog.as_mut() else {
            return;
        };
        d.set_path(b.get_open_from().as_str());
        d.set_password(b.get_open_password().as_str());
        if in_restore {
            d.press_open_in_restore(&svc)
        } else {
            d.press_open(&svc)
        }
    };
    if let Some(job) = job
        && !spawn(app, c, move || JobDone::Open(job.run()))
    {
        c.borrow_mut().save.open_dialog = None;
        b.set_open_open(false);
        clear_open_fields(app);
    }
    refresh(app, c);
}

/// Drain the finished jobs.
fn jobs_ended(app: &AppWindow, c: &Shared) {
    let b = app.global::<SaveLoadBridge>();
    let mut opened = false;
    let mut closed = false;
    let mut failed_close = false;
    let mut approve_resume = false;
    let mut export_resume = false;
    let mut watch_resume = false;
    let mut kits_result = None;
    let mut created = false;
    let had_file = c.borrow().save.session.item_open();
    let before = c.borrow().save.session.item_key();
    loop {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let Ok(done) = ctl.save.rx.try_recv() else {
            break;
        };
        ctl.save.jobs = ctl.save.jobs.saturating_sub(1);
        ctl.save.own_seen = None;
        match done {
            JobDone::Create(result) => {
                if let Some(d) = ctl.save.save_dialog.as_mut()
                    && d.finish(result, &mut ctl.save.session)
                {
                    created = true;
                    ctl.save.save_dialog = None;
                    ctl.save.save_as = false;
                    ctl.save.save_as_waiting = false;
                    b.set_save_open(false);
                    clear_save_fields(app);
                    approve_resume = std::mem::take(&mut ctl.save.approve_after_save)
                        && ctl.save.session.is_open();
                    export_resume = std::mem::take(&mut ctl.save.export_after_save)
                        && ctl.save.session.is_open();
                    watch_resume = std::mem::take(&mut ctl.save.watch_after_save)
                        && ctl.save.session.is_open();
                }
            }
            JobDone::Open(result) => {
                if let Some(d) = ctl.save.open_dialog.as_mut() {
                    let restore = ctl.save.restore.clone();
                    let ok = with_restore(&restore, |r| {
                        d.finish_with(result, &mut ctl.model, r, &mut ctl.save.session)
                    });
                    // T13 clears the password.
                    b.set_open_password(d.password().into());
                    if ok {
                        ctl.save.open_dialog = None;
                        b.set_open_open(false);
                        clear_open_fields(app);
                        // A list stays on the start screen; an item opens Create.
                        opened = ctl.save.session.item_open();
                    }
                }
            }
            JobDone::Kits(done) => {
                kits_result = Some(ctl.save.session.finish_kits(done));
                ctl.save.saving = false;
            }
            JobDone::Own(kind, done) => {
                // A failure that leaves the file open is shown nowhere: the holder's work is saved,
                // and what was read can be read again.
                let failed = ctl.save.session.finish_kits(done).is_err();
                ctl.save.saving = false;
                if failed {
                    ctl.save.own_tried.push(kind);
                } else if ctl.save.ends() {
                    ctl.save.own_closed.push(kind);
                }
                if !ctl.save.session.is_open() {
                    // Nothing ends: the work stays on the screen, and the save line shows T20.
                    ctl.save.closing_item = false;
                    ctl.save.judge = true;
                }
            }
            JobDone::Save(done) => {
                ctl.save.session.finish_save(done);
                ctl.save.saving = false;
                ctl.save.judge = true;
            }
            JobDone::Continue(done) => {
                ctl.save.session.finish_continue(done, &mut ctl.model);
                // The finished setup is the open item, in Create (SL-11).
                opened = ctl.save.session.item_open();
                if opened {
                    // C9-8 item 2: the finish run starts once per opening of the item in this window.
                    ctl.finish_started = None;
                }
            }
            JobDone::Close(done) => {
                let restore = ctl.save.restore.clone();
                closed = with_restore(&restore, |r| {
                    ctl.save.session.finish_close_with(done, &mut ctl.model, r)
                });
                ctl.save.saving = false;
                ctl.save.judge = true;
                if closed {
                    ctl.drop_chooser_answers();
                }
                failed_close = !closed && ctl.save.session.close_failed();
                // Create changed while the Close's save ran: Close goes on with the newer draft.
                ctl.save.closing_item =
                    !closed && !ctl.save.session.close_failed() && ctl.save.session.is_open();
            }
        }
    }
    if let Some(result) = kits_result {
        crate::kits_round::saved(app, c, result);
    }
    {
        // The open work is the new file's from now on, or, its file gone, no file's.
        let ctl = c.borrow();
        let gone = had_file && !closed && !ctl.save.session.is_open();
        if let Some(r) = ctl.save.restore.as_ref().filter(|_| created || gone) {
            let item = ctl.save.session.item_key().filter(|_| !gone);
            r.set_item(before.as_ref(), item);
        }
    }
    let jobs = c.borrow().save.jobs;
    b.set_running(jobs > 0);
    if opened {
        show_opened_item(app, c);
    }
    if closed {
        app.invoke_switch_profile();
        redraw_restore(app, c);
    }
    if failed_close {
        // SL-E36: a Close whose save failed asks the close question, the failure in its message line.
        ask_after_failed_close(app, c);
    }
    overview::done_continue(app, c);
    refresh(app, c);
    let again = {
        let ctl = c.borrow();
        ctl.save.closing_item && !ctl.save.saving
    };
    if again {
        // A Close waited for a running save.
        close_item(app, c, false);
    }
    continue_close(app, c);
    continue_open(app, c);
    let press_again = {
        let mut ctl = c.borrow_mut();
        let again = ctl.save.save_as_waiting && !ctl.save.saving;
        if again {
            ctl.save.save_as_waiting = false;
        }
        again
    };
    if press_again {
        // Save as was pressed while a save ran: it presses again now (D5).
        save_press(app, c);
    }
    advance(app, c);
    if approve_resume {
        // SH-5: the save went through, so the approval goes on.
        app.global::<CreateBridge>().invoke_approve_offline();
    }
    if watch_resume {
        // MOH R4: the save went through, so the reading starts (no second click).
        app.global::<RestoreBridge>().invoke_watch_saved();
    }
    if export_resume {
        // MOH A5: the save went through, and the export goes on. It asks for the sitting folder: the
        // app makes none itself (SPEC_no_trace 4.8).
        app.global::<CreateBridge>().invoke_export_plan();
    }
}

// ---- the close request ---------------------------------------------------------------

/// The window's close request (SL-4 "Later saves and autosave", SL-6): with an
/// open file, any running save ends and any due save is written first; then
/// the close question, or the window closes.
pub(crate) fn close_requested(w: &slint::Weak<AppWindow>, c: &Shared) -> CloseRequestResponse {
    let Some(app) = w.upgrade() else {
        return CloseRequestResponse::HideWindow;
    };
    {
        let mut ctl = c.borrow_mut();
        if ctl.save.closing {
            return CloseRequestResponse::KeepWindowShown;
        }
        ctl.save.closing = true;
        ctl.save.own_begins();
    }
    if own_save_first(&app, c) {
        return CloseRequestResponse::KeepWindowShown;
    }
    let wait = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let due = with_restore(&ctl.save.restore, |r| {
            ctl.save.session.is_due_with(&ctl.model, r)
        });
        let wait = ctl.save.saving || due;
        ctl.save.closing = wait;
        wait
    };
    if wait {
        // A running save is waited for; else the due one starts now.
        start_save(&app, c);
        if !c.borrow().save.saving {
            return finish_close(&app, c);
        }
        return CloseRequestResponse::KeepWindowShown;
    }
    finish_close(&app, c)
}

/// After a job: a window close that waits goes on.
fn continue_close(app: &AppWindow, c: &Shared) {
    let (closing, saving) = {
        let ctl = c.borrow();
        (ctl.save.closing, ctl.save.saving)
    };
    if !closing || saving || own_save_first(app, c) {
        return;
    }
    let again = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let failed = ctl.save.session.save_failed();
        !failed
            && with_restore(&ctl.save.restore, |r| {
                ctl.save.session.is_due_with(&ctl.model, r)
            })
    };
    if again && start_save(app, c) {
        return;
    }
    if finish_close(app, c) == CloseRequestResponse::HideWindow
        && let Err(e) = app.hide()
    {
        diag!("window hide failed: {e}");
    }
}

/// The close question, or the window closes.
fn finish_close(app: &AppWindow, c: &Shared) -> CloseRequestResponse {
    let ask = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        ctl.save.closing = false;
        // The window's own close: the question's buttons close the window (SL-6).
        ctl.save.from_header = false;
        with_restore(&ctl.save.restore, |r| {
            close_question_with(&ctl.model, r, &ctl.save.session)
        })
    };
    c.borrow_mut().close_saved = false;
    match ask {
        None => {
            c.borrow_mut().save.session.close();
            CloseRequestResponse::HideWindow
        }
        Some(text) => {
            {
                let mut guard = c.borrow_mut();
                let ctl = &mut *guard;
                ctl.close_asking = true;
                // A due save that failed (T20 included): its text shows in the question's message line.
                ctl.save.question_message =
                    failure_text(&mut ctl.save.session, &ctl.model, &ctl.save.restore);
                // The close-and-open question goes: the close question asks (SL-5).
                ctl.save.session.open_question_back();
            }
            app.global::<CreateBridge>().set_close_question(text.into());
            refresh(app, c);
            CloseRequestResponse::KeepWindowShown
        }
    }
}

/// The text of the failure a save left, for a question's message line; first the text of work the
/// open file cannot take (T39, T39R, T40: D6, D8).
fn failure_text(
    session: &mut SaveSession,
    create: &refugium_view::create::CreateModel,
    restore: &Option<RestoreHandle>,
) -> String {
    if let Some(text) = with_restore(restore, |r| session.new_file_needed(create, r)) {
        return text;
    }
    let on_restore = session.item_on_restore();
    match session.save_line_for(on_restore, true) {
        SaveLine::Failed(text) | SaveLine::Changed(text) => text,
        _ => String::new(),
    }
}

/// Whether a Mint runs. It is always one of Create's work.
fn minting(ctl: &Ctl) -> bool {
    ctl.node.with_ref(|n| n.running()) == Some(refugium_node::job::JobKind::Mint)
}

/// A Close that ended nothing (its save failed, or a Mint runs): the close question asks, a failure
/// in its message line.
fn ask_after_failed_close(app: &AppWindow, c: &Shared) {
    let asked = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let mints = minting(ctl);
        let text = with_restore(&ctl.save.restore, |r| {
            let text = header_close_question_with(&ctl.model, r, &ctl.save.session);
            let told = mints
                .then(|| header_close_question_minting(&ctl.model, r, &ctl.save.session))
                .flatten();
            // With nothing to lose but the Mint: "Close" and "Go back".
            ctl.close_saved = text.is_none() && told.is_some();
            told.or(text.map(str::to_owned))
        });
        if text.is_some() {
            ctl.close_asking = true;
            ctl.save.from_header = true;
            ctl.save.question_message =
                failure_text(&mut ctl.save.session, &ctl.model, &ctl.save.restore);
        }
        text
    };
    if let Some(text) = asked {
        app.global::<CreateBridge>().set_close_question(text.into());
    }
}

/// The close question's "Save" and the close-and-open question's "Save": save everything the
/// question counts, then go on as `after` says (SL-5, SL-6). A cancelled Save dialog or a failed
/// save leaves the question up.
pub(crate) fn save_then(app: &AppWindow, c: &Shared, after: After) {
    {
        let mut ctl = c.borrow_mut();
        ctl.save.after = Some(after);
        ctl.save.own_begins();
        ctl.save.judge = false;
        ctl.save.question_message.clear();
    }
    advance(app, c);
}

/// The close question's "Save".
pub(crate) fn close_save(app: &AppWindow, c: &Shared) {
    let after = if c.borrow().save.from_header {
        After::EndItem
    } else {
        After::CloseWindow
    };
    save_then(app, c, after);
}

/// The close question's "Go back".
pub(crate) fn close_back(c: &Shared) {
    let mut ctl = c.borrow_mut();
    ctl.close_asking = false;
    ctl.save.from_header = false;
    ctl.save.clear_question_message();
}

/// One go at the Save a question started: write what is due, end the open item so the other
/// screen's input becomes a new item, open the Save dialog when no file is open, and when
/// everything is saved go on. A failed save ends it with the failure in the question's message
/// line; nothing is ever closed after a failed save.
fn advance(app: &AppWindow, c: &Shared) {
    enum Step {
        Wait,
        Stop,
        Dialog(bool),
        /// The work cannot go into the open file (D6, D8): the Save as dialog.
        DialogAs(bool),
        Save,
        EndItem,
        Done(After),
    }
    for _ in 0..8 {
        let goes_on = {
            let ctl = c.borrow();
            ctl.save.after.is_some() && !ctl.save.saving
        };
        if goes_on && own_save_first(app, c) {
            return;
        }
        let step = {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let Some(after) = ctl.save.after else {
                return;
            };
            if ctl.save.saving {
                return;
            }
            let judge = std::mem::take(&mut ctl.save.judge);
            let session = &mut ctl.save.session;
            let lost = with_restore(&ctl.save.restore, |r| {
                close_question_with(&ctl.model, r, session)
            });
            if judge && (session.save_failed() || file_closed_by_change(session)) {
                ctl.save.question_message = failure_text(session, &ctl.model, &ctl.save.restore);
                ctl.save.after = None;
                Step::Stop
            } else if !session.is_open() {
                if lost.is_none() {
                    Step::Done(after)
                } else if ctl.save.save_dialog.is_some() {
                    Step::Wait
                } else {
                    Step::Dialog(!ctl.model.has_input())
                }
            } else if with_restore(&ctl.save.restore, |r| {
                session.new_file_needed(&ctl.model, r).is_some()
            }) {
                if ctl.save.save_dialog.is_some() {
                    Step::Wait
                } else {
                    Step::DialogAs(session.item_on_restore())
                }
            } else if with_restore(&ctl.save.restore, |r| session.is_due_with(&ctl.model, r)) {
                Step::Save
            } else if lost.is_some() && session.item_open() {
                Step::EndItem
            } else if lost.is_some() {
                // Nothing more can be saved and the question still counts work: leave it up.
                ctl.save.after = None;
                Step::Stop
            } else {
                Step::Done(after)
            }
        };
        match step {
            Step::Wait => return,
            Step::Stop => {
                refresh(app, c);
                return;
            }
            Step::Dialog(on_restore) => {
                header_save_for(app, c, on_restore);
                return;
            }
            Step::DialogAs(on_restore) => {
                open_save_dialog(app, c, on_restore, true);
                return;
            }
            Step::Save => {
                if !start_save(app, c) {
                    c.borrow_mut().save.after = None;
                    refresh(app, c);
                }
                return;
            }
            Step::EndItem => {
                let mut guard = c.borrow_mut();
                let ctl = &mut *guard;
                let restore = ctl.save.restore.clone();
                let closing = with_restore(&restore, |r| {
                    ctl.save.session.press_close_with(&mut ctl.model, r)
                });
                if matches!(closing, Closing::Ended) {
                    ctl.drop_chooser_answers();
                }
                if let Closing::Save(job) = closing {
                    // Nothing was due, so no save can come back; do not lose the file's key.
                    drop(job);
                    ctl.save.session.close();
                    ctl.save.after = None;
                    return;
                }
            }
            Step::Done(After::CloseWindow) => {
                c.borrow_mut().save.after = None;
                close_now(app, c);
                return;
            }
            Step::Done(After::OpenAnother) => {
                close_and_open(app, c);
                return;
            }
            Step::Done(After::StartNew(_)) => {
                close_and_start(app, c);
                return;
            }
            Step::Done(After::EndItem) => {
                {
                    let mut ctl = c.borrow_mut();
                    ctl.save.after = None;
                    ctl.save.from_header = false;
                    ctl.close_asking = false;
                    ctl.save.question_message.clear();
                }
                // As the header Close: nothing is due, so the item ends.
                close_item(app, c, true);
                return;
            }
        }
    }
    c.borrow_mut().save.after = None;
    refresh(app, c);
}

/// Whether a save found the file changed (T20): the file is closed and the save line says so.
fn file_closed_by_change(session: &mut SaveSession) -> bool {
    let on_restore = session.item_on_restore();
    matches!(
        session.save_line_for(on_restore, true),
        SaveLine::Changed(_)
    )
}

/// The close-and-open or close-and-start question asks again when a job that ended under it gave
/// something more to lose than it tells: the press ends nothing then.
fn question_asked_again(app: &AppWindow, c: &Shared) -> bool {
    let again = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let restore = ctl.save.restore.clone();
        let again = with_restore(&restore, |r| {
            ctl.save.session.open_question_asked_again(&ctl.model, r)
        });
        if again {
            ctl.save.after = None;
        }
        again
    };
    if again {
        refresh(app, c);
    }
    again
}

/// The close-and-open question's "Close and open" or "Close without saving", and the end of its
/// Save: the work ends, the file closes and the Open dialog shows (SL-5).
fn close_and_open(app: &AppWindow, c: &Shared) {
    if question_asked_again(app, c) {
        return;
    }
    {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let svc = ctl.save.svc.borrow().clone();
        let restore = ctl.save.restore.clone();
        ctl.save.after = None;
        ctl.save.question_message.clear();
        ctl.drop_chooser_answers();
        let dialog = with_restore(&restore, |r| {
            ctl.save.session.close_and_open(&svc, &mut ctl.model, r)
        });
        if let Some(dialog) = dialog {
            let b = app.global::<SaveLoadBridge>();
            b.set_open_from(dialog.path().into());
            b.set_open_message("".into());
            b.set_open_busy(false);
            clear_open_fields(app);
            b.set_open_open(true);
            ctl.save.open_dialog = Some(dialog);
        }
    }
    redraw_restore(app, c);
    refresh(app, c);
}

/// "Close without saving" on the close question: the file is released and the window closes;
/// when a failed header Close asked it, the item ends as that Close ends it and the window stays
/// (SL-6, SL-9).
pub(crate) fn close_now(app: &AppWindow, c: &Shared) {
    // A job that ended while the question stood may have given something more to lose (a Mint's
    // card): the question asks again, and tells it.
    let shown = app.global::<CreateBridge>().get_close_question();
    let now = {
        let ctl = c.borrow();
        let asks = if ctl.save.from_header {
            header_close_question_with
        } else {
            close_question_with
        };
        with_restore(&ctl.save.restore, |r| {
            asks(&ctl.model, r, &ctl.save.session)
        })
        .filter(|now| ctl.close_asking && !shown.ends_with(now))
    };
    if let Some(now) = now {
        {
            let mut ctl = c.borrow_mut();
            ctl.save.after = None;
            ctl.close_saved = false;
        }
        app.global::<CreateBridge>().set_close_question(now.into());
        refresh(app, c);
        return;
    }
    if c.borrow().save.from_header {
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            ctl.close_asking = false;
            ctl.save.after = None;
            ctl.save.from_header = false;
            ctl.save.question_message.clear();
            let restore = ctl.save.restore.clone();
            with_restore(&restore, |r| {
                ctl.save.session.end_item_without_saving(&mut ctl.model, r);
            });
        }
        item_ended(app, c);
        return;
    }
    {
        let mut ctl = c.borrow_mut();
        ctl.close_asking = false;
        ctl.save.after = None;
        ctl.save.session.close();
    }
    if let Err(e) = app.hide() {
        diag!("window hide failed: {e}");
    }
}

/// The window title of a live-preview build (scripts/dev-live-preview.sh, a
/// development tool) ends with this, so nobody mistakes it for the shipped
/// program; the normal build's title is unchanged.
const LIVE_PREVIEW_SUFFIX: &str = " (live preview)";

/// `title`, with the live-preview suffix when `live` (the build was made with
/// `SLINT_LIVE_PREVIEW` set).
fn with_live_preview_marker(mut title: String, live: bool) -> String {
    if live {
        title.push_str(LIVE_PREVIEW_SUFFIX);
    }
    title
}

#[cfg(test)]
mod live_preview_title_tests {
    // These tests cover the formatter and the normal build. They do not exercise
    // build.rs setting MR_GUI_LIVE_PREVIEW or the window title binding in a live build.
    use super::with_live_preview_marker;

    /// The normal build carries no marker, and its title is byte-identical.
    #[test]
    fn live_preview_title_normal_build_unchanged() {
        assert!(option_env!("MR_GUI_LIVE_PREVIEW").is_none());
        assert_eq!(
            with_live_preview_marker("a.dat - Refugium Wallet".to_owned(), false),
            "a.dat - Refugium Wallet"
        );
    }

    /// A live-preview build ends the title with " (live preview)".
    #[test]
    fn live_preview_title_marker_appended() {
        assert_eq!(
            with_live_preview_marker("Refugium Wallet".to_owned(), true),
            "Refugium Wallet (live preview)"
        );
    }
}
