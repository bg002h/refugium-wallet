//! A kit that is gone, a broken seal, a kit in the wrong hands and new wallets (spec 10): the
//! window. Every rule and every line is refugium-view's `kits::gone`; this file asks the
//! questions one at a time and hands back what was pressed.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::time::{Duration, Instant};

use refugium_node::node::Tip;
use refugium_view::app::kits_care_words as care;
use refugium_view::kits::gone::{self, Held, Looked, Moved};
use refugium_view::kits::moves::Move;
use refugium_view::kits::record::{GoneHow, Role};
use refugium_view::kits::states::State;
use refugium_view::kits::{KitsModel, NodeView};
use slint::ComponentHandle;

use super::{Ask, Done, Page, Rows, cut, do_move, make, row_name, take_ask, with_page, words};
use crate::create_round::Shared;
use crate::ui::{AppWindow, SaveLoadBridge};

/// The press gap of the packing, for these questions too (`pack::PRESS_GAP`).
const PRESS_GAP: Duration = Duration::from_millis(600);

/// The open question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    /// KP-70.
    What,
    /// KP-76a.
    Opened,
    /// KP-77: who got it.
    Who,
    /// KP-85.
    Empty,
}

/// What a read of the coins is for.
#[derive(Clone, Copy, Debug)]
pub(super) struct Look {
    token: u64,
    /// [Yes] at KP-85: `moved` waits for it.
    moved: bool,
}

impl Look {
    /// Whether `moved` waits for this read: it asks for the payments out too.
    pub(super) fn moved(&self) -> bool {
        self.moved
    }
}

/// One line of the spec, its bold words (`**..**` at its start) a row of their own first.
pub(super) fn line(r: &mut Rows, text: &str) {
    match text.strip_prefix("**").and_then(|t| t.split_once("** ")) {
        Some((bold, rest)) => {
            r.head(bold);
            r.warn(rest);
        }
        None => r.warn(text),
    }
}

/// The lines of a gone kit or a seed that may be copied, with KP-75's two buttons.
pub(super) fn lines(r: &mut Rows, page: &Page, model: &KitsModel, name: &str) {
    let Some((_, said)) = page.gone_lines.as_ref().filter(|(n, _)| n == name) else {
        return;
    };
    let last = gone::kp_75(model);
    for text in said {
        line(r, text);
        if *text == last {
            let (_, labels) = cut(care::KP_75);
            for (label, id) in labels.iter().zip(["newwallets", "moved"]) {
                r.button(label, id, id == "moved");
            }
        }
    }
}

/// The buttons under a person's page: [Someone else got this kit] on a packed or given kit,
/// then [This kit is gone].
pub(super) fn buttons(r: &mut Rows, model: &KitsModel, i: usize, now: &State) {
    let owner = model.people().get(i).is_some_and(|p| p.role == Role::Owner);
    if !owner && matches!(now, State::Given | State::Packed) {
        r.button(words::BUTTON_SOMEBODY, "somebody", true);
    }
    r.button(words::BUTTON_GONE, "gone", true);
}

/// The open question's rows.
pub(super) fn question(r: &mut Rows, model: &KitsModel, i: usize, step: Step, reading: bool) {
    let Some(person) = model.people().get(i) else {
        return;
    };
    r.head(row_name(model, i));
    r.button(words::ALL_KITS, "list", false);
    match step {
        Step::What => {
            let text = care::KP_70.replace("<name>", &person.name);
            r.asked(&text, &["gone-lost", "gone-destroyed"], true);
        }
        Step::Opened => {
            if let Some(text) = gone::question(model, i) {
                let (_, labels) = cut(care::KP_76A);
                r.warn(text);
                for (label, id) in labels.iter().zip(["opened-yes", "opened-no"]) {
                    r.button(label, id, true);
                }
            }
        }
        Step::Who => {
            r.text(words::BUTTON_SOMEBODY);
            let mut seen = vec![person.name.to_lowercase()];
            for (j, other) in model.people().iter().enumerate() {
                let form = other.name.to_lowercase();
                if seen.contains(&form) {
                    continue;
                }
                seen.push(form);
                r.button(&other.name, format!("who:{j}"), true);
            }
        }
        Step::Empty => {
            r.asked(care::KP_85, &["empty-yes", "empty-no"], true);
            if reading && let Some(yes) = r.out.iter_mut().find(|row| row.id == "empty-yes") {
                yes.enabled = false;
            }
        }
    }
}

/// Show `step`; a press in the same place inside the gap answers nothing.
pub(super) fn ask(p: &mut Page, step: Step) {
    p.drop_steps();
    p.ask = Some(Ask::Gone(step));
    p.answered = Some(Instant::now());
    p.message.clear();
}

/// The open question is `step`, was up long enough to be read, and a change can be saved now.
/// While a Save as runs the busy sentence is said and the question stays.
fn answered(app: &AppWindow, c: &Shared, step: Step) -> bool {
    let up = {
        let ctl = c.borrow();
        ctl.save.kits.page.as_ref().is_some_and(|p| {
            matches!(p.ask, Some(Ask::Gone(open)) if open == step)
                && p.answered.is_none_or(|t| t.elapsed() >= PRESS_GAP)
        })
    };
    if up && c.borrow().save.job_runs() {
        with_page(c, |p| p.busy = true);
        super::draw(app, c);
        return false;
    }
    up
}

/// The presses of this file; `false` for any other.
pub(super) fn press(app: &AppWindow, c: &Shared, verb: &str, index: Option<usize>) -> bool {
    match verb {
        "gone" => with_page(c, |p| ask(p, Step::What)),
        "somebody" => with_page(c, |p| ask(p, Step::Who)),
        "moved" => with_page(c, |p| ask(p, Step::Empty)),
        "gone-lost" | "gone-destroyed" => {
            if let (true, Some(person)) = (answered(app, c, Step::What), super::current(c)) {
                take_ask(c);
                let how = if verb == "gone-lost" {
                    GoneHow::Lost
                } else {
                    GoneHow::Destroyed
                };
                do_move(app, c, &Move::Gone { person, how }, Done::Nothing);
                look(app, c);
            }
        }
        // "It is open or gone" (spec 9.3): 10.2.
        "look-gone" => {
            if let Some(i) = index {
                open_or_gone(app, c, i);
            }
        }
        "opened-yes" | "opened-no" => {
            if let (true, Some(person)) = (answered(app, c, Step::Opened), super::current(c)) {
                take_ask(c);
                if verb == "opened-yes" {
                    let name = name_of(c, person);
                    let said = care::KP_76B.replace("<name>", &name);
                    do_move(
                        app,
                        c,
                        &Move::HandedBack { person },
                        Done::Lines(vec![said]),
                    );
                } else {
                    do_move(app, c, &Move::SealOpen { person }, Done::Nothing);
                    look(app, c);
                }
            }
        }
        "who" => {
            if let (true, Some(person), Some(other)) =
                (answered(app, c, Step::Who), super::current(c), index)
            {
                take_ask(c);
                let said = somebody(c, person, other);
                do_move(app, c, &Move::SomebodyElse { person }, Done::Lines(said));
                look(app, c);
            }
        }
        "empty-yes" => {
            // A pending balance read owns its token until completion. Keep the
            // question open and require a fresh Yes once the read has ended.
            if c.borrow()
                .save
                .kits
                .page
                .as_ref()
                .is_some_and(|p| p.reading.is_some())
            {
                return true;
            }
            if answered(app, c, Step::Empty) {
                take_ask(c);
                empty(app, c);
            }
        }
        "empty-no" => {
            if answered(app, c, Step::Empty) {
                take_ask(c);
            }
        }
        "newwallets" => app.global::<SaveLoadBridge>().invoke_start_create(),
        "newkit" => {
            if let Some(person) = super::current(c) {
                do_move(app, c, &Move::NewKit { person }, Done::Nothing);
            }
        }
        _ => return false,
    }
    true
}

fn name_of(c: &Shared, i: usize) -> String {
    let ctl = c.borrow();
    let page = ctl.save.kits.page.as_ref();
    page.and_then(|p| p.model.as_ref().ok())
        .and_then(|m| m.people().get(i))
        .map(|p| p.name.clone())
        .unwrap_or_default()
}

/// KP-69's second button: the person's page, with KP-76a unless the seed is already counted as
/// one that may be copied.
fn open_or_gone(app: &AppWindow, c: &Shared, i: usize) {
    let name = name_of(c, i);
    with_page(c, |p| {
        p.show(Some(name));
        let copied = p.model.as_ref().ok().is_some_and(|m| gone::copied(m, i));
        if !copied {
            ask(p, Step::Opened);
        }
    });
    look(app, c);
}

/// KP-77 for the top of the page; KP-75 stands under the person's lines.
fn somebody(c: &Shared, i: usize, other: usize) -> Vec<String> {
    let mut ctl = c.borrow_mut();
    let node = node_view(&ctl);
    let Some(page) = ctl.save.kits.page.as_mut() else {
        return Vec::new();
    };
    let Ok(model) = page.model.as_ref() else {
        return Vec::new();
    };
    gone::somebody_else_at(
        &page.records,
        model,
        i,
        other,
        &node,
        held_at(page.coins.as_ref(), node.tip),
    )
    .map(|lines| lines.into_iter().take(1).collect())
    .unwrap_or_default()
}

/// The node as the lines take it: a tip only when synced.
pub(super) fn node_view(ctl: &crate::create_round::Ctl) -> NodeView {
    ctl.node.with_ref(|n| {
        let state = n.state().name().to_owned();
        NodeView {
            tip: n.session_tip().filter(|_| state == "Synced"),
            state,
            coins: None,
        }
    })
}

/// Read and keep what the person's page says of a gone kit or a copied seed.
pub(super) fn fill(page: &mut Page, node: &NodeView, i: usize, name: &str) {
    let Ok(model) = page.model.as_ref() else {
        return;
    };
    let coins = held_at(page.coins.as_ref(), node.tip);
    let said = gone::page_lines(&page.records, model, i, node, coins);
    page.gone_lines = Some((name.to_owned(), said));
}

/// The kept coins, while the node's tip is the one they were read at.
pub(super) fn held_at(kept: Option<&(Tip, Held)>, tip: Option<Tip>) -> Option<&Held> {
    kept.filter(|(at, _)| Some(*at) == tip).map(|(_, h)| h)
}

/// Read the coins for the danger lines' amounts, when the setup is watched on this node.
pub(super) fn look(app: &AppWindow, c: &Shared) {
    let wanted = {
        let ctl = c.borrow();
        ctl.save.kits.page.as_ref().is_some_and(|p| {
            p.reading.is_none()
                && p.model.as_ref().ok().is_some_and(|m| {
                    p.person_at().is_some_and(|i| {
                        m.person_state(i)
                            .is_some_and(|s| s.gone.is_some() || s.seals.iter().any(|s| !s.ok))
                    })
                })
        })
    };
    if wanted {
        start(app, c, false);
    }
}

/// Ask for one read; `false` when none started.
fn start(app: &AppWindow, c: &Shared, moved: bool) -> bool {
    let look = {
        let mut ctl = c.borrow_mut();
        ctl.save.kits.jobs += 1;
        let token = ctl.save.kits.jobs;
        let Some(page) = ctl.save.kits.page.as_mut() else {
            return false;
        };
        page.reading = Some(token);
        Look { token, moved }
    };
    let started = make::coins_read(c, look);
    if !started {
        with_page(c, |p| p.reading = None);
    }
    super::draw(app, c);
    started
}

/// [Yes] at KP-85: with no node set up the Yes alone is stored; with one, only after a read of
/// every wallet shows them empty.
fn empty(app: &AppWindow, c: &Shared) {
    let node = node_view(&c.borrow());
    let outcome = if matches!(node.state.as_str(), "Not connected" | "Node not reachable") {
        // A node is set up while the program remembers a cookie file that worked: it is waited
        // for, until the Node screen forgets it.
        if c.borrow().node.with_ref(|n| !n.remembered().is_empty()) {
            with_page(c, |p| p.message = vec![care::KP_85_NO_ANSWER.to_owned()]);
            return;
        }
        Some(Looked::NoNode)
    } else if node.tip.is_none() {
        Some(Looked::Waits(&node.state))
    } else {
        None
    };
    match outcome {
        // No read was made: there is no list of payments to ask.
        Some(looked) => settle(app, c, &node, looked, Some(false)),
        // No read starts while this node does not show the coins: nothing is stored.
        None => {
            if !start(app, c, true) {
                with_page(c, |p| p.message = vec![care::KP_85_NOT_SEEN.to_owned()]);
            }
        }
    }
}

fn settle(
    app: &AppWindow,
    c: &Shared,
    node: &NodeView,
    looked: Looked<'_>,
    unconfirmed_out: Option<bool>,
) {
    let verdict = {
        let ctl = c.borrow();
        let Some(page) = ctl.save.kits.page.as_ref() else {
            return;
        };
        let Ok(model) = page.model.as_ref() else {
            return;
        };
        gone::settled(
            gone::still_held(&page.records, model, node, looked),
            unconfirmed_out,
        )
    };
    match verdict {
        Moved::Store => do_move(app, c, &Move::Moved, Done::Nothing),
        Moved::Holds(lines) => with_page(c, |p| p.message = lines),
        Moved::Unknown(why) => with_page(c, |p| p.message = why),
    }
}

/// The read of `look` ended; `None`: it failed.
pub(super) fn looked(app: &AppWindow, c: &Shared, look: Look, seen: make::Seen) {
    let make::Seen {
        grid: read,
        rest,
        unconfirmed_out,
    } = seen;
    let node = node_view(&c.borrow());
    let held = {
        let mut ctl = c.borrow_mut();
        let Some(page) = ctl.save.kits.page.as_mut() else {
            return;
        };
        // Another page, person or item since the press: the answer is not theirs.
        if page.reading != Some(look.token) {
            return;
        }
        page.reading = None;
        let held = page
            .model
            .as_ref()
            .ok()
            .zip(read.as_ref())
            .and_then(|(m, g)| gone::held_of(m, g));
        // Spec 10.3: the amounts are at the node's tip, and only of a complete read; an older
        // read's amounts do not outlast a read that shows something else.
        let amounts = page
            .model
            .as_ref()
            .ok()
            .zip(read.as_ref())
            .and_then(|(m, g)| gone::amounts_of(m, g));
        page.coins = node.tip.zip(amounts);
        page.gone_lines = None;
        held
    };
    if look.moved {
        let looked = match &held {
            Some(held) if read.as_ref().is_some_and(|g| g.complete) => Looked::Coins(held),
            Some(held) => Looked::Incomplete(held, &rest),
            None if matches!(node.state.as_str(), "Not connected" | "Node not reachable") => {
                with_page(c, |p| p.message = vec![care::KP_85_NO_ANSWER.to_owned()]);
                super::draw(app, c);
                return;
            }
            None => Looked::Waits(&node.state),
        };
        settle(app, c, &node, looked, unconfirmed_out);
    }
    super::draw(app, c);
}
