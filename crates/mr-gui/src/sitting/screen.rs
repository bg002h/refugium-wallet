//! The Make a root screen (S4-5 to S4-9, S4-11): the Slint window's bridge
//! wired to the cores of `root.rs`. Every text the holder reads is set here
//! from `texts.rs` or mr-codec; the `.slint` file holds none.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use mr_codec::app::root::{ENGRAVE, NONE_WARNING, TOSS_RULE};
use mr_codec::error::destroy_line;
use mr_codec::root::Source;
use refugium_view::field_guard::{FieldClass, check_length};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel, Weak};

use super::dir::{self, CoreCount};
use super::files::{self, Part};
use super::root::{self, LetterTicks, Refusal, RootOutcome};
use super::texts;
use crate::ui::{SittingBridge, SittingTexts, SittingWindow};

/// Called on the worker at the start of `draws_core`'s and `root_core`'s work:
/// a test blocks it to hold a core.
pub type CoreGate = Arc<dyn Fn() + Send + Sync>;

/// `open_with` with a no-op gate.
pub fn open(window: &SittingWindow, start: &Result<dir::Sitting, dir::StartError>) {
    open_with(window, start, Arc::new(|| {}));
}

/// The screen's state: what the Rust side knows of the window.
struct State {
    dir: PathBuf,
    cores: CoreCount,
    gate: CoreGate,
    /// Bumped by every edit (S4-11); a core result for an older value is dropped.
    generation: Arc<AtomicU64>,
    ticks: LetterTicks,
    tick_model: Rc<VecModel<bool>>,
    source: Option<Source>,
    weak: Weak<SittingWindow>,
}

type Shared = Rc<RefCell<State>>;

fn strings(v: Vec<&str>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        v.into_iter().map(SharedString::from).collect::<Vec<_>>(),
    ))
}

/// Show the screen for `start` in `window`: `Err` shows its lines only.
pub fn open_with(
    window: &SittingWindow,
    start: &Result<dir::Sitting, dir::StartError>,
    gate: CoreGate,
) {
    let b = window.global::<SittingBridge>();
    let sitting = match start {
        Ok(s) => s,
        Err(e) => {
            let lines = e.lines();
            b.set_fatal_lines(ModelRc::new(VecModel::from(
                lines
                    .into_iter()
                    .map(SharedString::from)
                    .collect::<Vec<_>>(),
            )));
            return;
        }
    };
    b.set_t(SittingTexts {
        title: texts::T1.into(),
        letters_heading: texts::T2.into(),
        letters_sub: texts::T3.into(),
        none_box: texts::T4.into(),
        none_warning: NONE_WARNING.into(),
        next: texts::T17.into(),
        source_heading: texts::T8.into(),
        toss_rule: TOSS_RULE.into(),
        show_words: texts::T18.into(),
        words_title: texts::T19.into(),
        words_intro: texts::T20.into(),
        engrave: ENGRAVE.into(),
        destroy: destroy_line().into(),
        back: texts::T26.into(),
        close_ask: texts::T28.into(),
        close_yes: texts::T29.into(),
        close_no: texts::T30.into(),
    });
    let letters: Vec<String> = (b'B'..=b'P').map(|c| char::from(c).to_string()).collect();
    b.set_letters(ModelRc::new(VecModel::from(
        letters
            .into_iter()
            .map(SharedString::from)
            .collect::<Vec<_>>(),
    )));
    b.set_options(strings(texts::T9.lines().collect()));
    b.set_draws_labels(strings(texts::T11.lines().collect()));
    b.set_pass_labels(strings(texts::T12.lines().collect()));
    let tick_model = Rc::new(VecModel::from(vec![false; 16]));
    b.set_ticks(ModelRc::from(tick_model.clone()));

    let st: Shared = Rc::new(RefCell::new(State {
        dir: sitting.path().to_path_buf(),
        cores: sitting.cores().clone(),
        gate,
        generation: Arc::new(AtomicU64::new(0)),
        ticks: LetterTicks::default(),
        tick_model,
        source: None,
        weak: window.as_weak(),
    }));
    wire(&b, &st);
}

/// Run `f` with the bridge of the window, if it is still there.
fn with_bridge<R>(st: &Shared, f: impl FnOnce(&SittingBridge<'_>) -> R) -> Option<R> {
    let w = st.borrow().weak.upgrade()?;
    let b = w.global::<SittingBridge>();
    Some(f(&b))
}

/// Run `f` with the bridge of the window behind `weak`, if it is still there.
fn with_weak<R>(weak: &Weak<SittingWindow>, f: impl FnOnce(&SittingBridge<'_>) -> R) -> Option<R> {
    let w = weak.upgrade()?;
    let b = w.global::<SittingBridge>();
    Some(f(&b))
}

/// Which part an edit belongs to (S4-11).
#[derive(Clone, Copy)]
enum Edited {
    Letters,
    Draws,
    Passphrase,
}

/// An edit (or a write failure, which counts as one): the generation is newer,
/// every part below goes back to not accepted, the result goes, the files the
/// parts below wrote are deleted, and the refusal lines of the edited part and
/// those below go. What was typed stays.
fn invalidate(st: &Shared, b: &SittingBridge<'_>, at: Edited) {
    let s = st.borrow();
    s.generation.fetch_add(1, Ordering::SeqCst);
    match at {
        Edited::Letters => {
            files::delete_from(&s.dir, Part::Draws);
            b.set_letters_ok(false);
            b.set_letters_refusal("".into());
            b.set_draws_ok(false);
            b.set_draws_refusal("".into());
            b.set_pass_refusal("".into());
        }
        Edited::Draws => {
            files::delete_from(&s.dir, Part::Passphrase);
            b.set_draws_ok(false);
            b.set_draws_refusal("".into());
            b.set_pass_refusal("".into());
        }
        Edited::Passphrase => {
            files::delete_from(&s.dir, Part::Words);
            b.set_pass_refusal("".into());
        }
    }
    b.set_result(false);
}

fn wire(b: &SittingBridge<'_>, st: &Shared) {
    let s = st.clone();
    b.on_toggle(move |i| {
        let Ok(i) = usize::try_from(i) else { return };
        {
            let mut m = s.borrow_mut();
            if i < 15 {
                m.ticks.letters[i] = !m.ticks.letters[i];
            } else if i == 15 {
                m.ticks.none = !m.ticks.none;
            } else {
                return;
            }
            let on = if i < 15 {
                m.ticks.letters[i]
            } else {
                m.ticks.none
            };
            m.tick_model.set_row_data(i, on);
        }
        with_bridge(&s, |b| invalidate(&s, b, Edited::Letters));
    });

    let s = st.clone();
    b.on_letters_next(move || {
        let (dir, ticks) = {
            let m = s.borrow();
            (m.dir.clone(), m.ticks.clone())
        };
        let result = root::letters_next(&dir, &ticks);
        with_bridge(&s, |b| match result {
            Ok(_) => {
                b.set_letters_refusal("".into());
                b.set_letters_ok(true);
            }
            Err(r) => {
                // A refusal keeps every tick; a write failure also counts as
                // an edit (S4-12).
                invalidate(&s, b, Edited::Letters);
                b.set_letters_refusal(r.line.into());
            }
        });
    });

    let s = st.clone();
    b.on_pick(move |i| {
        let source = match i {
            0 => Source::Coins,
            1 => Source::Dice,
            2 => Source::Pills,
            _ => return,
        };
        s.borrow_mut().source = Some(source);
        with_bridge(&s, |b| {
            b.set_source(i);
            invalidate(&s, b, Edited::Draws);
        });
    });

    let s = st.clone();
    b.on_draws_changed(move |_| {
        with_bridge(&s, |b| invalidate(&s, b, Edited::Draws));
    });

    let s = st.clone();
    b.on_draws_next(move || draws_next(&s));

    let s = st.clone();
    b.on_pass_changed(move |i, text| {
        with_bridge(&s, |b| {
            invalidate(&s, b, Edited::Passphrase);
            // At most 100 characters: a longer text is refused and cleared.
            if let Err(long) = check_length(&text, FieldClass::Password) {
                if i == 0 {
                    b.set_pass1("".into());
                } else {
                    b.set_pass2("".into());
                }
                b.set_pass_refusal(long.text().into());
            }
        });
    });

    let s = st.clone();
    b.on_passphrase_next(move || passphrase_next(&s));

    let s = st.clone();
    b.on_show_words(move || show_words(&s));

    let s = st.clone();
    b.on_words_back(move || {
        with_bridge(&s, |b| {
            // The words leave the screen's memory with the view.
            b.set_word_items(ModelRc::new(VecModel::<SharedString>::default()));
            b.set_words_error("".into());
            b.set_words_open(false);
        });
    });

    let s = st.clone();
    b.on_close_cancel(move || {
        with_bridge(&s, |b| b.set_close_ask(false));
    });

    let s = st.clone();
    b.on_close_confirm(move || {
        let w = s.borrow().weak.upgrade();
        if let Some(w) = w {
            let _ = w.hide();
        }
    });

    // The window's close: asks first while S3 holds any input (S4-12).
    let w = st.borrow().weak.upgrade();
    if let Some(w) = w {
        let s = st.clone();
        w.window().on_close_requested(move || {
            let asks = with_bridge(&s, |b| {
                let held = s.borrow().ticks.letters.iter().any(|t| *t)
                    || s.borrow().ticks.none
                    || b.get_source() >= 0
                    || !b.get_draws_text().is_empty()
                    || !b.get_pass1().is_empty()
                    || !b.get_pass2().is_empty();
                if held {
                    b.set_close_ask(true);
                }
                held
            })
            .unwrap_or(false);
            if asks {
                slint::CloseRequestResponse::KeepWindowShown
            } else {
                slint::CloseRequestResponse::HideWindow
            }
        });
    }
}

/// Open the words view: read the words file; a failure shows S4-T27's line only.
fn show_words(st: &Shared) {
    let dir = st.borrow().dir.clone();
    let view = root::words_view(&dir);
    with_bridge(st, |b| {
        match view {
            Ok(v) => {
                let items: Vec<SharedString> = v
                    .words
                    .iter()
                    .enumerate()
                    .map(|(i, w)| SharedString::from(format!("{}. {w}", i + 1)))
                    .collect();
                b.set_word_items(ModelRc::new(VecModel::from(items)));
                b.set_plate_line(v.plate_line.into());
                b.set_words_error("".into());
            }
            Err(line) => {
                b.set_word_items(ModelRc::new(VecModel::<SharedString>::default()));
                b.set_words_error(line.into());
            }
        }
        b.set_words_open(true);
    });
}

/// Raise the pending count for a core about to be spawned.
fn raise(b: &SittingBridge<'_>) {
    b.set_cores_pending(b.get_cores_pending() + 1);
}

/// Lower it again in the core's `done`, a dropped result included.
fn lower(b: &SittingBridge<'_>) {
    b.set_cores_pending((b.get_cores_pending() - 1).max(0));
}

fn draws_next(st: &Shared) {
    let Some(()) = with_bridge(st, |b| {
        if b.get_draws_busy() {
            return None;
        }
        Some(())
    })
    .flatten() else {
        return;
    };
    let (dir, source, cores, gate, generation) = {
        let m = st.borrow();
        let Some(source) = m.source else { return };
        (
            m.dir.clone(),
            source,
            m.cores.clone(),
            m.gate.clone(),
            m.generation.clone(),
        )
    };
    let Some(text) = with_bridge(st, |b| b.get_draws_text().to_string()) else {
        return;
    };
    if let Err(r) = root::draws_next(&dir, &text) {
        with_bridge(st, |b| {
            invalidate(st, b, Edited::Draws);
            b.set_draws_refusal(r.line.into());
        });
        return;
    }
    let at = generation.load(Ordering::SeqCst);
    with_bridge(st, |b| {
        b.set_draws_refusal("".into());
        b.set_draws_busy(true);
        raise(b);
    });
    let (weak, work_dir, current) = (st.borrow().weak.clone(), dir, generation);
    let spawned = cores.spawn(
        move || {
            gate();
            root::draws_core(&work_dir, source)
        },
        move |result: Result<(), Refusal>| {
            with_weak(&weak, |b| {
                lower(b);
                b.set_draws_busy(false);
                if current.load(Ordering::SeqCst) != at {
                    return;
                }
                match result {
                    Ok(()) => b.set_draws_ok(true),
                    Err(r) => {
                        b.set_draws_refusal(r.line.into());
                        if r.clear {
                            // The screen's own clearing: not an edit.
                            b.set_draws_text("".into());
                        }
                    }
                }
            });
        },
    );
    if let Err(e) = spawned {
        crate::diag!("could not start the draws core: {e:?}");
        with_bridge(st, |b| {
            lower(b);
            b.set_draws_busy(false);
        });
    }
}

fn passphrase_next(st: &Shared) {
    let Some(Some(())) = with_bridge(st, |b| (!b.get_pass_busy()).then_some(())) else {
        return;
    };
    let (dir, source, cores, gate, generation) = {
        let m = st.borrow();
        let Some(source) = m.source else { return };
        (
            m.dir.clone(),
            source,
            m.cores.clone(),
            m.gate.clone(),
            m.generation.clone(),
        )
    };
    let Some((first, again)) = with_bridge(st, |b| {
        (b.get_pass1().to_string(), b.get_pass2().to_string())
    }) else {
        return;
    };
    let asked = match root::passphrase_next(&dir, &first, &again) {
        Ok(a) => a,
        Err(r) => {
            with_bridge(st, |b| {
                invalidate(st, b, Edited::Passphrase);
                b.set_pass_refusal(r.line.into());
                if r.clear {
                    // The screen's own clearing: not an edit.
                    b.set_pass1("".into());
                    b.set_pass2("".into());
                }
            });
            return;
        }
    };
    let at = generation.load(Ordering::SeqCst);
    with_bridge(st, |b| {
        b.set_pass_refusal("".into());
        b.set_pass_busy(true);
        raise(b);
    });
    let t13 = asked.t13.clone().unwrap_or_default();
    let note = if asked.passphrase.is_empty() {
        texts::T15
    } else {
        texts::T16
    };
    let (weak, work_dir, current) = (st.borrow().weak.clone(), dir, generation);
    let current_in_core = current.clone();
    let spawned = cores.spawn(
        move || {
            gate();
            root::root_core(&work_dir, source, &move || {
                current_in_core.load(Ordering::SeqCst) == at
            })
        },
        move |outcome: RootOutcome| {
            with_weak(&weak, |b| {
                lower(b);
                b.set_pass_busy(false);
                if current.load(Ordering::SeqCst) != at {
                    return;
                }
                match outcome {
                    RootOutcome::Made(m) => {
                        b.set_t13(t13.into());
                        b.set_fingerprint(m.fingerprint.into());
                        b.set_note(note.into());
                        b.set_result(true);
                    }
                    RootOutcome::Refused(r) => b.set_pass_refusal(r.line.into()),
                    RootOutcome::Dropped => {}
                }
            });
        },
    );
    if let Err(e) = spawned {
        crate::diag!("could not start the root core: {e:?}");
        with_bridge(st, |b| {
            lower(b);
            b.set_pass_busy(false);
        });
    }
}
