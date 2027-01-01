//! The policy card of a wallet's page (`rw-restore-shows-device-policy`): binds refugium-view's
//! `restore::policy` to `PolicyBridge`. It lives beside Balance, at whose latest read the policy is
//! made. The policy is made on a worker thread when the page opens, so that a button `mr`'s answer
//! turns off is off before it is pressed, and again when what it is made from changes. Its save dialog
//! also takes a signing device's registration file from Restore ([`open_device_save`]).
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use refugium_node::node::Node;
use refugium_view::balance::BalanceModel;
use refugium_view::balance::title::title_line;
use refugium_view::create::{self, SaveResult};
use refugium_view::restore::RestoreModel;
use refugium_view::restore::policy::{
    self as words, Policy, PolicyCall, other_variants, policy_call, run_policy,
};
use refugium_view::saveload::file::{self, StdOps};
use slint::ComponentHandle;

use super::{Shared, shown_wallet, strings};
use crate::restore_round::SavedAt;
use crate::ui::{AppWindow, PolicyBridge, RoundBridge, ShellBridge};
use crate::{diag, worker};

type Made = (PolicyCall, Result<Policy, String>);

/// The card's state, this session (nothing is stored).
pub(super) struct PolicyCtl {
    /// The wallet (k, e) the card shows.
    wallet: Option<(usize, u64)>,
    open: bool,
    /// The policy made last, and what it was made from.
    made: Option<Made>,
    /// A worker makes a policy now.
    running: bool,
    tx: Sender<Made>,
    rx: Receiver<Made>,
    /// What the open save dialog writes.
    saving: Option<Saving>,
    ask_replace: bool,
    /// The path the replace question named: "Replace" writes only it.
    asked: Option<String>,
    message: String,
    /// T-DP-07 after a save.
    saved: String,
}

/// What the save dialog writes.
enum Saving {
    /// The card's policy: what the holder saw is what is written.
    Policy(Policy),
    /// A signing device's registration file, from Restore's device panel.
    Device {
        bytes: Vec<u8>,
        /// Called with the path once the file is saved.
        done: SavedAt,
    },
}

impl Saving {
    fn save(&self, path: &Path, replace: bool) -> SaveResult {
        match self {
            Saving::Policy(p) => p.save(path, replace),
            Saving::Device { .. } if !replace && path.exists() => SaveResult::AskReplace,
            Saving::Device { bytes, .. } => match file::write_private(path, bytes) {
                Ok(()) => SaveResult::Saved,
                Err(e) => {
                    SaveResult::Failed(refugium_view::restore::texts::registration_not_saved(e))
                }
            },
        }
    }
}

impl PolicyCtl {
    pub(super) fn new() -> Self {
        let (tx, rx) = channel();
        PolicyCtl {
            wallet: None,
            open: false,
            made: None,
            running: false,
            tx,
            rx,
            saving: None,
            ask_replace: false,
            asked: None,
            message: String::new(),
            saved: String::new(),
        }
    }

    fn close_save(&mut self) {
        self.saving = None;
        self.ask_replace = false;
        self.asked = None;
        self.message.clear();
    }

    /// The policy, when `mr` made one.
    fn policy(&self) -> Option<&Policy> {
        self.made.as_ref()?.1.as_ref().ok()
    }
}

/// What the card needs of the models.
pub(super) struct Seen {
    device: Option<&'static str>,
    call: Option<PolicyCall>,
    /// Balance's text while it shows no amounts.
    waits: String,
    variants: Vec<usize>,
}

pub(super) fn see(balance: &BalanceModel, r: &RestoreModel, n: &Node, at: (usize, u64)) -> Seen {
    let call = policy_call(r, balance, n, at);
    Seen {
        device: words::script_notice(r, n, at),
        waits: if call.is_some() {
            String::new()
        } else {
            balance.balance(r, n, Duration::ZERO).lines.join("\n")
        },
        call,
        variants: other_variants(r, balance, n, at),
    }
}

/// Bind the buttons.
pub(super) fn install(app: &AppWindow, ctl: &Shared) {
    let b = app.global::<PolicyBridge>();
    b.set_heading(words::POLICY_HEADING.into());
    b.set_copy_label(refugium_view::balance::COPY_LABEL.into());
    b.set_save_label(words::POLICY_SAVE.into());
    b.set_save_field_label(create::SAVE_FIELD_LABEL.into());
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_toggle(move || {
        {
            let p = &mut c.borrow_mut().policy;
            p.open = !p.open;
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_copy(move || {
        let Some(app) = w.upgrade() else { return };
        // As Receive's address: out of the clipboard's history, cleared after 60 seconds.
        let text = c.borrow().policy.policy().map(|p| p.text.clone());
        if let Some(text) = text {
            app.global::<RoundBridge>()
                .invoke_copy_excluded(text.into());
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_open_save(move || {
        let Some(app) = w.upgrade() else { return };
        {
            let mut ctl = c.borrow_mut();
            let Some(policy) = ctl.policy.policy().filter(|p| p.file.is_ok()).cloned() else {
                return;
            };
            ctl.policy.saved.clear();
            let name = policy.file_name.clone();
            open_save(&app, &mut ctl, &name, Saving::Policy(policy));
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_save(move || {
        if let Some(app) = w.upgrade() {
            save(&app, &c, false);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_replace(move || {
        if let Some(app) = w.upgrade() {
            save(&app, &c, true);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_cancel_save(move || {
        {
            let p = &mut c.borrow_mut().policy;
            if p.ask_replace {
                // Back to the dialog; nothing is written.
                p.ask_replace = false;
                p.asked = None;
            } else {
                p.close_save();
            }
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_made(move || {
        {
            let p = &mut c.borrow_mut().policy;
            p.running = false;
            while let Ok(made) = p.rx.try_recv() {
                p.made = Some(made);
            }
        }
        redraw(&w, &c);
    });
}

/// Open the dialog at `<home>/<file_name>`.
fn open_save(app: &AppWindow, ctl: &mut super::Ctl, file_name: &str, what: Saving) {
    let path = ctl.home.join(file_name);
    app.global::<PolicyBridge>()
        .set_save_path(path.display().to_string().into());
    ctl.policy.close_save();
    ctl.policy.saving = Some(what);
}

/// Restore's device panel: ask where a signing device's registration file goes, write it there and
/// call `done` with the path.
pub(super) fn open_device_save(
    app: &AppWindow,
    c: &Shared,
    file_name: &str,
    bytes: Vec<u8>,
    done: SavedAt,
) {
    let what = Saving::Device { bytes, done };
    open_save(app, &mut c.borrow_mut(), file_name, what);
    redraw(&app.as_weak(), c);
}

/// The dialog's "Save", or the replace question's "Replace".
fn save(app: &AppWindow, c: &Shared, replace: bool) {
    let path = app.global::<PolicyBridge>().get_save_path().to_string();
    let mut saved = None;
    {
        let p = &mut c.borrow_mut().policy;
        let replace = replace && p.asked.as_deref() == Some(path.as_str());
        p.asked = None;
        let Some(what) = p.saving.as_ref() else {
            return;
        };
        let result = match file::export_refusal(&StdOps, Path::new(&path)) {
            Some(t) => SaveResult::Failed(t),
            None => what.save(Path::new(&path), replace),
        };
        match result {
            SaveResult::Saved => {
                match p.saving.take() {
                    Some(Saving::Device { done, .. }) => saved = Some(done),
                    _ => p.saved = words::policy_saved(&path),
                }
                p.close_save();
            }
            SaveResult::NothingToSave | SaveResult::Waits => p.close_save(),
            SaveResult::AskReplace => {
                p.ask_replace = true;
                p.asked = Some(path.clone());
                p.message.clear();
            }
            SaveResult::Failed(t) => {
                p.ask_replace = false;
                p.message = t;
            }
        }
    }
    redraw(&app.as_weak(), c);
    if let Some(done) = saved {
        done(app, &path);
    }
}

/// Draw this card and nothing else of the page.
fn redraw(w: &slint::Weak<AppWindow>, c: &Shared) {
    let Some(app) = w.upgrade() else { return };
    let shown = shown_wallet(&app);
    let refuge = app.global::<ShellBridge>().get_wallet_title();
    let mut guard = c.borrow_mut();
    let ctl = &mut *guard;
    let (model, node) = (&ctl.model, &ctl.node);
    let seen = shown.map(|at| {
        ctl.restore
            .with_model(|r| node.with_ref(|n: &Node| see(model, r, n, at)))
    });
    draw(&app, &mut ctl.policy, shown, refuge.as_str(), seen);
}

/// Draw the card for the wallet shown (`None`: another screen), and start the worker when the policy
/// held is not the one wanted.
pub(super) fn draw(
    app: &AppWindow,
    p: &mut PolicyCtl,
    shown: Option<(usize, u64)>,
    refuge: &str,
    seen: Option<Seen>,
) {
    if p.wallet != shown {
        p.wallet = shown;
        p.open = false;
        p.made = None;
        p.saved.clear();
        // A device's file is not of the wallet shown here.
        if !matches!(p.saving, Some(Saving::Device { .. })) {
            p.close_save();
        }
    }
    let b = app.global::<PolicyBridge>();
    b.set_save_open(p.saving.is_some());
    b.set_save_ask_replace(p.ask_replace);
    b.set_save_question(create::replace_question(b.get_save_path().as_str()).into());
    b.set_save_message(p.message.as_str().into());
    let (Some((_, e)), Some(seen)) = (shown, seen) else {
        return;
    };
    b.set_intro(words::policy_intro(title_line(refuge, e)).into());

    let mut reason = seen.waits;
    // Never the policy of an older read.
    if p.made.as_ref().map(|(from, _)| from) != seen.call.as_ref() {
        p.made = None;
    }
    if let Some(call) = seen.call.filter(|_| p.made.is_none()) {
        reason = refugium_view::mr_panel::WORKING.to_owned();
        if !p.running {
            p.running = start(app, p.tx.clone(), call);
        }
    }
    let (text, copy, save) = match p.made.as_ref().map(|(_, m)| m) {
        None => ("", false, false),
        Some(Err(line)) => {
            reason.clone_from(line);
            (line.as_str(), false, false)
        }
        Some(Ok(policy)) => {
            if let Err(why) = &policy.file {
                reason.clone_from(why);
            }
            (policy.text.as_str(), true, policy.file.is_ok())
        }
    };
    // Above the buttons: what someone must know before the policy is copied.
    let mut amber: Vec<String> = seen
        .variants
        .iter()
        .map(words::policy_other_variant)
        .collect();
    amber.extend(p.policy().into_iter().flat_map(|m| m.amber.iter().cloned()));
    b.set_amber(strings(&amber));
    b.set_open(p.open);
    b.set_toggle_label(
        if p.open {
            words::POLICY_HIDE
        } else {
            words::POLICY_SHOW
        }
        .into(),
    );
    b.set_show_enabled(p.made.is_some());
    b.set_copy_enabled(copy);
    b.set_save_enabled(save);
    b.set_reason(reason.as_str().into());
    b.set_text(if p.open { text } else { "" }.into());
    b.set_saved(p.saved.as_str().into());
    b.set_notes(strings(&words::policy_notes(seen.device)));
}

fn start(app: &AppWindow, tx: Sender<Made>, call: PolicyCall) -> bool {
    let weak = app.as_weak();
    let started = worker::spawn_blocking(
        move || {
            let policy = run_policy(&call);
            (call, policy)
        },
        move |made: Made| {
            let _ = tx.send(made);
            if let Some(app) = weak.upgrade() {
                app.global::<PolicyBridge>().invoke_made();
            }
        },
    );
    if let Err(e) = &started {
        diag!("Policy not made: {e:?}");
    }
    started.is_ok()
}
