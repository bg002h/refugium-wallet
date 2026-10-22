//! Create-wizard wiring (plan U3, UI §8). OWNED BY THE CREATE-WIZARD WORK,
//! together with `ui/wizard/` and refugium-view's `wizard` module.
//!
//! `install` runs once when the shell starts; `refresh` runs after every shell
//! state change. This module fills `WizardBridge` from refugium-view's
//! [`WizardModel`] and forwards the user's actions to it; it holds no rule (plan
//! lane U). The model is fed from stand-in fixtures until plan A9 and the mr
//! library (M0) exist.
//!
//! TODO(plan A9, A2): the draft and the store come from the open profile's
//! encrypted file; blocking work (key derivation, signer I/O) goes through
//! [`crate::worker::spawn_blocking`] (addendum G-6).
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;
use std::rc::Rc;

use refugium_view::app::AppView;
use refugium_view::fixtures::wizard as fx;
use refugium_view::route::Route;
use refugium_view::wizard::{
    DetailLevel, DraftStore, DraftView, EditConsequence, Lifecycle, Line, Pending, Preset,
    Resolution, Step, StepState, Tone, Verdict, WizardModel, texts,
};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::shell::{self, SharedView};
use crate::ui::{
    AppWindow, WizConfirm, WizConsent, WizLine, WizPreset, WizRailItem, WizRailStatus, WizRefusal,
    WizSection, WizStepState, WizTone, WizardBridge,
};

/// The wizard's state for one window: the model over the open draft, and the
/// next-start guidance from the profile's store (UI §10.3).
pub struct Controller {
    /// The state machine over the draft.
    pub model: WizardModel,
    /// UI §10.3's guidance, computed once from the store at open.
    pub guidance: Vec<String>,
    /// The profile the draft and the guidance belong to.
    pub profile: Option<usize>,
}

impl Controller {
    /// A controller over a draft and the profile's store.
    pub fn new(draft: DraftView, store: &DraftStore) -> Controller {
        Controller {
            model: fx::model(draft),
            guidance: store.next_start_guidance(),
            profile: None,
        }
    }

    /// The stand-in session of the open profile: a clean draft in its unit
    /// and its stored record (UI §10.3: the guidance shows at the next start).
    ///
    /// TODO(plan A9, A2): the profile's own draft and store.
    fn for_profile(view: &AppView) -> Controller {
        let p = view.active_profile();
        let unit = p.map_or("BTC", |p| p.network().unit());
        let store = p.map(fx::store_for).unwrap_or_default();
        Controller {
            profile: view.active_index(),
            ..Controller::new(fx::clean_draft_for(unit), &store)
        }
    }
}

type Shared = Rc<RefCell<Controller>>;

thread_local! {
    // The controller of the window installed last on this thread, so tests and
    // the screenshot harness can put the wizard in a state.
    static CURRENT: RefCell<Option<(Shared, SharedView)>> = const { RefCell::new(None) };
}

fn current() -> Option<(Shared, SharedView)> {
    CURRENT.with(|c| c.borrow().clone())
}

/// Wire the wizard's callbacks over the default stand-in session: a clean
/// draft and a store with no unfinished plate.
pub fn install(app: &AppWindow, view: &SharedView) {
    let ctl: Shared = Rc::new(RefCell::new(Controller::new(
        fx::clean_draft(),
        &fx::store_clean(),
    )));
    CURRENT.with(|c| *c.borrow_mut() = Some((ctl.clone(), view.clone())));
    let bridge = app.global::<WizardBridge>();

    // Every action: change the model, then push it. A refused action changes
    // nothing; the screen already shows why.
    let act = |f: Box<dyn Fn(&mut WizardModel)>| {
        let (c, v, w) = (ctl.clone(), view.clone(), app.as_weak());
        move || {
            f(&mut c.borrow_mut().model);
            after_action(&w, &c, &v);
        }
    };
    bridge.on_proceed(act(Box::new(|m| {
        let _ = m.proceed();
    })));
    bridge.on_back(act(Box::new(|m| {
        let _ = m.back();
    })));
    bridge.on_request_edit(act(Box::new(|m| {
        let _ = m.request_edit();
    })));
    bridge.on_request_abandon(act(Box::new(|m| {
        let _ = m.request_abandon();
    })));
    bridge.on_confirm_pending(act(Box::new(|m| {
        let _ = m.confirm();
    })));
    bridge.on_cancel_pending(act(Box::new(|m| {
        let _ = m.cancel();
    })));
    bridge.on_toggle_taproot(act(Box::new(|m| {
        let t = !m.taproot();
        let _ = m.set_taproot(t);
    })));

    let (c, v, w) = (ctl.clone(), view.clone(), app.as_weak());
    bridge.on_set_level(move |i| {
        if let Some(level) = usize::try_from(i)
            .ok()
            .and_then(|i| DetailLevel::ALL.get(i))
        {
            let _ = c.borrow_mut().model.set_level(*level);
        }
        after_action(&w, &c, &v);
    });
    let (c, v, w) = (ctl.clone(), view.clone(), app.as_weak());
    bridge.on_pick_preset(move |i| {
        if let Some(p) = usize::try_from(i).ok().and_then(|i| Preset::ALL.get(i)) {
            let _ = c.borrow_mut().model.select_preset(*p);
        }
        after_action(&w, &c, &v);
    });
    let (c, v, w) = (ctl.clone(), view.clone(), app.as_weak());
    bridge.on_go_to(move |n| {
        if let Some(step) = u8::try_from(n).ok().and_then(Step::from_number) {
            let _ = c.borrow_mut().model.go_to(step);
        }
        after_action(&w, &c, &v);
    });
    let (c, v, w) = (ctl.clone(), view.clone(), app.as_weak());
    bridge.on_resolve(move |i| {
        if let Ok(i) = usize::try_from(i) {
            let _ = c.borrow_mut().model.resolve(i);
        }
        after_action(&w, &c, &v);
    });
    let (c, v, w) = (ctl, view.clone(), app.as_weak());
    bridge.on_withdraw(move |i| {
        if let Ok(i) = usize::try_from(i) {
            let _ = c.borrow_mut().model.withdraw(i);
        }
        after_action(&w, &c, &v);
    });
}

/// After an action: a finished or abandoned draft leaves the wizard for the
/// Overview; otherwise the model is pushed again.
fn after_action(w: &slint::Weak<AppWindow>, c: &Shared, v: &SharedView) {
    let Some(app) = w.upgrade() else { return };
    let closed = matches!(
        c.borrow().model.lifecycle(),
        Lifecycle::Finished | Lifecycle::Abandoned
    );
    if closed && v.borrow_mut().navigate(Route::Overview).is_ok() {
        // The shell's refresh calls `refresh` below.
        shell::refresh(&app, &v.borrow());
    } else {
        push(&app, &c.borrow(), &v.borrow());
    }
}

/// Push the wizard's model after a shell state change. A finished or abandoned
/// draft is replaced by a new one when the wizard is opened again.
pub fn refresh(app: &AppWindow, view: &AppView) {
    let Some((ctl, _)) = current() else { return };
    // A draft and its stored record belong to one profile.
    if ctl.borrow().profile != view.active_index() {
        *ctl.borrow_mut() = Controller::for_profile(view);
    }
    if view.route() == Route::CreateWizard {
        let closed = matches!(
            ctl.borrow().model.lifecycle(),
            Lifecycle::Finished | Lifecycle::Abandoned
        );
        if closed {
            let guidance = ctl.borrow().guidance.clone();
            *ctl.borrow_mut() = Controller {
                guidance,
                ..Controller::for_profile(view)
            };
        }
    }
    push(app, &ctl.borrow(), view);
}

/// Replace the wizard's session (tests and the screenshot harness): a draft and
/// the profile store, then push it.
pub fn load(app: &AppWindow, draft: DraftView, store: &DraftStore) {
    let Some((ctl, view)) = current() else { return };
    *ctl.borrow_mut() = Controller {
        profile: view.borrow().active_index(),
        ..Controller::new(draft, store)
    };
    push(app, &ctl.borrow(), &view.borrow());
}

/// Run `f` on the current model, then push it (tests and the screenshot
/// harness).
pub fn with_model(app: &AppWindow, f: impl FnOnce(&mut WizardModel)) {
    let Some((ctl, view)) = current() else { return };
    f(&mut ctl.borrow_mut().model);
    push(app, &ctl.borrow(), &view.borrow());
}

fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

fn tone(t: Tone) -> WizTone {
    match t {
        Tone::Plain => WizTone::Plain,
        Tone::Muted => WizTone::Muted,
        Tone::Quorum => WizTone::Quorum,
        Tone::Heir => WizTone::Heir,
        Tone::Action => WizTone::Action,
        Tone::Done => WizTone::Done,
        Tone::Outstanding => WizTone::Outstanding,
    }
}

fn line(l: &Line) -> WizLine {
    WizLine {
        text: l.text.as_str().into(),
        tag: l.tag.as_str().into(),
        tone: tone(l.tone),
    }
}

fn shown(lines: &[Line], level: DetailLevel) -> ModelRc<WizLine> {
    model(
        lines
            .iter()
            .filter(|l| l.shown_at(level))
            .map(line)
            .collect(),
    )
}

fn state(s: StepState) -> WizStepState {
    match s {
        StepState::Done => WizStepState::Done,
        StepState::Current => WizStepState::Current,
        StepState::Open => WizStepState::Open,
        StepState::Locked => WizStepState::Locked,
    }
}

/// Fill `WizardBridge` from the model. Every string comes from refugium-view.
pub fn push(app: &AppWindow, ctl: &Controller, view: &AppView) {
    let m = &ctl.model;
    let b = app.global::<WizardBridge>();
    let level = m.level();
    let step = m.current();
    let sv = m.view();
    let draft = m.draft();

    b.set_level(level.index() as i32);
    b.set_kicker(format!("NEW SETUP · {}", draft.code).into());
    b.set_network(
        view.active_profile()
            .map_or_else(SharedString::new, |p| p.network().name().into()),
    );
    b.set_rail(model(
        Step::ALL
            .iter()
            .map(|s| WizRailItem {
                // The disc keeps the mockup's numeral; it is never spoken.
                numeral: s.numeral().into(),
                title: s.title().into(),
                state: state(m.step_state(*s)),
                visitable: m.can_visit(*s),
                // The model's reason the rail cannot go there, spoken as the
                // step's description (owner decision 2026-10-06).
                refusal: m.visit_refusal(*s).unwrap_or_default().into(),
                // The round's rail statuses (walk-2 PR 2); the stand-in has none.
                status: WizRailStatus::None,
            })
            .collect(),
    ));
    b.set_step(i32::from(step.number()));
    b.set_step_kicker(texts::fill(texts::STEP_KICKER, &[("<n>", step.numeral())]).into());
    b.set_step_spoken(
        texts::fill(texts::STEP_SPOKEN, &[("<n>", &step.number().to_string())]).into(),
    );
    b.set_heading(sv.heading.as_str().into());
    b.set_intro(sv.intro.as_str().into());
    b.set_guidance(model(
        ctl.guidance.iter().map(|g| g.as_str().into()).collect(),
    ));
    b.set_resume_note(
        m.resume_note()
            .filter(|_| {
                m.lifecycle() == Lifecycle::Draft && step == draft.resume_at.unwrap_or(step)
            })
            .unwrap_or_default()
            .into(),
    );
    b.set_stand_in(sv.stand_in.as_str().into());

    let step1 = step == Step::Setup;
    let manual = level == DetailLevel::Manual;
    b.set_show_presets(step1 && !manual);
    b.set_presets(model(
        draft
            .presets
            .iter()
            .map(|p| {
                let name = p.preset.mr_name(m.taproot());
                // The card is spoken with its paths (review GUI-M1-R2-B N4).
                let paths: Vec<&str> = p.paths.iter().map(|l| l.text.as_str()).collect();
                WizPreset {
                    spoken: format!("{} ({name}). {}. {}.", p.title, p.blurb, paths.join("; "))
                        .into(),
                    name: name.into(),
                    title: p.title.as_str().into(),
                    blurb: p.blurb.as_str().into(),
                    paths: model(p.paths.iter().map(line).collect()),
                    selected: p.preset == m.preset(),
                }
            })
            .collect(),
    ));
    // The selected preset's own notes and alternative (review GUI-M1-R2-B I2).
    let selected = draft.preset_view(m.preset()).filter(|_| step1 && !manual);
    b.set_preset_notes(model(selected.map_or_else(Vec::new, |p| {
        p.notes.iter().map(|n| n.as_str().into()).collect()
    })));
    b.set_preset_alternative(
        selected
            .and_then(|p| p.alternative.as_deref())
            .unwrap_or_default()
            .into(),
    );
    b.set_show_taproot(step1 && level == DetailLevel::Advanced && m.furthest() == Step::Setup);
    b.set_taproot(m.taproot());
    b.set_show_template(step1 && manual);
    b.set_template(draft.manual_template.as_str().into());

    b.set_sections(model(
        sv.sections
            .iter()
            .filter(|s| s.lines.iter().any(|l| l.shown_at(level)))
            .map(|s| WizSection {
                title: s.title.as_str().into(),
                lines: shown(&s.lines, level),
            })
            .collect(),
    ));
    b.set_secret_placeholder(sv.secret_placeholder.clone().unwrap_or_default().into());

    b.set_refusals(model(
        m.standing()
            .iter()
            .map(|r| {
                let (action, note) = match &r.resolution {
                    Resolution::NoOverride => (String::new(), String::new()),
                    Resolution::Consent { flag } if level.at_least_advanced() => {
                        (format!("Consent: {flag}"), String::new())
                    }
                    Resolution::Consent { .. } => {
                        (String::new(), texts::CONSENT_IN_ADVANCED.to_owned())
                    }
                    Resolution::ReturnTo(s) => (texts::back_to_step(*s), String::new()),
                };
                WizRefusal {
                    source: r.source.label().into(),
                    text: r.text.as_str().into(),
                    action: action.into(),
                    note: note.into(),
                }
            })
            .collect(),
    ));
    // Consents given here stay listed, each with its withdraw (review M5).
    b.set_withdraw_label(texts::WITHDRAW.into());
    b.set_consents(model(
        sv.consented
            .iter()
            .map(|c| WizConsent {
                text: texts::fill(texts::CONSENTED, &[("<flag>", &c.flag)]).into(),
                refusal: c.refusal.text.as_str().into(),
                can_withdraw: m.lifecycle() == Lifecycle::Draft && m.pending().is_none(),
            })
            .collect(),
    ));
    let (confirming, confirm) = match m.pending() {
        None => (false, WizConfirm::default()),
        Some(Pending::Edit { change, .. }) => (
            true,
            WizConfirm {
                title: texts::EDIT_TITLE.into(),
                note: texts::EDIT_NOTE.into(),
                items: model(consequence_lines(
                    change
                        .consequence
                        .as_ref()
                        .unwrap_or(&EditConsequence::default()),
                )),
                confirm_label: texts::EDIT_CONFIRM.into(),
                cancel_label: texts::KEEP_EVERYTHING.into(),
                // UI §8.2 and review I5: the safe choice is the primary one.
                safe_primary: true,
            },
        ),
        Some(Pending::Abandon) => (
            true,
            WizConfirm {
                title: texts::ABANDON_TITLE.into(),
                note: texts::ABANDON_NOTE.into(),
                items: model(
                    draft
                        .abandon
                        .iter()
                        .map(|a| {
                            line(&Line::new(format!("{}: {}", a.what, a.guide)).tone(Tone::Action))
                        })
                        .collect(),
                ),
                confirm_label: texts::ABANDON_CONFIRM.into(),
                cancel_label: texts::KEEP_EVERYTHING.into(),
                safe_primary: false,
            },
        ),
    };
    b.set_confirming(confirming);
    b.set_confirm(confirm);

    let revisiting = step < m.furthest();
    b.set_revisit_lead(
        if m.lifecycle() == Lifecycle::Live {
            texts::LIVE_LEAD
        } else {
            texts::REVISIT_LEAD
        }
        .into(),
    );
    b.set_revisit_note(
        if m.lifecycle() == Lifecycle::Live {
            texts::LIVE_READ_ONLY.to_owned()
        } else if revisiting {
            texts::revisiting(step)
        } else {
            String::new()
        }
        .into(),
    );
    b.set_can_edit(m.can_edit());
    b.set_can_back(step.prev().is_some_and(|p| m.can_visit(p)));
    b.set_can_abandon(m.can_abandon());
    b.set_action_label(sv.action.as_str().into());
    let verdict = m.continue_verdict();
    b.set_can_proceed(verdict.is_open());
    b.set_blocked_reason(
        match verdict {
            Verdict::Open => String::new(),
            Verdict::Closed(r) => r,
        }
        .into(),
    );
}

/// A9's consequence of a change, one line each (UI §8.2): the plates to
/// destroy, the seeds to export again, the policy sitting, the registrations
/// to delete.
fn consequence_lines(c: &EditConsequence) -> Vec<WizLine> {
    let act = |t: String| line(&Line::new(t).tone(Tone::Action));
    c.plates_to_destroy
        .iter()
        .map(|p| act(texts::fill(texts::EDIT_DESTROY, &[("<plate>", p)])))
        .chain(
            c.seeds_to_reexport
                .iter()
                .map(|s| act(texts::fill(texts::EDIT_REEXPORT, &[("<seed>", s)]))),
        )
        .chain(
            c.policy_sitting
                .then(|| act(texts::EDIT_POLICY_SITTING.to_owned())),
        )
        .chain(c.registrations_to_delete.iter().map(|r| {
            act(texts::fill(
                texts::EDIT_DELETE_REGISTRATION,
                &[("<registration>", r)],
            ))
        }))
        .collect()
}

/// Open the mainnet fixture profile on the wizard (the screenshot harness).
fn open_wizard(view: &SharedView, app: &AppWindow) {
    let index = view
        .borrow()
        .profiles()
        .iter()
        .position(|p| p.network() == refugium_view::network::Network::Mainnet);
    if let Some(i) = index {
        let ok = view.borrow_mut().select_profile(i).is_ok()
            && view.borrow_mut().navigate(Route::CreateWizard).is_ok();
        if ok {
            shell::refresh(app, &view.borrow());
        }
    }
}

/// The clean draft walked to step `n`.
fn clean_at(view: &SharedView, app: &AppWindow, n: u8) {
    open_wizard(view, app);
    with_model(app, |m| {
        while m.current().number() < n && m.proceed().is_ok() {}
    });
}

use crate::screenshot::{NARROW, Shot, WIDE};

/// The wizard's screenshot states (addendum G-18), beside the shell's
/// `wizard-create-mainnet` (step 1, wide).
pub const SHOTS: &[Shot] = &[
    Shot {
        name: "wizard-step1-narrow",
        size: NARROW,
        set: |v, a| clean_at(v, a, 1),
    },
    Shot {
        name: "wizard-step1-manual",
        size: WIDE,
        set: |v, a| {
            clean_at(v, a, 1);
            with_model(a, |m| {
                let _ = m.set_level(DetailLevel::Manual);
            });
        },
    },
    Shot {
        name: "wizard-step2",
        size: WIDE,
        set: |v, a| clean_at(v, a, 2),
    },
    Shot {
        name: "wizard-step3",
        size: WIDE,
        set: |v, a| clean_at(v, a, 3),
    },
    Shot {
        name: "wizard-step4",
        size: WIDE,
        set: |v, a| clean_at(v, a, 4),
    },
    Shot {
        name: "wizard-step4-narrow",
        size: NARROW,
        set: |v, a| clean_at(v, a, 4),
    },
    Shot {
        name: "wizard-step5",
        size: WIDE,
        set: |v, a| clean_at(v, a, 5),
    },
    Shot {
        name: "wizard-step6",
        size: WIDE,
        set: |v, a| clean_at(v, a, 6),
    },
    Shot {
        name: "wizard-step7",
        size: WIDE,
        set: |v, a| clean_at(v, a, 7),
    },
    Shot {
        name: "wizard-step8",
        size: WIDE,
        set: |v, a| clean_at(v, a, 8),
    },
    Shot {
        name: "wizard-step9-live",
        size: WIDE,
        set: |v, a| clean_at(v, a, 9),
    },
    Shot {
        name: "wizard-step2-refusals",
        size: WIDE,
        set: |v, a| {
            open_wizard(v, a);
            load(a, fx::refusals_draft(), &fx::store_clean());
            with_model(a, |m| {
                let _ = m.proceed();
            });
        },
    },
    Shot {
        name: "wizard-step2-consent-advanced",
        size: WIDE,
        set: |v, a| {
            open_wizard(v, a);
            load(a, fx::override_draft(), &fx::store_clean());
            with_model(a, |m| {
                let _ = m.proceed();
                let _ = m.set_level(DetailLevel::Advanced);
            });
        },
    },
    Shot {
        name: "wizard-step6-resumed",
        size: WIDE,
        set: |v, a| {
            open_wizard(v, a);
            load(a, fx::resumed_draft(), &fx::store_with_unfinished_plate());
        },
    },
    Shot {
        name: "wizard-step2-edit-confirm",
        size: WIDE,
        set: |v, a| {
            open_wizard(v, a);
            load(a, fx::resumed_draft(), &fx::store_clean());
            with_model(a, |m| {
                let _ = m.go_to(Step::PeopleRoles);
                let _ = m.request_edit();
            });
        },
    },
    Shot {
        name: "wizard-step1-3of5",
        size: WIDE,
        set: |v, a| {
            clean_at(v, a, 1);
            with_model(a, |m| {
                let _ = m.select_preset(Preset::ThreeOfFiveTwoHeirs);
            });
        },
    },
    Shot {
        name: "wizard-step2-consented",
        size: WIDE,
        set: |v, a| {
            open_wizard(v, a);
            load(a, fx::override_draft(), &DraftStore::default());
            with_model(a, |m| {
                let _ = m.proceed();
                let _ = m.set_level(DetailLevel::Advanced);
                let _ = m.resolve(0);
            });
        },
    },
    Shot {
        name: "wizard-step4-mint-waits",
        size: WIDE,
        set: |v, a| {
            open_wizard(v, a);
            load(a, fx::mint_waiting_draft(), &DraftStore::default());
            with_model(a, |m| {
                while m.current() < Step::CheckMint && m.proceed().is_ok() {}
            });
        },
    },
    Shot {
        name: "wizard-step8-registered",
        size: WIDE,
        set: |v, a| {
            open_wizard(v, a);
            load(a, fx::registered_at_8_draft(), &DraftStore::default());
        },
    },
    Shot {
        name: "wizard-abandon-confirm",
        size: WIDE,
        set: |v, a| {
            open_wizard(v, a);
            load(a, fx::resumed_draft(), &fx::store_clean());
            with_model(a, |m| {
                let _ = m.request_abandon();
            });
        },
    },
];
