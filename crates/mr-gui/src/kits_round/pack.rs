//! Pack, give and the yearly look (spec 9): the questions one at a time. Every rule is
//! refugium-view's `kits::pack`; this file shows a screen and hands back what was pressed.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::time::{Duration, Instant};

use refugium_view::kits::KitsModel;
use refugium_view::kits::moves::Move;
use refugium_view::kits::pack::{Answered, Giving, PackRefusal, Packing, Screen};
use refugium_view::kits::record::Pack;
use zeroize::Zeroize;

use super::{Ask, Done, Page, Rows, cut, do_move, with_page, words, writable};
use crate::create_round::Shared;
use crate::ui::AppWindow;

/// A second press inside this time answers nothing: the second click of a double click, or a held
/// Enter, would answer the next question before it is read.
const PRESS_GAP: Duration = Duration::from_millis(600);

/// The open question flow: a kit being packed or given.
pub(super) enum Flow {
    Pack(Box<Packing>),
    Give(Giving),
}

/// The rows of the open flow.
pub(super) fn flow(r: &mut Rows, page: &Page, flow: &Flow) {
    match flow {
        Flow::Give(g) => {
            r.field(4, g.text(), "word", &page.entry, &page.note);
            r.focus_last();
        }
        Flow::Pack(p) => match p.screen() {
            Screen::Title { text, .. } => {
                let (body, labels) = cut(text);
                r.field(4, body, "title", &page.entry, &page.note);
                r.focus_last();
                for label in &labels {
                    r.button(label, "cannot-find", false);
                }
            }
            Screen::Envelope(t) | Screen::SecondPlate(t) => {
                r.asked(t, &["pack-yes", "pack-no"], true);
            }
            Screen::PutBack(t) | Screen::DoNotPack(t) => r.warn(t.clone()),
            Screen::CannotFind => {}
            Screen::Close { texts, how } => {
                for (n, text) in texts.iter().enumerate() {
                    if n == 0 && *how == Pack::Bag {
                        r.field(4, text.clone(), "bag", &page.entry, &page.note);
                        r.focus_last();
                    } else {
                        r.text(text.clone());
                    }
                }
                // Spec 9.1: a pouch has no number; its button stands under the last line.
                if *how == Pack::Pouch {
                    r.button(words::BUTTON_POUCH_CLOSED, "pouch-closed", true);
                }
            }
        },
    }
}

/// The person page's [Pack it], or KP-57 in its place.
pub(super) fn pack_step(r: &mut Rows, model: &KitsModel, i: usize, name: &str) {
    match model.start_pack(i) {
        Ok(_) => r.button(words::BUTTON_PACK, "pack", true),
        Err(PackRefusal::Unmet(unmet)) => {
            for u in unmet {
                r.warn(u.text(name));
            }
        }
        Err(PackRefusal::NoOwnerName) => {
            r.warn(refugium_view::app::kits_care_words::KP_57_NO_OWNER)
        }
        Err(PackRefusal::CoinsNotMoved) => r.warn(refugium_view::app::kits_care_words::KP_74),
        Err(PackRefusal::NotNow) => {}
    }
}

/// A packed kit that is not the owner's: [Give it] and [Unpack].
pub(super) fn packed_buttons(r: &mut Rows, model: &KitsModel, i: usize) {
    if model.giving(i).is_some() {
        r.button(words::BUTTON_GIVE, "give", true);
        r.button(words::UNPACK, "unpack", true);
    }
}

/// The yearly look (KP-69) of an heir on the list: the texts and their two buttons.
pub(super) fn look(r: &mut Rows, i: usize, text: &str) {
    let (Some(a), Some(b)) = (text.find('['), text.rfind(']')) else {
        r.warn(text);
        return;
    };
    r.warn(text[..a].trim_end());
    let labels = text[a + 1..b].split("] [").collect::<Vec<_>>();
    if let [closed, gone] = labels[..] {
        r.button(closed, format!("look:{i}"), true);
        r.button(gone, format!("look-gone:{i}"), true);
    }
    let rest = text[b + 1..].trim();
    if !rest.is_empty() {
        r.warn(rest);
    }
}

/// The presses of this file; `false` for any other.
pub(super) fn press(app: &AppWindow, c: &Shared, verb: &str, index: Option<usize>) -> bool {
    match verb {
        "pack" => {
            with_page(c, |p| {
                let started = p.person_at().and_then(|i| {
                    let model = p.model.as_ref().ok()?;
                    model.start_pack(i).ok()
                });
                p.drop_steps();
                p.flow = started.map(|s| Flow::Pack(Box::new(s)));
            });
        }
        // Spec 9.1: KP-70. The packing ends; nothing is marked until it is answered.
        "cannot-find" => with_page(c, |p| {
            let Some(Flow::Pack(packing)) = p.flow.as_mut() else {
                return;
            };
            packing.cannot_find();
            if matches!(packing.screen(), Screen::CannotFind) {
                super::gone::ask(p, super::gone::Step::What);
            }
        }),
        "pack-yes" | "pack-no" => with_page(c, |p| {
            let last = p.answered.replace(Instant::now());
            if last.is_some_and(|t| t.elapsed() < PRESS_GAP) {
                return;
            }
            if let Some(Flow::Pack(packing)) = p.flow.as_mut() {
                packing.answer(verb == "pack-yes");
                p.entry.zeroize();
                p.note.clear();
            }
        }),
        "pouch-closed" => pouch_closed(app, c),
        "give" => with_page(c, |p| {
            let giving = p.person_at().and_then(|i| {
                let model = p.model.as_ref().ok()?;
                model.giving(i)
            });
            p.drop_steps();
            p.flow = giving.map(Flow::Give);
        }),
        "unpack" => {
            let asks = {
                let ctl = c.borrow();
                let page = ctl.save.kits.page.as_ref();
                page.and_then(|p| {
                    let model = p.model.as_ref().ok()?;
                    let i = p.person_at()?;
                    Some((i, model.unpack_question(i)))
                })
            };
            match asks {
                Some((_, Some(text))) => with_page(c, |p| p.ask = Some(Ask::Unpack(text))),
                Some((person, None)) => {
                    do_move(app, c, &Move::Unpack { person }, Done::Nothing);
                }
                None => {}
            }
        }
        "unpack-yes" => {
            let person = super::current(c);
            if let (Some(person), Some(Ask::Unpack(_))) = (person, super::take_ask(c)) {
                do_move(app, c, &Move::Unpack { person }, Done::Nothing);
            }
        }
        "unpack-no" => {
            super::take_ask(c);
        }
        "look" => {
            if let Some(person) = index {
                do_move(app, c, &Move::SealClosed { person }, Done::Nothing);
            }
        }
        _ => return false,
    }
    true
}

/// [The pouch is closed]: the kit is packed with today's day. While a save runs nothing is
/// marked and the question stays. A dialog's save counts too: a mark written now would go
/// to the file that a Save as is leaving.
fn pouch_closed(app: &AppWindow, c: &Shared) {
    let running = {
        let ctl = c.borrow();
        ctl.save.is_saving() || ctl.save.job_runs()
    };
    if running || !writable(c) {
        if running {
            with_page(c, |p| p.busy = true);
        }
        return;
    }
    let mv = {
        let mut ctl = c.borrow_mut();
        let Some(page) = ctl.save.kits.page.as_mut() else {
            return;
        };
        let (Ok(model), Some(Flow::Pack(packing))) = (page.model.as_ref(), page.flow.as_ref())
        else {
            return;
        };
        match packing.finish(model, "") {
            Ok(mv) => Some(mv),
            Err(Some(t)) if packing.stale(model) => {
                page.drop_steps();
                page.message = vec![t];
                None
            }
            Err(_) => None,
        }
    };
    if let Some(mv) = mv {
        do_move(app, c, &mv, Done::Nothing);
    }
}

/// What follows Enter in the flow's field.
enum Then {
    Nothing,
    Save(Move),
}

/// Enter in the title, the bag number or the typed word.
pub(super) fn entered(app: &AppWindow, c: &Shared, id: &str) {
    if !writable(c) {
        return;
    }
    let then = {
        let mut ctl = c.borrow_mut();
        let Some(page) = ctl.save.kits.page.as_mut() else {
            return;
        };
        let Ok(model) = page.model.as_ref() else {
            return;
        };
        match (id, page.flow.as_mut()) {
            ("title", Some(Flow::Pack(p))) => {
                match p.type_title(&page.entry) {
                    Ok(()) => {
                        page.entry.zeroize();
                        page.note.clear();
                        page.answered = None;
                    }
                    Err(t) => page.note = t,
                }
                Then::Nothing
            }
            ("bag", Some(Flow::Pack(p))) => match p.finish(model, &page.entry) {
                Ok(mv) => Then::Save(mv),
                Err(Some(t)) if p.stale(model) => {
                    page.drop_steps();
                    page.message = vec![t];
                    Then::Nothing
                }
                Err(Some(t)) => {
                    page.note = t;
                    Then::Nothing
                }
                Err(None) => Then::Nothing,
            },
            ("word", Some(Flow::Give(g))) => match g.answer(model, &page.entry) {
                Ok(Answered::Give(mv)) => Then::Save(mv),
                Ok(Answered::Question(next)) => {
                    *g = next;
                    page.entry.zeroize();
                    page.note.clear();
                    Then::Nothing
                }
                Err(t) if g.stale(model) => {
                    page.drop_steps();
                    page.message = vec![t];
                    Then::Nothing
                }
                Err(t) => {
                    page.note = t;
                    Then::Nothing
                }
            },
            _ => Then::Nothing,
        }
    };
    if let Then::Save(mv) = then {
        do_move(app, c, &mv, Done::Nothing);
    }
}
