//! W2 phase A (spec §W2-6, §W2-7): "The sitting" section's controller: the two pickers,
//! Export and the start of the sitting, "Copy the command", and reading the hand-back.
//! Every rule and text is the model's; this module forwards and draws.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, channel};

use refugium_view::create::sitting::{
    CHOOSE_FOLDER, EXPORT_BUTTON, ExportOutcome, Found, Plate, Platform, ReadOutcome, StartText,
};
use refugium_view::create::{self, CreateModel, PathDone};
use slint::{ComponentHandle, ModelRc, VecModel};

use super::{Shared, redraw};
use crate::picker::{Picker, SystemPicker};
use crate::sitting_spawn::{self, EnvSnapshot, Launch};
use crate::ui::{AppWindow, CrLine, CrPlate, CreateBridge, RoundBridge};
use crate::{diag, worker};

/// "Read the hand-back" (§W2-7).
pub(super) const READ_LABEL: &str = "Read the hand-back";
/// "Read a hand-back from another file…" (§W2-7).
pub(super) const READ_OTHER_LABEL: &str = "Read a hand-back from another file…";
/// "Copy the command" (§W2-6).
pub(super) const COPY_LABEL: &str = "Copy the command";
/// "Check this plate" (§W2-10).
pub(super) const CHECK_LABEL: &str = "Check this plate";

/// What the sitting section keeps beside the model.
pub(super) struct SittingUi {
    picker: Rc<dyn Picker>,
    env: EnvSnapshot,
    /// The lead texts and command shown after Export, and whether the first is a warning.
    start: Option<(StartText, bool)>,
    /// The text of the last refused read (§W2-7), shown until a read or an export.
    refusal: String,
    /// What the last check of a plate showed (§W2-10), as `start` for the sitting.
    check: Option<(StartText, bool)>,
    launch_tx: Sender<(Option<Plate>, Launch)>,
    launch_rx: Receiver<(Option<Plate>, Launch)>,
    anchor_tx: Sender<PathDone>,
    pub(super) anchor_rx: Receiver<PathDone>,
    pub(super) anchor_running: bool,
}

impl SittingUi {
    pub(super) fn new() -> SittingUi {
        let (launch_tx, launch_rx) = channel();
        let (anchor_tx, anchor_rx) = channel();
        SittingUi {
            picker: Rc::new(SystemPicker),
            env: EnvSnapshot::from_process(),
            start: None,
            check: None,
            refusal: String::new(),
            launch_tx,
            launch_rx,
            anchor_tx,
            anchor_rx,
            anchor_running: false,
        }
    }

    pub(super) fn set_picker(&mut self, p: Rc<dyn Picker>) {
        self.picker = p;
    }

    pub(super) fn set_env(&mut self, e: EnvSnapshot) {
        self.env = e;
    }
}

/// Register the section's callbacks.
pub(super) fn wire(app: &AppWindow, ctl: &Shared) {
    let b = app.global::<CreateBridge>();
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_choose_sitting_folder(move || {
        choose_folder(&c);
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_export_plan(move || {
        if let Some(app) = w.upgrade() {
            export(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_sitting_launched(move || {
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            while let Ok((plate, l)) = ctl.sit.launch_rx.try_recv() {
                let warn = matches!(l, Launch::EndedEarly(_) | Launch::SpawnError(_));
                match plate {
                    None => {
                        ctl.sit.start =
                            sitting_spawn::shown_after(&ctl.model, &l).map(|t| (t, warn));
                    }
                    Some(p) => {
                        ctl.sit.check =
                            sitting_spawn::shown_after_check(&ctl.model, p, &l).map(|t| (t, warn));
                    }
                }
            }
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_copy_sit_command(move || {
        let command = c
            .borrow()
            .sit
            .start
            .as_ref()
            .and_then(|(t, _)| t.command.clone());
        if let (Some(app), Some(text)) = (w.upgrade(), command) {
            app.global::<RoundBridge>().invoke_copy(text.into());
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_copy_plate_command(move || {
        let command = c
            .borrow()
            .sit
            .check
            .as_ref()
            .and_then(|(t, _)| t.command.clone());
        if let (Some(app), Some(text)) = (w.upgrade(), command) {
            app.global::<RoundBridge>().invoke_copy(text.into());
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_check_plate(move |id| {
        if let (Some(app), Some(plate)) = (w.upgrade(), plate_of(id.as_str())) {
            check(&app, &c, plate);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_read_handback(move || {
        if let Some(app) = w.upgrade() {
            read(&app, &c, false);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_read_handback_other(move || {
        if let Some(app) = w.upgrade() {
            read(&app, &c, true);
        }
    });
}

/// "Choose the sitting folder…": the OS folder picker, opened at the last folder chosen.
fn choose_folder(c: &Shared) -> bool {
    let (picker, start) = {
        let ctl = c.borrow();
        (
            ctl.sit.picker.clone(),
            ctl.model.sitting_folder().map(std::path::Path::to_path_buf),
        )
    };
    match picker.pick_folder(start.as_deref()) {
        Some(p) => {
            c.borrow_mut().model.choose_sitting_folder(p);
            true
        }
        None => false,
    }
}

/// Run Export (§W2-5): on a thread with `STACK_BYTES` of stack, as the anchor call it may
/// make needs; the UI waits for it.
fn run_export(c: &Shared) -> Option<ExportOutcome> {
    let mut guard = c.borrow_mut();
    let ctl = &mut *guard;
    let api = ctl.api.clone();
    let model: &mut CreateModel = &mut ctl.model;
    ctl.node.with_ref(|node| {
        std::thread::scope(|s| {
            let h = std::thread::Builder::new()
                .name("refugium-export".into())
                .stack_size(mr_codec::par::STACK_BYTES)
                .spawn_scoped(s, || model.export_plan(node, api.as_ref()))
                .ok()?;
            h.join().ok()
        })
    })
}

/// Press "Export the plan and start the sitting" (§W2-6).
fn export(app: &AppWindow, c: &Shared) {
    c.borrow_mut().sit.start = None;
    c.borrow_mut().sit.refusal.clear();
    let mut out = run_export(c);
    if matches!(out, Some(ExportOutcome::PickFolder)) {
        // The picker opens after refusals 1 and 2 passed; cancelling exports nothing.
        out = if choose_folder(c) {
            run_export(c)
        } else {
            None
        };
    }
    if matches!(
        out,
        Some(ExportOutcome::Written(_) | ExportOutcome::Unchanged(_))
    ) {
        start_sitting(app, c);
    }
    redraw(&app.as_weak(), c);
}

/// Start the sitting after an export: in a terminal on Linux, else the text and command.
fn start_sitting(app: &AppWindow, c: &Shared) {
    let (platform, args, env, tx) = {
        let ctl = c.borrow();
        (
            ctl.model.platform(),
            ctl.model.sit_command().map(|s| s.args()),
            ctl.sit.env.clone(),
            ctl.sit.launch_tx.clone(),
        )
    };
    let Some(args) = args else { return };
    if platform == Platform::Other {
        let mut ctl = c.borrow_mut();
        let shown = ctl.model.sitting_start_text(Found {
            terminal: false,
            mr_sitting: false,
        });
        ctl.sit.start = shown.map(|t| (t, false));
        return;
    }
    let started = worker::mr_call(
        app,
        move || sitting_spawn::launch_args(&env, &args),
        move |app: &AppWindow, l| {
            let _ = tx.send((None, l));
            app.global::<CreateBridge>().invoke_sitting_launched();
        },
    );
    if let Err(e) = started {
        diag!("sitting not started: {e:?}");
    }
}

/// The plate an id of `CrPlate` names: `root`, or a key's letter.
fn plate_of(id: &str) -> Option<Plate> {
    let mut chars = id.chars();
    match (id, chars.next(), chars.next()) {
        ("root", _, _) => Some(Plate::Root),
        (_, Some(l), None) => Some(Plate::Key(l)),
        _ => None,
    }
}

fn plate_id(p: Plate) -> String {
    match p {
        Plate::Root => "root".to_owned(),
        Plate::Key(l) => l.to_string(),
    }
}

/// "Check this plate" (§W2-10): the files, then `mr-sitting verify` as `sit` is started.
fn check(app: &AppWindow, c: &Shared, plate: Plate) {
    c.borrow_mut().sit.check = None;
    let prepared = c.borrow().model.prepare_check(plate);
    let cmd = match prepared {
        Ok(cmd) => cmd,
        Err(text) => {
            if !text.is_empty() {
                c.borrow_mut().sit.check = Some((
                    StartText {
                        lines: vec![text],
                        command: None,
                    },
                    true,
                ));
            }
            redraw(&app.as_weak(), c);
            return;
        }
    };
    let (platform, env, tx) = {
        let ctl = c.borrow();
        (
            ctl.model.platform(),
            ctl.sit.env.clone(),
            ctl.sit.launch_tx.clone(),
        )
    };
    if platform == Platform::Other {
        let mut ctl = c.borrow_mut();
        let shown = ctl.model.verify_start_text(
            plate,
            Found {
                terminal: false,
                mr_sitting: false,
            },
        );
        ctl.sit.check = shown.map(|t| (t, false));
        drop(ctl);
        redraw(&app.as_weak(), c);
        return;
    }
    let args = cmd.args();
    let started = worker::mr_call(
        app,
        move || sitting_spawn::launch_args(&env, &args),
        move |app: &AppWindow, l| {
            let _ = tx.send((Some(plate), l));
            app.global::<CreateBridge>().invoke_sitting_launched();
        },
    );
    if let Err(e) = started {
        diag!("check not started: {e:?}");
    }
}

/// Press "Read the hand-back" (or "from another file…"): §W2-7; never on its own.
fn read(app: &AppWindow, c: &Shared, other: bool) {
    let from: Option<PathBuf> = if other {
        let picker = c.borrow().sit.picker.clone();
        match picker.pick_file() {
            Some(p) => Some(p),
            None => return,
        }
    } else {
        None
    };
    let out = c.borrow_mut().model.read_handback(from.as_deref());
    match out {
        ReadOutcome::Refused(t) => c.borrow_mut().sit.refusal = t,
        ReadOutcome::Read => {
            c.borrow_mut().sit.refusal.clear();
            start_anchor_call(app, c);
        }
    }
    redraw(&app.as_weak(), c);
}

/// The anchor call a read hand-back may need (§W2-9), on an mr worker thread.
pub(super) fn start_anchor_call(app: &AppWindow, c: &Shared) {
    let (call, api, tx) = {
        let ctl = c.borrow();
        if ctl.sit.anchor_running {
            return;
        }
        (
            ctl.model.anchor_call_due(),
            ctl.api.clone(),
            ctl.sit.anchor_tx.clone(),
        )
    };
    let Some(call) = call else { return };
    c.borrow_mut().sit.anchor_running = true;
    let started = worker::mr_call(
        app,
        move || create::run_path_call(call, api.as_ref()),
        move |app: &AppWindow, done| {
            let _ = tx.send(done);
            app.global::<CreateBridge>().invoke_path_ended();
        },
    );
    if let Err(e) = started {
        diag!("anchor call not started: {e:?}");
        c.borrow_mut().sit.anchor_running = false;
    }
}

fn lines(v: Vec<(String, bool)>) -> ModelRc<CrLine> {
    ModelRc::new(VecModel::from(
        v.into_iter()
            .map(|(t, w)| CrLine {
                text: t.into(),
                warning: w,
            })
            .collect::<Vec<_>>(),
    ))
}

/// Draw "The sitting" section's state.
pub(super) fn draw(
    b: &CreateBridge,
    m: &CreateModel,
    node: &refugium_node::node::Node,
    sit: &SittingUi,
) {
    let section = m.sitting_section(node);
    b.set_sitting_body(section.as_ref().map_or("", |s| s.body).into());
    b.set_sitting_choose_label(CHOOSE_FOLDER.into());
    b.set_sitting_export_label(EXPORT_BUTTON.into());
    b.set_sitting_read_label(READ_LABEL.into());
    b.set_sitting_read_other_label(READ_OTHER_LABEL.into());
    b.set_sitting_copy_label(COPY_LABEL.into());
    b.set_sitting_warning(
        section
            .as_ref()
            .and_then(|s| s.warning.clone())
            .unwrap_or_default()
            .into(),
    );
    b.set_sitting_refusal(super::strings_of(
        section.as_ref().map_or(Vec::new(), |s| s.refusal.clone()),
    ));
    b.set_sitting_stale(section.as_ref().and_then(|s| s.stale).unwrap_or("").into());
    let (start, command) = match &sit.start {
        Some((t, warn)) => (
            t.lines
                .iter()
                .enumerate()
                .map(|(i, l)| (l.clone(), *warn && i == 0))
                .collect(),
            t.command.clone().unwrap_or_default(),
        ),
        None => (Vec::new(), String::new()),
    };
    b.set_sitting_start(lines(start));
    b.set_sitting_command(command.into());
    b.set_sitting_exported(section.is_some() && m.exported_to().is_some());
    b.set_handback_refusal(sit.refusal.clone().into());
    b.set_plate_check_label(CHECK_LABEL.into());
    b.set_plates(ModelRc::new(VecModel::from(
        m.plate_warnings()
            .into_iter()
            .map(|w| CrPlate {
                id: plate_id(w.plate).into(),
                warning: w.text.into(),
                ..CrPlate::default()
            })
            .collect::<Vec<_>>(),
    )));
    let (cstart, ccommand) = match &sit.check {
        Some((t, warn)) => (
            t.lines
                .iter()
                .enumerate()
                .map(|(i, l)| (l.clone(), *warn && i == 0))
                .collect(),
            t.command.clone().unwrap_or_default(),
        ),
        None => (Vec::new(), String::new()),
    };
    b.set_plate_start(lines(cstart));
    b.set_plate_command(ccommand.into());
    b.set_handback_notice(lines(
        m.handback_notice()
            .into_iter()
            .map(|l| {
                let warn = l != create::W2_HB_05;
                (l, warn)
            })
            .collect(),
    ));
}
