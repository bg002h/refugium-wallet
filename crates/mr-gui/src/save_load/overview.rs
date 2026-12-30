//! The overview's bridge (architect-mrgui-file-handling): binds the session's overview, its
//! per-refuge actions, Check, the add dialog and Done to `OverviewBridge`. Every rule and text is
//! refugium-view's `saveload` model; this module converts, forwards and starts the saves.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::create::menu::{Band, RefugeId};
use refugium_view::create::{CreateModel, GoesTo, StartFrom};
use refugium_view::restore::RestoreModel;
use refugium_view::saveload::model::{AddStage, Focus, SaveJob, SaveSession, StepAccess};
use refugium_view::saveload::texts;
use slint::{ComponentHandle, ModelRc, VecModel};

use super::{
    JobDone, close_item, header_save_as, refresh, reopen_continue, reopen_restore, spawn,
    start_new, with_restore,
};
use crate::create_round::{Ctl, Shared};
use crate::ui::{AppWindow, OvBand, OvChoice, OvLine, OvRow, OverviewBridge};
use refugium_view::saveload::model::NewWork;

/// What the overview last pushed, so a redraw keeps a field's focus, and the one question.
#[derive(Default)]
pub(super) struct Ov {
    /// The refuge whose Delete asked FH-17.
    delete: Option<RefugeId>,
    /// The rename's refusal, for the row being renamed.
    rename_refusal: String,
    rows: Vec<OvRow>,
    lines: Vec<OvLine>,
    choices: Vec<OvChoice>,
    bands: Vec<OvBand>,
}

impl super::SaveState {
    /// FH-21 for refuge `id` at step 3 while another target is edited.
    pub(crate) fn refuge_lock(&self, model: &CreateModel, id: RefugeId) -> Option<String> {
        self.session.refuge_lock(model, id)
    }

    /// Why step 3's "Remove refuge" is off under a file's target (FH-18).
    pub(crate) fn refuge_remove_reason(&self, model: &CreateModel) -> Option<&'static str> {
        self.session.refuge_remove_reason(model)
    }

    /// What step `step` offers now (the focus's gate).
    pub(crate) fn step_access(&self, model: &CreateModel, step: u8) -> StepAccess {
        self.session.step_access(model, step)
    }

    /// The overview or the add dialog is up: nothing under them is open.
    pub(crate) fn overview_up(&self) -> bool {
        matches!(self.session.focus(), Focus::Overview | Focus::Adding)
    }

    /// FH-21's flag for step 3's band-level controls: some other target is being edited.
    pub(crate) fn plane_locked(&self) -> bool {
        matches!(self.session.focus(), Focus::Refuge(_) | Focus::Refugium)
    }
}

/// Convert `v` into `want` only when it changed.
fn put<T: Clone + PartialEq + 'static>(
    last: &mut Vec<T>,
    want: Vec<T>,
    set: impl FnOnce(ModelRc<T>),
) {
    if *last != want {
        set(ModelRc::new(VecModel::from(want.clone())));
        *last = want;
    }
}

pub(super) fn push(app: &AppWindow, ctl: &mut Ctl) {
    let b = app.global::<OverviewBridge>();
    let session = &ctl.save.session;
    let view = session.overview(&ctl.model);
    b.set_open(view.as_ref().is_some_and(|v| !v.minted));
    b.set_minted_open(view.as_ref().is_some_and(|v| v.minted));
    b.set_done_shown(session.done_shown());
    b.set_done_enabled(session.done_enabled(&ctl.model) && !session.done_waiting());
    let ov = &mut ctl.save.ov;
    if let Some(v) = view {
        b.set_title(v.title.into());
        b.set_minted(v.minted);
        b.set_refugium_title(v.refugium_title.into());
        b.set_refugium_line(v.refugium_line.into());
        b.set_refugium_edit_enabled(v.refugium_edit_enabled);
        b.set_add_enabled(v.add_enabled);
        b.set_add_reason(v.add_reason.unwrap_or_default().into());
        b.set_check_enabled(true);
        b.set_mint_enabled(v.mint_enabled);
        b.set_minted_line(v.minted_line.unwrap_or_default().into());
        b.set_continue_label(v.continue_label.unwrap_or_default().into());
        let buttons = session.reopen_buttons();
        b.set_continue_enabled(buttons.continue_enabled);
        b.set_restore_enabled(buttons.restore_enabled);
        b.set_addendum_label(v.addendum_label.unwrap_or_default().into());
        b.set_addendum_enabled(v.addendum_enabled);
        b.set_addendum_line(v.addendum_line.unwrap_or_default().into());
        let rows: Vec<OvRow> = v
            .rows
            .iter()
            .map(|r| OvRow {
                text: r.text.as_str().into(),
                name: r.name.as_str().into(),
                edit_enabled: r.edit_enabled,
                rename_enabled: r.rename_enabled,
                rename_reason: r.rename_reason.unwrap_or_default().into(),
                delete_enabled: r.delete_enabled,
                delete_reason: r.delete_reason.unwrap_or_default().into(),
            })
            .collect();
        put(&mut ov.rows, rows, |m| b.set_rows(m));
        b.set_notice(v.notice.unwrap_or_default().into());
        b.set_result_open(v.result.is_some());
        let (heading, lines) = v.result.map_or_else(
            || (String::new(), Vec::new()),
            |r| {
                (
                    r.heading,
                    r.items
                        .into_iter()
                        .map(|i| OvLine {
                            text: i.text.into(),
                            can_go: i.goes_to.is_some(),
                        })
                        .collect(),
                )
            },
        );
        b.set_result_heading(heading.into());
        put(&mut ov.lines, lines, |m| b.set_result_lines(m));
    }
    b.set_rename_refusal(ov.rename_refusal.as_str().into());
    // FH-17.
    let asked = ov
        .delete
        .and_then(|id| session.refuge_delete_question(&ctl.model, id));
    if asked.is_none() {
        ov.delete = None;
    }
    let label = ov
        .delete
        .map(|id| format!("Delete {}", ctl.model.refuge_name(id)))
        .unwrap_or_default();
    b.set_delete_question(asked.unwrap_or_default().into());
    b.set_delete_label(label.into());
    // The add dialog.
    let stage = session.add_stage();
    b.set_add_open(stage.is_some());
    if let Some(stage) = stage {
        let name = session.add_name().to_owned();
        let shown = match stage {
            AddStage::Name => texts::FH_11.to_owned(),
            AddStage::Start => texts::fill(texts::FH_12, &[("name", &name)]),
            AddStage::Band => texts::fill(texts::FH_14, &[("name", &name)]),
        };
        b.set_add_title(shown.into());
        b.set_add_stage(match stage {
            AddStage::Name => 0,
            AddStage::Start => 1,
            AddStage::Band => 2,
        });
        b.set_add_refusal(
            session
                .add_name_refusal(&ctl.model)
                .unwrap_or_default()
                .into(),
        );
        b.set_add_next_enabled(session.add_next_enabled(&ctl.model));
        let last = match stage {
            AddStage::Name => false,
            AddStage::Start => !matches!(session.add_chosen(), Some(StartFrom::Copy(_))),
            AddStage::Band => true,
        };
        let next = match (stage, last) {
            (AddStage::Name, _) | (AddStage::Start, true) => "Next".to_owned(),
            _ => format!("Add {name}"),
        };
        b.set_add_next_label(next.into());
        let chosen = session.add_chosen();
        let choices: Vec<OvChoice> = session
            .add_choices(&ctl.model)
            .into_iter()
            .map(|c| {
                let (label, sub) = match c {
                    StartFrom::Preset(p) => refugium_view::create::cards::preset_card(
                        p,
                        refugium_view::dashboard::format::Dating::Unknown,
                    )
                    .map_or_else(
                        || (p.to_owned(), String::new()),
                        |c| (c.title, c.blurb.to_owned()),
                    ),
                    StartFrom::BuildMyOwn => {
                        let c = refugium_view::create::cards::build_my_own_card(false);
                        (c.title, c.blurb.to_owned())
                    }
                    StartFrom::Copy(id) => (
                        texts::fill(texts::FH_13, &[("refuge name", &ctl.model.refuge_name(id))]),
                        texts::FH_13_SUB.to_owned(),
                    ),
                };
                OvChoice {
                    label: label.into(),
                    sub: sub.into(),
                    chosen: chosen == Some(c),
                    reason: ctl.model.start_from_refusal(c).unwrap_or_default().into(),
                }
            })
            .collect();
        put(&mut ov.choices, choices, |m| b.set_add_choices(m));
        let band = session.add_band();
        let bands: Vec<OvBand> = Band::ALL
            .iter()
            .map(|x| OvBand {
                label: x.title().into(),
                caption: x.caption().into(),
                chosen: *x == band,
            })
            .collect();
        put(&mut ov.bands, bands, |m| b.set_add_bands(m));
    }
}

/// Start `job` (an explicit overview action's save, or Done's): the thread runs it.
fn spawn_save(app: &AppWindow, c: &Shared, job: SaveJob) {
    c.borrow_mut().save.saving = true;
    if !spawn(app, c, move || JobDone::Save(job.run())) {
        let mut ctl = c.borrow_mut();
        ctl.save.saving = false;
        ctl.save.session.close();
        ctl.drop_chooser_answers();
    }
}

/// After a save ended while Done waits: the next due save, or the overview.
pub(super) fn done_continue(app: &AppWindow, c: &Shared) {
    let job = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        if !ctl.save.session.done_waiting() || ctl.save.saving {
            return;
        }
        let restore = ctl.save.restore.clone();
        with_restore(&restore, |r| ctl.save.session.done_step(&mut ctl.model, r))
    };
    if let Some(job) = job {
        spawn_save(app, c, job);
    }
}

/// Header Done: close an open editor or picker, write the due save, then the overview. The
/// handler is asserted in debug builds to leave only when nothing is due.
fn done(app: &AppWindow, c: &Shared) {
    done_via(app, c, |s, m, r| s.press_done(m, r));
}

/// Step 3 removed a refuge: when it was the target being edited, Done runs (save, overview).
pub(crate) fn refuge_removed(app: &AppWindow, c: &Shared) {
    done_via(app, c, |s, m, r| s.refuge_removed(m, r));
}

fn done_via(
    app: &AppWindow,
    c: &Shared,
    press: impl Fn(&mut SaveSession, &mut CreateModel, &mut RestoreModel) -> Option<SaveJob>,
) {
    let job = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        if ctl.save.saving {
            // Done waits for the running save: its end calls `done_continue`.
            let restore = ctl.save.restore.clone();
            let _ = with_restore(&restore, |r| {
                press(&mut ctl.save.session, &mut ctl.model, r)
            });
            None
        } else {
            let restore = ctl.save.restore.clone();
            with_restore(&restore, |r| {
                press(&mut ctl.save.session, &mut ctl.model, r)
            })
        }
    };
    if let Some(job) = job {
        spawn_save(app, c, job);
    }
    {
        let ctl = c.borrow();
        if ctl.save.session.focus() == Focus::Overview {
            let restore = ctl.save.restore.clone();
            debug_assert!(
                !ctl.save.saving
                    && !with_restore(&restore, |r| ctl.save.session.is_due_with(&ctl.model, r))
            );
        }
    }
    refresh(app, c);
}

pub(super) fn wire(app: &AppWindow, ctl: &Shared) {
    let b = app.global::<OverviewBridge>();
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_done(move || {
        if let Some(app) = w.upgrade() {
            done(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_edit_refuge(move |i| {
        let Some(app) = w.upgrade() else { return };
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let ids = ctl.save.session.overview_row_ids(&ctl.model);
            let id = usize::try_from(i)
                .ok()
                .and_then(|i| ids.get(i).copied())
                .map(|id| id.unwrap_or(RefugeId(0)));
            if let Some(id) = id {
                ctl.save.session.edit_refuge(&mut ctl.model, id);
            }
            ctl.save.session.clear_addendum();
        }
        crate::create_round::start_due_path_call(&app, &c);
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_edit_refugium(move || {
        let Some(app) = w.upgrade() else { return };
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            ctl.save.session.edit_refugium(&mut ctl.model);
        }
        crate::create_round::start_due_path_call(&app, &c);
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_rename_commit(move |i, text| {
        let Some(app) = w.upgrade() else { return };
        let bridge = app.global::<OverviewBridge>();
        if bridge.get_renaming() != i {
            return;
        }
        let job = {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let ids = ctl.save.session.overview_row_ids(&ctl.model);
            let id = usize::try_from(i)
                .ok()
                .and_then(|i| ids.get(i).copied())
                .flatten();
            let restore = ctl.save.restore.clone();
            let Some(id) = id else { return };
            match with_restore(&restore, |r| {
                ctl.save.session.rename_refuge(&mut ctl.model, r, id, &text)
            }) {
                Ok(job) => {
                    ctl.save.ov.rename_refusal.clear();
                    bridge.set_renaming(-1);
                    job
                }
                Err(why) => {
                    ctl.save.ov.rename_refusal = why;
                    None
                }
            }
        };
        if let Some(job) = job {
            spawn_save(&app, &c, job);
        }
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_delete_ask(move |i| {
        let Some(app) = w.upgrade() else { return };
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let ids = ctl.save.session.overview_row_ids(&ctl.model);
            ctl.save.ov.delete = usize::try_from(i)
                .ok()
                .and_then(|i| ids.get(i).copied())
                .flatten();
        }
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_delete_cancel(move || {
        let Some(app) = w.upgrade() else { return };
        c.borrow_mut().save.ov.delete = None;
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_delete_confirm(move || {
        let Some(app) = w.upgrade() else { return };
        let job = {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let id = ctl.save.ov.delete.take();
            let restore = ctl.save.restore.clone();
            id.and_then(|id| {
                with_restore(&restore, |r| {
                    ctl.save.session.delete_refuge(&mut ctl.model, r, id)
                })
                .ok()
                .flatten()
            })
        };
        if let Some(job) = job {
            spawn_save(&app, &c, job);
        }
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_add(move || {
        let Some(app) = w.upgrade() else { return };
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let _ = ctl.save.session.add_start(&ctl.model);
            ctl.save.session.clear_addendum();
        }
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_add_name_edited(move |t| {
        let Some(app) = w.upgrade() else { return };
        c.borrow_mut().save.session.add_set_name(&t);
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_add_pick(move |i| {
        let Some(app) = w.upgrade() else { return };
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let choices = ctl.save.session.add_choices(&ctl.model);
            if let Some(ch) = usize::try_from(i)
                .ok()
                .and_then(|i| choices.get(i).copied())
            {
                ctl.save.session.add_choose(ch);
            }
        }
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_add_band_pick(move |i| {
        let Some(app) = w.upgrade() else { return };
        if let Some(band) = usize::try_from(i).ok().and_then(|i| Band::ALL.get(i)) {
            c.borrow_mut().save.session.add_set_band(*band);
        }
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_add_next(move || {
        let Some(app) = w.upgrade() else { return };
        let job = {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let restore = ctl.save.restore.clone();
            with_restore(&restore, |r| ctl.save.session.add_next(&mut ctl.model, r))
                .ok()
                .flatten()
        };
        if let Some(job) = job {
            spawn_save(&app, &c, job);
        }
        crate::create_round::start_due_path_call(&app, &c);
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_add_back(move || {
        let Some(app) = w.upgrade() else { return };
        c.borrow_mut().save.session.add_back();
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_add_cancel(move || {
        let Some(app) = w.upgrade() else { return };
        c.borrow_mut().save.session.add_cancel();
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_check(move || {
        let Some(app) = w.upgrade() else { return };
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let model = &ctl.model;
            let session = &mut ctl.save.session;
            ctl.node.with_ref(|n| session.press_check(model, n));
        }
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_mint(move || {
        let Some(app) = w.upgrade() else { return };
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let model = &mut ctl.model;
            let session = &mut ctl.save.session;
            ctl.node.with_ref(|n| session.press_mint(model, n));
        }
        crate::create_round::start_due_path_call(&app, &c);
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_go(move |i| {
        let Some(app) = w.upgrade() else { return };
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let goes = ctl
                .save
                .session
                .check_result()
                .and_then(|r| usize::try_from(i).ok().and_then(|i| r.items.get(i)))
                .and_then(|l| l.goes_to);
            if let Some(g) = goes {
                let _: bool = ctl.save.session.go_to(&mut ctl.model, g);
                let _ = GoesTo::Overview;
            }
        }
        crate::create_round::start_due_path_call(&app, &c);
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_continue_pressed(move || {
        if let Some(app) = w.upgrade() {
            c.borrow_mut().save.session.clear_addendum();
            reopen_continue(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_restore_pressed(move || {
        if let Some(app) = w.upgrade() {
            reopen_restore(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_addendum(move || {
        let Some(app) = w.upgrade() else { return };
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            let _ = ctl.save.session.press_addendum(&ctl.model);
        }
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_save_as(move || {
        if let Some(app) = w.upgrade() {
            c.borrow_mut().save.session.clear_addendum();
            header_save_as(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_close(move || {
        let Some(app) = w.upgrade() else { return };
        let minted = c.borrow().save.session.reopen_question().is_some();
        if minted {
            c.borrow_mut().save.session.reopen_go_back();
            refresh(&app, &c);
        } else {
            close_item(&app, &c, false);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_new_refugium(move || {
        if let Some(app) = w.upgrade() {
            c.borrow_mut().save.session.clear_addendum();
            start_new(&app, &c, NewWork::Create);
        }
    });
}
