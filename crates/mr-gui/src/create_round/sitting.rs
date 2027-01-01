//! W2 phase A (spec §W2-6, §W2-7): "The sitting" section's controller: the two pickers,
//! Export and the start of the sitting, "Copy the command", and reading the hand-back.
//! Every rule and text is the model's; this module forwards and draws.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, channel};

use refugium_node::identity::Identity;
use refugium_view::create::sitting::{
    CHOOSE_FOLDER, EXPORT_BUTTON, ExportOutcome, Found, LabelOutcome, Plate, Platform, ReadOutcome,
    StartText,
};
use refugium_view::create::{self, CreateModel, PathDone};
use slint::{ComponentHandle, ModelRc, Timer, TimerMode, VecModel};

use super::{Shared, redraw};
use crate::picker::{PickReply, Picker, SystemPicker};
use crate::sitting_spawn::{self, EnvSnapshot, Launch};
use crate::ui::{AppWindow, CrLine, CrPlate, CreateBridge, RoundBridge, Route, ShellBridge};
use crate::{diag, worker};

/// "Read the hand-back" (§W2-7).
pub(super) const READ_LABEL: &str = "Read the hand-back";
/// "Read the sitting's result from a file…" (§W2-7, B-14).
pub(super) const READ_OTHER_LABEL: &str = "Read the sitting's result from a file…";
/// "Copy the command" (§W2-6).
pub(super) const COPY_LABEL: &str = "Copy the command";
/// "Check this plate" (§W2-10).
pub(super) const CHECK_LABEL: &str = "Check this plate";

/// "Verify code", "Holder's check" and the "Check" beside each (§W2-10 actions 2 and 3;
/// Brian 2026-11-18, the labels are placeholders for the wording review).
pub(super) const CODE_LABEL: &str = "Verify code";
pub(super) const HOLDER_LABEL: &str = "Holder's check";
pub(super) const FIELD_CHECK_LABEL: &str = "Check";

/// How often the watch looks for the hand-back file (H-12).
const WATCH_EVERY: std::time::Duration = std::time::Duration::from_secs(1);

/// What the file at the watched path last looked like: its mtime and its length.
type FileSig = (Option<std::time::SystemTime>, u64);

/// The watch for the hand-back an export asked for (H-12).
struct Watch {
    /// `<exported_to>/refugium-handback-<plan-id>.txt`.
    path: PathBuf,
    /// The file whose read failed: not read again until it changes.
    failed: Option<FileSig>,
}

/// What one plate's two fields last showed.
#[derive(Default, Clone)]
struct PlateUi {
    code_text: String,
    code_result: String,
    holder_text: String,
    holder_result: String,
    /// W2-V-02 or W2-V-05 once the plate was checked in this sitting.
    done: Option<String>,
}

/// What the sitting section keeps beside the model.
pub(super) struct SittingUi {
    offline_preview: Option<serde_json::Value>,
    /// The typed height and time the creator said are no typing mistake (Brian 2026-12-06).
    typing_confirmed: Option<(u64, u64)>,
    selected_return: Option<PathBuf>,
    /// T24's warning is open (§W2-11 item 1).
    label_confirming: bool,
    /// The refusal of a label run that W2-L-02 does not cover (A9-3), until the next run.
    label_refusal: String,
    /// Per plate id (`root` or a key's letter): the fields' last results.
    plates: std::collections::BTreeMap<String, PlateUi>,
    picker: Rc<dyn Picker>,
    env: EnvSnapshot,
    /// The lead texts and command shown after Export, and whether the first is a warning.
    start: Option<(StartText, bool)>,
    /// The text of the last refused read (§W2-7), shown until a read or an export.
    refusal: String,
    /// What the last check of a plate showed (§W2-10), as `start` for the sitting.
    check: Option<(StartText, bool)>,
    /// How a sitting's start went, with the wallet it was started for.
    launch_tx: Sender<(Identity, Launch)>,
    launch_rx: Receiver<(Identity, Launch)>,
    anchor_tx: Sender<PathDone>,
    pub(super) anchor_rx: Receiver<PathDone>,
    pub(super) anchor_running: bool,
    /// H-12: the hand-back file watched for, from an export until it is read.
    watch: Option<Watch>,
    watch_timer: Timer,
    pub(super) backup_watch: crate::round_timers::BackupResultWatch,
    /// H-4: an OS chooser is open (on its own thread); no second one opens meanwhile.
    chooser_open: bool,
    /// The chooser's generation: an answer of an older one is dropped (the holder left its
    /// screen, or the work was replaced, while it was open).
    chooser_gen: u64,
    /// Export's folder chooser gave no folder: nothing was exported, and the section says so.
    no_folder: bool,
    pick_tx: Sender<(u64, PickFor, Option<PathBuf>)>,
    pick_rx: Receiver<(u64, PickFor, Option<PathBuf>)>,
}

/// Which press a chooser was opened for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PickFor {
    /// "Choose the sitting folder…".
    Folder,
    /// Export, which found no folder chosen yet.
    ExportFolder,
    /// "Read the sitting's result from a file…".
    Handback,
}

impl SittingUi {
    pub(super) fn new() -> SittingUi {
        let (launch_tx, launch_rx) = channel();
        let (anchor_tx, anchor_rx) = channel();
        let (pick_tx, pick_rx) = channel();
        SittingUi {
            offline_preview: None,
            typing_confirmed: None,
            selected_return: None,
            label_confirming: false,
            label_refusal: String::new(),
            plates: std::collections::BTreeMap::new(),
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
            watch: None,
            watch_timer: Timer::default(),
            backup_watch: Default::default(),
            chooser_open: false,
            chooser_gen: 0,
            no_folder: false,
            pick_tx,
            pick_rx,
        }
    }

    /// Open choosers' answers no longer apply: the screen they were opened on is left, or
    /// the work was replaced.
    pub(super) fn drop_chooser_answers(&mut self) {
        self.chooser_gen = self.chooser_gen.wrapping_add(1);
        self.no_folder = false;
    }

    /// Another wallet is open: what this section kept of the sitting before goes.
    pub(super) fn next_wallet(&mut self) {
        self.offline_preview = None;
        self.typing_confirmed = None;
        self.selected_return = None;
        self.label_confirming = false;
        self.label_refusal.clear();
        self.plates.clear();
        self.start = None;
        self.refusal.clear();
        self.check = None;
        self.watch = None;
        self.watch_timer.stop();
    }

    pub(super) fn set_picker(&mut self, p: Rc<dyn Picker>) {
        self.picker = p;
    }

    /// K1: open a saved file with the system's default program.
    pub(super) fn open_in_default_program(&self, path: &std::path::Path) -> Result<(), String> {
        self.env.open_default(path)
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
        if let Some(app) = w.upgrade() {
            open_chooser(&app, &c, PickFor::Folder);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_chooser_done(move || {
        if let Some(app) = w.upgrade() {
            finish_picks(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_export_plan(move || {
        if let Some(app) = w.upgrade() {
            export(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_review_offline(move |height, time| {
        let Some(app) = w.upgrade() else { return };
        let bridge = app.global::<CreateBridge>();
        let mut ctl = c.borrow_mut();
        let node = synced_tip(&ctl);
        let typed = height
            .trim()
            .parse::<u64>()
            .ok()
            .zip(time.trim().parse::<u64>().ok())
            .map(|(blocks, mediantime)| refugium_node::node::Tip { blocks, mediantime });
        let confirmed = typed.is_some_and(|t| ctl.sit.typing_confirmed == Some((t.blocks, t.mediantime)));
        let preview = typed
            .ok_or_else(|| "Enter the Bitcoin block height and date for this network.".to_owned())
            .and_then(|tip| {
                ctl.model.preview_offline_chain(&refugium_view::create::sitting::ChainRef {
                    tip,
                    node,
                    typing_confirmed: confirmed,
                })
            });
        // A typed value that contradicts the synced node is asked about, not believed.
        let doubt = match (&preview, typed, node) {
            (Err(e), Some(t), Some(n)) if !confirmed => {
                CreateModel::typing_doubt(t, n).is_some_and(|q| &q == e)
            }
            _ => false,
        };
        bridge.set_offline_doubt(doubt);
        match preview {
            Ok(v) => {
                use sha2::Digest as _;
                let approval_id = sha2::Sha256::digest(v.to_string().as_bytes());
                let summary = format!(
                    "Approval SHA-256: {approval_id:x}\n{} · wallet clock {}\n{}\n{}\nPeople {}\n{}\nKits {}\nExternal public key fields {}\nApproved exceptions (same seed, reordered slots, locked slots, no spending window, hot/cold seed): {}",
                    v["network"], v["clock"], CreateModel::describe_chain_reference(&v),
                    v["policy"].as_str().unwrap_or(""), v["names"], v["plan"].as_str().unwrap_or(""),
                    v["kits"], v["configuration"]["keys"], v["consents"]
                );
                bridge.set_offline_review(summary.into());
                bridge.set_offline_message("".into());
                bridge.set_offline_notice(ctl.model.offline_replacement_notice(&v).unwrap_or_default().into());
                ctl.sit.offline_preview = Some(v);
            }
            Err(e) => {
                bridge.set_offline_message(e.into());
                bridge.set_offline_review("".into());
                bridge.set_offline_notice("".into());
                ctl.sit.offline_preview = None;
            }
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_a6_edited(move || {
        if let Some(app) = w.upgrade() {
            refresh_a6_typed(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_a6_confirm(move || {
        let Some(app) = w.upgrade() else { return };
        let v = a6_verdict(&app, &c);
        c.borrow_mut().sit.typing_confirmed = v.tip.map(|t| (t.blocks, t.mediantime));
        refresh_a6_typed(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_a6_approve(move || {
        use refugium_view::create::sitting::ChainRef;
        let Some(app) = w.upgrade() else { return };
        let bridge = app.global::<CreateBridge>();
        let chain = if bridge.get_a6_node() {
            let ctl = c.borrow();
            let node = synced_tip(&ctl);
            let retained = ctl.model.retained_offline_approval().and_then(|a| {
                Some(refugium_node::node::Tip {
                    blocks: a["height"].as_u64()?,
                    mediantime: a["median_time"].as_u64()?,
                })
            });
            retained.or(node).map(|tip| ChainRef {
                tip,
                node,
                typing_confirmed: false,
            })
        } else {
            let v = a6_verdict(&app, &c);
            let ctl = c.borrow();
            let reference = unsynced_tip(&ctl);
            v.tip.filter(|_| v.approvable).map(|tip| ChainRef {
                tip,
                node: reference,
                typing_confirmed: ctl.sit.typing_confirmed == Some((tip.blocks, tip.mediantime)),
            })
        };
        let Some(chain) = chain else {
            refresh_a6_typed(&app, &c);
            return;
        };
        let preview = c.borrow_mut().model.preview_offline_chain(&chain);
        match preview {
            Ok(v) => {
                c.borrow_mut().sit.offline_preview = Some(v);
                bridge.set_offline_message("".into());
                bridge.invoke_approve_offline();
            }
            Err(e) => {
                bridge.set_offline_message(e.into());
                // A refusal that asks for a consent offers its box here.
                redraw(&w, &c);
            }
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_confirm_offline_typing(move || {
        let Some(app) = w.upgrade() else { return };
        let bridge = app.global::<CreateBridge>();
        let typed = bridge
            .get_offline_height()
            .trim()
            .parse::<u64>()
            .ok()
            .zip(bridge.get_offline_time().trim().parse::<u64>().ok());
        c.borrow_mut().sit.typing_confirmed = typed;
        bridge.invoke_review_offline(bridge.get_offline_height(), bridge.get_offline_time());
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_aside_offline(move || {
        let Some(app) = w.upgrade() else { return };
        let outcome = c.borrow_mut().model.discard_offline_approval();
        let bridge = app.global::<CreateBridge>();
        match outcome {
            Ok(()) => {
                bridge.set_sitting_guide_open(false);
                c.borrow_mut().sit.refusal.clear();
                redraw(&w, &c);
                app.global::<crate::ui::SaveLoadBridge>()
                    .invoke_header_save();
            }
            Err(e) => {
                c.borrow_mut().sit.refusal = e;
                redraw(&w, &c);
            }
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_keep_earlier_offline(move || {
        if !c.borrow_mut().model.keep_earlier_offline_approval() {
            c.borrow_mut().sit.refusal = "The earlier approval cannot be taken back: the plan was exported again since. Make a new approval.".into();
        } else {
            c.borrow_mut().sit.refusal.clear();
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_answer_backup_check(move |yes| {
        c.borrow_mut().model.answer_more_backup_check(yes);
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_approve_offline(move || {
        let Some(app) = w.upgrade() else {
            return;
        };
        let b = app.global::<CreateBridge>();
        if !c.borrow().save.session.is_open() {
            // SH-5: with no save file open, the Save dialog opens first; the approval goes on
            // once the save succeeds.
            b.set_offline_message("".into());
            crate::save_load::save_first_for_approval(&app, &c);
            return;
        }
        let mut guard = c.borrow_mut();
        let Some(v) = guard.sit.offline_preview.clone() else {
            return;
        };
        let model = &mut guard.model;
        let outcome = std::thread::scope(|s| {
            std::thread::Builder::new()
                .stack_size(mr_codec::par::STACK_BYTES)
                .spawn_scoped(s, || model.accept_offline_preview(&v))
                .ok()
                .and_then(|h| h.join().ok())
        });
        drop(guard);
        match outcome {
            Some(Ok(_)) => {
                b.set_sitting_guide_open(false);
                c.borrow_mut().model.open_step(5);
                start_sitting(&app, &c);
                arm_watch(&app, &c);
                redraw(&w, &c);
                app.global::<crate::ui::SaveLoadBridge>()
                    .invoke_header_save();
            }
            other => b.set_offline_message(
                other
                    .and_then(Result::err)
                    .unwrap_or_else(|| "Could not prepare the approved sitting.".into())
                    .into(),
            ),
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_sitting_launched(move || {
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            while let Ok((wallet, l)) = ctl.sit.launch_rx.try_recv() {
                let warn = matches!(l, Launch::EndedEarly(_) | Launch::SpawnError(_));
                if wallet == *ctl.model.wallet() {
                    ctl.sit.start = sitting_spawn::shown_after(&ctl.model, &l).map(|t| (t, warn));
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
    b.on_label_offer_open(move || {
        c.borrow_mut().sit.label_confirming = true;
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_label_cancel(move || {
        c.borrow_mut().sit.label_confirming = false;
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_label_add(move || {
        add_label(&c);
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_check_code(move |id, typed| {
        field_check(&c, id.as_str(), typed.as_str(), true);
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_check_holder(move |id, typed| {
        field_check(&c, id.as_str(), typed.as_str(), false);
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_confirm_result_check(move || {
        if let Some(app) = w.upgrade() {
            c.borrow_mut().model.confirm_offline_result_check();
            read(&app, &c, false);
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

/// Open an OS chooser for `what` without waiting for it (H-4): the chooser runs on its
/// own thread and its answer comes back through `chooser-done` to [`finish_picks`]. While
/// one is open no second opens.
fn open_chooser(app: &AppWindow, c: &Shared, what: PickFor) {
    let (picker, start, tx, generation) = {
        let mut ctl = c.borrow_mut();
        if ctl.sit.chooser_open {
            return;
        }
        ctl.sit.chooser_open = true;
        ctl.sit.no_folder = false;
        (
            ctl.sit.picker.clone(),
            crate::picker::start_dir(ctl.model.sitting_folder(), &ctl.home),
            ctl.sit.pick_tx.clone(),
            ctl.sit.chooser_gen,
        )
    };
    let weak = app.as_weak();
    let reply: PickReply = Box::new(move |answer| {
        let _ = tx.send((generation, what, answer));
        let _ = weak.upgrade_in_event_loop(|app| {
            app.global::<CreateBridge>().invoke_chooser_done();
        });
    });
    // The window shows the wait (only the three buttons that open a chooser are disabled;
    // an answer of an older generation is dropped in `finish_picks`) before the chooser
    // opens.
    redraw(&app.as_weak(), c);
    match what {
        PickFor::Folder | PickFor::ExportFolder => picker.pick_folder(start.as_deref(), reply),
        PickFor::Handback => picker.pick_file(start.as_deref(), reply),
    }
    // A picker that answered inside the call (a stub) is taken up here, not a turn later.
    finish_picks(app, c);
}

/// Take up the answers of the choosers that have ended: the chooser is closed again, then
/// each answer does what its press would have done.
fn finish_picks(app: &AppWindow, c: &Shared) {
    loop {
        let next = {
            let mut ctl = c.borrow_mut();
            let next = ctl.sit.pick_rx.try_recv().ok();
            if next.is_some() {
                ctl.sit.chooser_open = false;
            }
            next.map(|(generation, what, answer)| {
                // An answer of an older generation changes nothing.
                let current = generation == ctl.sit.chooser_gen;
                if current && what == PickFor::ExportFolder && answer.is_none() {
                    ctl.sit.no_folder = true;
                }
                (what, answer.filter(|_| current))
            })
        };
        let Some((what, answer)) = next else { break };
        match (what, answer) {
            (_, None) => {}
            (PickFor::Folder, Some(p)) => c.borrow_mut().model.choose_sitting_folder(p),
            (PickFor::ExportFolder, Some(p)) => {
                c.borrow_mut().model.choose_sitting_folder(p);
                let out = run_export(c);
                after_export(app, c, out);
            }
            (PickFor::Handback, Some(p)) => read_from(app, c, Some(p)),
        }
    }
    redraw(&app.as_weak(), c);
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
    if c.borrow().sit.chooser_open {
        return;
    }
    c.borrow_mut().sit.no_folder = false;
    // MOH A5: on a preset route with no save file open, the Save dialog comes first.
    if c.borrow().model.moh_route() && !c.borrow().save.session.is_open() {
        crate::save_load::save_first_for_export(app, c);
        return;
    }
    c.borrow_mut().sit.start = None;
    c.borrow_mut().sit.refusal.clear();
    let out = run_export(c);
    if matches!(out, Some(ExportOutcome::PickFolder)) {
        // The chooser opens after refusals 1 and 2 passed; cancelling exports nothing, and
        // an answer exports through `finish_picks`.
        open_chooser(app, c, PickFor::ExportFolder);
        return;
    }
    after_export(app, c, out);
}

/// The tip of this computer's own node when it is synced.
fn synced_tip(ctl: &super::Ctl) -> Option<refugium_node::node::Tip> {
    ctl.node.with_ref(|n| {
        if n.state() == &refugium_node::node::NodeState::Synced {
            n.session_tip()
        } else {
            None
        }
    })
}

/// Show the guide only once the plan is ready for the helper.
fn after_export(app: &AppWindow, c: &Shared, out: Option<ExportOutcome>) {
    if matches!(
        out,
        Some(ExportOutcome::Written(_) | ExportOutcome::Unchanged(_))
    ) {
        let mut ctl = c.borrow_mut();
        // An unchanged plan can still have a helper running. Pause it under the guide.
        if matches!(out, Some(ExportOutcome::Written(_))) {
            ctl.sit.watch_timer.stop();
            ctl.sit.watch = None;
        }
        let kits = ctl.model.sitting_public_kits();
        let (paths, image, legend) = ctl
            .model
            .exported_plan()
            .and_then(|bytes| mr_codec::sitting::plan::parse(bytes).ok())
            .map(|plan| {
                let svg = super::sitting_map::draw(&ctl.model, &plan, &kits);
                let image = slint::Image::load_from_svg_data(svg.as_bytes()).unwrap_or_default();
                let legend = guide_legend(&ctl.model, &plan);
                (
                    ctl.node
                        .with_ref(|node| guide_paths(&ctl.model, node, plan)),
                    image,
                    legend,
                )
            })
            .unwrap_or_default();
        let bridge = app.global::<CreateBridge>();
        let kit_lines = kits
            .into_iter()
            .map(|(name, seats)| {
                let keys = seats
                    .iter()
                    .map(|j| format!("@{j}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                if keys.is_empty() {
                    format!("{name} · MR1 wallet policy")
                } else {
                    format!("{name} · MR1 wallet policy · MK1 public keys {keys}")
                }
            })
            .collect();
        bridge.set_sitting_kit_lines(super::strings_of(kit_lines));
        bridge.set_sitting_legend(legend.into());
        bridge.set_sitting_map(image);
        bridge.set_sitting_guide_paths(ModelRc::new(VecModel::from(paths)));
        ctl.sit.offline_preview = None;
        ctl.sit.selected_return = None;
        // A retained approval keeps the height and time it was approved at, never the node's
        // newer tip (Brian 2026-12-06); otherwise the synced node's tip, when there is one.
        let tip = ctl
            .model
            .retained_offline_approval()
            .and_then(|a| {
                Some(refugium_node::node::Tip {
                    blocks: a["height"].as_u64()?,
                    mediantime: a["median_time"].as_u64()?,
                })
            })
            .or_else(|| synced_tip(&ctl));
        ctl.sit.typing_confirmed = None;
        bridge.set_offline_height(tip.map(|t| t.blocks.to_string()).unwrap_or_default().into());
        bridge.set_offline_time(
            tip.map(|t| t.mediantime.to_string())
                .unwrap_or_default()
                .into(),
        );
        bridge.set_offline_doubt(false);
        bridge.set_offline_notice("".into());
        bridge.set_offline_review("".into());
        bridge.set_offline_message("".into());
        drop(ctl);
        // MOH A6 (D11): the Approve page for every Create, Build my own too; the old raw-time field is gone.
        set_a6_page(app, c, true);
        app.global::<CreateBridge>().set_sitting_guide_open(true);
    }
    redraw(&app.as_weak(), c);
}

/// The tip of an unsynced node, when it has one: a typed height is asked about against it.
fn unsynced_tip(ctl: &super::Ctl) -> Option<refugium_node::node::Tip> {
    ctl.node.with_ref(|n| {
        if n.state() == &refugium_node::node::NodeState::Synced {
            None
        } else {
            n.session_tip()
        }
    })
}

/// MOH A6: fill the approve page of a preset route (the page shows a synced node's tip as its
/// first line; otherwise two fields ask for the height and the date). A retained approval
/// keeps its own tip: typed, it comes back in the fields; from the node, it is the first line.
fn set_a6_page(app: &AppWindow, c: &Shared, route: bool) {
    use refugium_view::create::approve as a6;
    let bridge = app.global::<CreateBridge>();
    bridge.set_a6_route(route);
    bridge.set_a6_line("".into());
    bridge.set_a6_line_more("".into());
    bridge.set_a6_confirmable(false);
    if !route {
        return;
    }
    let (retained, node, now) = {
        let ctl = c.borrow();
        let retained = ctl.model.retained_offline_approval().and_then(|a| {
            Some((
                refugium_node::node::Tip {
                    blocks: a["height"].as_u64()?,
                    mediantime: a["median_time"].as_u64()?,
                },
                a["tip_source"].as_str() == Some("node"),
            ))
        });
        (retained, synced_tip(&ctl), ctl.clock.now())
    };
    let shown = match (retained, node) {
        (Some((tip, true)), _) => Some(tip),
        (Some(_), _) => None,
        (None, node) => node,
    };
    bridge.set_a6_node(shown.is_some());
    bridge.set_a6_instruction(
        if shown.is_some() {
            a6::INSTRUCTION_NODE
        } else {
            a6::INSTRUCTION_TYPED
        }
        .into(),
    );
    bridge.set_a6_more(a6::MORE.into());
    match (shown, retained) {
        (Some(tip), _) => {
            bridge.set_a6_first_line(a6::first_line(tip).into());
            bridge.set_a6_approvable(true);
        }
        (None, Some((tip, _))) => {
            bridge.set_a6_first_line("".into());
            bridge.set_a6_height(tip.blocks.to_string().into());
            bridge.set_a6_date(a6::iso_date(tip.mediantime).into());
            // The approved values are the ones the creator already confirmed.
            c.borrow_mut().sit.typing_confirmed = Some((tip.blocks, tip.mediantime));
            refresh_a6_typed(app, c);
        }
        (None, None) => {
            bridge.set_a6_first_line("".into());
            bridge.set_a6_height("".into());
            bridge.set_a6_date(a6::iso_date(now).into());
            refresh_a6_typed(app, c);
        }
    }
}

/// The verdict on the typed height and date, as the bridge's lines and buttons show it.
fn a6_verdict(app: &AppWindow, c: &Shared) -> refugium_view::create::approve::A6Verdict {
    use refugium_view::create::approve as a6;
    let bridge = app.global::<CreateBridge>();
    let (height, date) = (bridge.get_a6_height(), bridge.get_a6_date());
    let ctl = c.borrow();
    let network = refugium_view::restore::session_network();
    let reference = unsynced_tip(&ctl);
    let first = a6::a6_check(network, &height, &date, reference, false);
    let confirmed = first
        .tip
        .is_some_and(|t| ctl.sit.typing_confirmed == Some((t.blocks, t.mediantime)));
    if confirmed {
        a6::a6_check(network, &height, &date, reference, true)
    } else {
        first
    }
}

/// Show the verdict on the typed values.
fn refresh_a6_typed(app: &AppWindow, c: &Shared) {
    use refugium_view::create::approve as a6;
    let v = a6_verdict(app, c);
    let bridge = app.global::<CreateBridge>();
    bridge.set_a6_line(v.text.clone().into());
    // Start's note on a far heir date needs a tip: without a node this is the first one there is.
    let far = v.tip.filter(|_| v.approvable).and_then(|t| {
        let dating = refugium_view::create::cards::dating_at(t);
        c.borrow().model.start_date_note(dating)
    });
    bridge.set_a6_line_more(match far {
        Some(note) => note.text.join(" ").into(),
        None if v.line == Some(a6::A6Line::C1) => a6::C1_MORE.into(),
        None => "".into(),
    });
    bridge.set_a6_confirmable(matches!(v.line, Some(a6::A6Line::C1 | a6::A6Line::Doubt)));
    bridge.set_a6_approvable(v.approvable);
    bridge.set_offline_message("".into());
}

/// The on-screen legend of the sitting guide (walk 12-05 F8, STOP-5 (a)): the plan, the
/// sitting and the print sheet name people by role token, so the guide says who each token
/// is. Screen only; it is in no file. Empty when the plan names no person.
fn guide_legend(model: &CreateModel, plan: &mr_codec::sitting::plan::Plan) -> String {
    let mut tokens: Vec<&str> = Vec::new();
    for person in plan
        .keys
        .iter()
        .map(|k| k.person.as_str())
        .chain(plan.roots.iter().map(|r| r.person.as_str()))
    {
        let token = person.trim_end_matches("-emergency");
        if !tokens.contains(&token) {
            tokens.push(token);
        }
    }
    let pairs: Vec<String> = tokens
        .into_iter()
        .map(|t| format!("{t} is {}", model.sitting_holder(t)))
        .collect();
    if pairs.is_empty() {
        String::new()
    } else {
        format!(
            "In the sitting, people are named by role: {}.",
            pairs.join(", ")
        )
    }
}

fn guide_paths(
    model: &CreateModel,
    node: &refugium_node::node::Node,
    plan: mr_codec::sitting::plan::Plan,
) -> Vec<crate::ui::GuidePath> {
    use crate::ui::GuidePath;
    use mr_codec::sitting::plan::{HotParent, Make};
    let blocks = model.seat_blocks(node);
    let usage = |seat: usize| {
        let dest = blocks
            .get(seat)
            .and_then(|b| b.spends.as_deref())
            .unwrap_or("Wallet seat");
        format!("Public key @{seat} · {dest}")
    };
    let mut rows = Vec::new();
    for key in plan.keys {
        let holder = model.sitting_holder(&key.person);
        let seed = key
            .letter
            .map_or_else(|| "Existing seed".to_string(), |l| format!("Seed {l}"));
        let (source, plate) = match key.make {
            Make::GrownRoot(n) => {
                let owner = plan
                    .roots
                    .iter()
                    .find(|r| r.number == n)
                    .map(|r| model.sitting_holder(&r.person))
                    .unwrap_or_default();
                let plate = if key.role == "creator" {
                    format!(
                        "ROOT {n} backs up this child. Keep its derivation settings and any passphrase."
                    )
                } else {
                    format!(
                        "Private seed plate for {holder}. The child also derives from ROOT {n}."
                    )
                };
                (format!("Root {n} · {owner}’s BIP-85 root"), plate)
            }
            Make::Existing => (
                "Bring the independent seed and any passphrase.".into(),
                "Keep its existing backup or make a new private seed plate.".into(),
            ),
            Make::Draws => (
                "Make a new independent seed.".into(),
                "Back up this seed on its own private plate.".into(),
            ),
        };
        rows.push(GuidePath {
            holder: format!("{holder} · {}", key.role).into(),
            source: source.into(),
            key: seed.into(),
            plate: plate.into(),
            destination: key
                .seats
                .iter()
                .map(|s| usage(s.seat as usize))
                .collect::<Vec<_>>()
                .join("\n")
                .into(),
        });
    }
    // The current exporter omits externally made seeds from the helper's job.
    // Their seats still participate in the wallet. Use only the record's presence.
    if let Some(hot) = plan.hot {
        let source = match hot.parent {
            HotParent::Letter { letter, .. } => format!("Derive from seed {letter}."),
            HotParent::Brought { person, .. } => format!(
                "Derive from {}’s brought seed.",
                model.sitting_holder(&person)
            ),
        };
        rows.push(GuidePath {
            holder: model.sitting_holder(&hot.holder).into(),
            source: source.into(),
            key: "Phone-wallet seed".into(),
            plate: if hot.plate {
                "Private phone-wallet plate requested."
            } else {
                "No phone-wallet plate requested."
            }
            .into(),
            destination: hot
                .seat
                .map_or_else(|| "Phone wallet".to_string(), |s| usage(s.seat as usize))
                .into(),
        });
    }
    rows
}

/// H-12: after an export, look for the hand-back file about once a second (replacing any
/// earlier watch: a new export watches its own path only).
pub(crate) fn arm_watch(app: &AppWindow, c: &Shared) {
    let mut guard = c.borrow_mut();
    let ctl = &mut *guard;
    if ctl.model.handback_bytes().is_some() || ctl.model.minted().is_some() {
        return;
    }
    let Some(cmd) = ctl.model.sit_command() else {
        return;
    };
    ctl.sit.watch = Some(Watch {
        path: ctl.model.offline_return_path().unwrap_or(cmd.hand_back),
        failed: None,
    });
    let (weak_app, weak_ctl) = (app.as_weak(), Rc::downgrade(c));
    ctl.sit
        .watch_timer
        .start(TimerMode::Repeated, WATCH_EVERY, move || {
            if let (Some(app), Some(c)) = (weak_app.upgrade(), weak_ctl.upgrade()) {
                watch_tick(&app, &c);
            }
        });
}

/// A tick the import needs changed: the watch may read the same file again.
pub(crate) fn watch_again(c: &Shared) {
    if let Some(w) = c.borrow_mut().sit.watch.as_mut() {
        w.failed = None;
    }
}

/// One look of the watch: stat the path (no read unless a file is there that was not
/// already refused), and read it as the button does.
fn watch_tick(app: &AppWindow, c: &Shared) {
    let sig = {
        let Ok(mut guard) = c.try_borrow_mut() else {
            return;
        };
        let ctl = &mut *guard;
        let Some(w) = ctl.sit.watch.as_ref() else {
            ctl.sit.watch_timer.stop();
            return;
        };
        let current = ctl
            .model
            .offline_return_path()
            .or_else(|| ctl.model.sit_command().map(|s| s.hand_back));
        // Read already (here or by a button), another plan or file, or Mint has run: done.
        if current.as_ref() != Some(&w.path)
            || !ctl.model.handback_notice().is_empty()
            || ctl.model.minted().is_some()
        {
            ctl.sit.watch = None;
            ctl.sit.watch_timer.stop();
            return;
        }
        if app.global::<CreateBridge>().get_sitting_guide_open() {
            return;
        }
        // Leave the watch armed, but never import beneath a file decision.
        let files = app.global::<crate::ui::SaveLoadBridge>();
        if files.get_save_open()
            || files.get_open_open()
            || files.get_list_open()
            || !files.get_delete_question().is_empty()
            || !files.get_mint_question().is_empty()
            || !files.get_open_question().is_empty()
            || app.global::<CreateBridge>().get_close_asking()
        {
            return;
        }
        // Away from Create the watch waits; it looks again on return.
        if app.global::<ShellBridge>().get_route() != Route::CreateSetup
            || (ctl.model.current_step() != ctl.model.seat_step()
                && ctl.model.offline_return_path().is_none())
            || ctl.save.overview_up()
            || ctl.sit.chooser_open
            || !app.global::<CreateBridge>().get_sitting_exported()
        {
            return;
        }
        let Ok(md) = std::fs::metadata(&w.path) else {
            return;
        };
        if !md.is_file() {
            return;
        }
        let sig: FileSig = (md.modified().ok(), md.len());
        if w.failed == Some(sig) {
            return;
        }
        sig
    };
    read(app, c, false);
    let mut ctl = c.borrow_mut();
    if ctl.model.handback_notice().is_empty() {
        if let Some(w) = ctl.sit.watch.as_mut() {
            w.failed = Some(sig);
        }
    } else {
        ctl.sit.watch = None;
        ctl.sit.watch_timer.stop();
    }
}

/// Start the sitting after an export: in a terminal on Linux, else the text and command.
fn start_sitting(app: &AppWindow, c: &Shared) {
    let (wallet, platform, args, env, tx) = {
        let ctl = c.borrow();
        (
            ctl.model.wallet().clone(),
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
            let _ = tx.send((wallet, l));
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
        ("hot", _, _) => Some(Plate::Hot),
        (_, Some(l), None) => Some(Plate::Key(l)),
        _ => None,
    }
}

/// "Add the label plate" (§W2-11 items 2 to 4): the second run on a thread with
/// `STACK_BYTES` of stack, as Export's; the UI waits for it.
fn add_label(c: &Shared) {
    let mut guard = c.borrow_mut();
    let ctl = &mut *guard;
    ctl.sit.label_confirming = false;
    ctl.sit.label_refusal.clear();
    let api = ctl.api.clone();
    let model: &mut CreateModel = &mut ctl.model;
    let out = std::thread::scope(|s| {
        let h = std::thread::Builder::new()
            .name("refugium-label".into())
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(s, || model.add_label_plate(api.as_ref()))
            .ok()?;
        h.join().ok()
    });
    // W2-L-02 is kept by the model; any other refusal is shown from here.
    if let Some(LabelOutcome::Refused(t)) = out
        && ctl.model.label_refusal().is_none()
    {
        ctl.sit.label_refusal = t;
    }
}

/// "Check" beside a field, or Enter in it (§W2-10 actions 2 and 3): the one place a typed
/// text is judged. `code` is the verify-code field, else the holder's.
fn field_check(c: &Shared, id: &str, typed: &str, code: bool) {
    let Some(plate) = plate_of(id) else { return };
    let mut guard = c.borrow_mut();
    let ctl = &mut *guard;
    let reply = if code {
        ctl.model.type_verify_code(plate, typed)
    } else {
        ctl.model.type_holder_word(plate, typed)
    };
    let ui = ctl.sit.plates.entry(id.to_owned()).or_default();
    let result = if reply.accepted {
        ui.done = Some(reply.text);
        String::new()
    } else {
        reply.text
    };
    if code {
        typed.clone_into(&mut ui.code_text);
        ui.code_result = result;
    } else {
        typed.clone_into(&mut ui.holder_text);
        ui.holder_result = result;
    }
}

fn plate_id(p: Plate) -> String {
    match p {
        Plate::Root => "root".to_owned(),
        Plate::Key(l) => l.to_string(),
        Plate::Hot => "hot".to_owned(),
    }
}

/// Press "Read the hand-back" (or "from another file…"), or the watch finds the file
/// (H-12): §W2-7. The spec's "Reading never happens on its own" is superseded for the
/// default path; see FOLLOWUPS `h12-spec-erratum`.
fn read(app: &AppWindow, c: &Shared, other: bool) {
    if other {
        open_chooser(app, c, PickFor::Handback);
    } else {
        read_from(app, c, None);
    }
}

/// Read the hand-back at `from` (`None`: the one beside the plan).
fn read_from(app: &AppWindow, c: &Shared, from: Option<PathBuf>) {
    let mut guard = c.borrow_mut();
    let first_offline =
        guard.model.offline_return_path().is_some() && guard.model.minted().is_none();
    let from = if first_offline {
        if let Some(path) = from {
            guard.sit.selected_return = Some(path);
        }
        guard.sit.selected_return.clone()
    } else {
        from
    };
    let run = guard.sit.env.runtime_dir();
    guard.model.set_runtime_dir(run);
    let model = &mut guard.model;
    let out = std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(s, || model.read_handback(from.as_deref()))
            .ok()
            .and_then(|h| h.join().ok())
    })
    .unwrap_or_else(|| ReadOutcome::Refused("Could not read the public wallet result.".into()));
    drop(guard);
    match out {
        ReadOutcome::Refused(t) => c.borrow_mut().sit.refusal = t,
        ReadOutcome::Read => {
            c.borrow_mut().sit.refusal.clear();
            if first_offline && c.borrow().model.minted().is_some() {
                app.global::<crate::ui::SaveLoadBridge>()
                    .invoke_header_save();
            } else {
                start_anchor_call(app, c);
            }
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

/// The plate rows: each warned plate with its fields, then each plate checked in this
/// sitting (while the draft still holds its state) with the sentence that checked it.
fn plate_rows(m: &CreateModel, sit: &SittingUi) -> Vec<CrPlate> {
    let none = PlateUi::default();
    let mut rows: Vec<CrPlate> = m
        .plate_warnings()
        .into_iter()
        .map(|w| {
            let id = plate_id(w.plate);
            let ui = sit.plates.get(&id).unwrap_or(&none);
            let prompt = m.holder_prompt(w.plate);
            CrPlate {
                id: id.into(),
                warning: w.text.into(),
                done: false,
                done_text: "".into(),
                holder_prompt: prompt.as_ref().map_or("", |p| p.text.as_str()).into(),
                holder_hint: prompt.as_ref().map_or("", |p| p.hint).into(),
                code_text: ui.code_text.as_str().into(),
                code_result: ui.code_result.as_str().into(),
                holder_text: ui.holder_text.as_str().into(),
                holder_result: ui.holder_result.as_str().into(),
            }
        })
        .collect();
    let states = m.plate_states();
    for (id, ui) in &sit.plates {
        let (Some(done), Some(plate)) = (&ui.done, plate_of(id)) else {
            continue;
        };
        let key = match plate {
            Plate::Root => "root 1".to_owned(),
            Plate::Key(l) => format!("key {l}"),
            Plate::Hot => "hot".to_owned(),
        };
        if states.contains_key(&key) && !rows.iter().any(|r| r.id.as_str() == id) {
            rows.push(CrPlate {
                id: id.as_str().into(),
                done: true,
                done_text: done.as_str().into(),
                ..CrPlate::default()
            });
        }
    }
    rows
}

/// Draw "The sitting" section's state.
pub(super) fn draw(
    b: &CreateBridge,
    m: &CreateModel,
    node: &refugium_node::node::Node,
    sit: &SittingUi,
) {
    let section = m.sitting_section(node);
    b.set_sitting_body(
        if m.retained_offline_approval().is_some() {
            "Complete the offline sitting and return its public result to this folder."
        } else {
            section.as_ref().map_or("", |s| s.body)
        }
        .into(),
    );
    b.set_sitting_choose_label(CHOOSE_FOLDER.into());
    b.set_sitting_export_label(EXPORT_BUTTON.into());
    b.set_sitting_read_label(READ_LABEL.into());
    b.set_sitting_read_other_label(READ_OTHER_LABEL.into());
    b.set_sitting_copy_label(COPY_LABEL.into());
    b.set_sitting_warning(
        section
            .as_ref()
            .and_then(|s| s.warning.as_ref().map(|_| "A synced Bitcoin node is unavailable. You will need a trusted block height and date for this network.".to_string()))
            .unwrap_or_default()
            .into(),
    );
    let mut refusal = section.as_ref().map_or(Vec::new(), |s| s.refusal.clone());
    if sit.no_folder {
        refusal.push(refugium_view::create::texts::NO_SITTING_FOLDER.to_owned());
    }
    b.set_sitting_refusal(super::strings_of(refusal));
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
    // MOH A7: on a preset route the instruction by route sits over today's lines.
    let a7 = if m.passes_step_3() {
        start
            .first()
            .and_then(|(first, _)| refugium_view::create::a7::instruction(first))
    } else {
        None
    };
    b.set_sitting_instruction(a7.as_ref().map_or("", |a| a.line).into());
    b.set_sitting_shows(a7.as_ref().and_then(|a| a.shows).unwrap_or("").into());
    b.set_sitting_read_always(a7.as_ref().is_some_and(|a| a.read_button));
    b.set_sitting_start(lines(start));
    b.set_sitting_command(command.into());
    b.set_sitting_exported(section.is_some() && m.exported_to().is_some());
    b.set_chooser_open(sit.chooser_open);
    b.set_wallet_sitting(m.needs_wallet_sitting());
    b.set_result_present(
        m.minted().is_none()
            && m.offline_return_path()
                .is_some_and(|p| p.is_file() || sit.selected_return.is_some()),
    );
    b.set_offline_return(m.offline_return_path().is_some() && m.minted().is_none());
    b.set_result_check(m.offline_result_check().unwrap_or_default().into());
    let network = m
        .offline_network()
        .unwrap_or_else(|| node.network().chain().to_owned());
    b.set_compare_note(CreateModel::compare_note(&network).into());
    // The retained approval's chain reference, and the notice after it was set aside.
    b.set_held_reference(
        m.retained_offline_approval()
            .filter(|_| m.minted().is_none())
            .map(|a| format!("{} To use another chain reference, set this approval aside first; backups already made from it could then not be imported.", CreateModel::describe_chain_reference(a)))
            .unwrap_or_default()
            .into(),
    );
    b.set_held_superseded(m.offline_approval_superseded());
    b.set_held_notice(
        if m.offline_approval_superseded() {
            "The earlier approval is set aside. Once you approve a new one, backups already made from the earlier approval cannot be imported. Keep the earlier approval to go back."
        } else {
            ""
        }
        .into(),
    );
    b.set_photo_status(
        if m.creator_photo_verified() {
            "Creator recovery photo verified: one backup of this wallet is known to work. No engraved plate is checked by it."
        } else {
            ""
        }
        .into(),
    );
    b.set_photo_offer(m.more_backup_check_offer().unwrap_or_default().into());
    b.set_handback_refusal(sit.refusal.clone().into());
    b.set_plate_check_label(CHECK_LABEL.into());
    let offer = m.label_offer();
    b.set_label_offer_body(offer.as_ref().map_or("", |o| o.body).into());
    b.set_label_offer_action(offer.as_ref().map_or("", |o| o.action).into());
    let confirm = m.label_confirm().filter(|_| sit.label_confirming);
    b.set_label_confirming(confirm.is_some());
    b.set_label_confirm_warning(confirm.as_ref().map_or("", |c| c.warning.as_str()).into());
    b.set_label_add_label(confirm.as_ref().map_or("", |c| c.add).into());
    b.set_label_cancel_label(confirm.as_ref().map_or("", |c| c.cancel).into());
    b.set_label_added_text(m.label_added_text().unwrap_or("").into());
    b.set_label_refusal(
        m.label_refusal()
            .unwrap_or_else(|| sit.label_refusal.clone())
            .into(),
    );
    b.set_plate_code_label(CODE_LABEL.into());
    b.set_plate_holder_label(HOLDER_LABEL.into());
    b.set_plate_field_check_label(FIELD_CHECK_LABEL.into());
    b.set_plates(ModelRc::new(VecModel::from(plate_rows(m, sit))));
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
