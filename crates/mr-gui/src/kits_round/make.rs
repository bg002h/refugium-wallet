//! Make the page (spec 8.1, 8.6): one read of the node at the press, the page built on a worker
//! thread, and the dialog that saves it. An answer for a page that was left is dropped.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, Mutex};

use refugium_node::core::Method;
use refugium_node::job::{JobKind, JobRun};
use refugium_node::node::{SystemClock, Tip};
use refugium_view::balance::{self, BalanceModel, ClockTime, FirstEpoch};
use refugium_view::dashboard::grid::GridRead;
use refugium_view::kits::cover::InBox;
use refugium_view::kits::page::{self, NoPage, Page as KitPage, Press};
use refugium_view::kits::people::Seed;
use refugium_view::kits::{KitsModel, NodeView, seed_label};
use refugium_view::restore::Amounts;
use refugium_view::saveload::file::{self, StdOps};
use slint::ComponentHandle;

use super::{CURRENT, Done, Move, Rows, care, cut, do_move, draw, words, writable};
use crate::create_round::Shared;
use crate::ui::{AppWindow, KitsBridge};
use crate::worker;

/// The questions of the box's page (KP-90, KP-90a), answered so far by each seed's first seat.
#[derive(Default)]
pub(super) struct BoxAsk {
    answers: BTreeMap<u8, InBox>,
    /// The seed whose KP-90a is asked.
    card_of: Option<u8>,
}

/// A page made and not yet saved: the save dialog's state.
pub(super) struct Made {
    page: KitPage,
    /// The person, or `None` for the box's page.
    person: Option<String>,
    /// The path that KP-like replace question was asked about.
    asked: Option<String>,
    message: String,
}

/// What a press asked for.
struct Job {
    token: u64,
    person: Option<String>,
    answers: BTreeMap<u8, InBox>,
}

/// Whether the node is synced and no job runs: a page can be made.
pub(super) fn node_ready(c: &Shared) -> (bool, bool, &'static str) {
    let ctl = c.borrow();
    ctl.node.with_ref(|n| {
        (
            n.state().name() == "Synced",
            n.job_line().is_none(),
            n.state().name(),
        )
    })
}

/// [Make <name>'s page] (`answers` is empty) or the box's page.
pub(super) fn start(
    app: &AppWindow,
    c: &Shared,
    person: Option<String>,
    answers: BTreeMap<u8, InBox>,
) {
    let (synced, idle, _) = node_ready(c);
    if !writable(c) || !synced || !idle {
        return;
    }
    let token = {
        let mut ctl = c.borrow_mut();
        ctl.save.kits.jobs = ctl.save.kits.jobs.wrapping_add(1);
        let token = ctl.save.kits.jobs;
        let Some(page) = ctl.save.kits.page.as_mut() else {
            return;
        };
        if page.making.is_some() {
            return;
        }
        page.making = Some(token);
        page.message.clear();
        page.paged.clear();
        // The next lines bring the view to them again.
        page.focus = None;
        token
    };
    read(
        app,
        c,
        Job {
            token,
            person,
            answers,
        },
    );
}

/// Run `f` on the window installed on this thread.
fn on_window(f: impl FnOnce(&AppWindow, &Shared)) {
    let found = CURRENT.with(|c| {
        c.borrow()
            .as_ref()
            .map(|(weak, ctl)| (weak.clone(), ctl.clone()))
    });
    if let Some((weak, ctl)) = found
        && let Some(app) = weak.upgrade()
    {
        f(&app, &ctl);
    }
}

/// What one Balance read gives the page.
#[derive(Default)]
pub(super) struct Seen {
    /// The read; `None` when it failed.
    pub(super) grid: Option<GridRead>,
    /// What the read could not place, as lines.
    pub(super) rest: Vec<String>,
    /// Whether a payment out has 0 confirmations, when the read asked; `None`: not known.
    pub(super) unconfirmed_out: Option<bool>,
}

/// What follows a Balance read, on the window's thread.
type After<T> = fn(&AppWindow, &Shared, T, Seen);

/// Start a Balance read of the setup watched on this node, then `then` with `keep`. `Err`: none
/// started, and `keep` comes back. `payments_out`: ask for the payments out too.
fn balance_read<T: Send + 'static>(
    c: &Shared,
    keep: T,
    payments_out: bool,
    then: After<T>,
) -> Result<(), T> {
    let (handle, node) = {
        let ctl = c.borrow();
        (ctl.save.restore_handle(), ctl.node.clone())
    };
    let Some(h) =
        handle.filter(|h| h.with_model(|r| node.with_ref(|n| r.amounts(n) == Amounts::Watching)))
    else {
        return Err(keep);
    };
    let mut model = BalanceModel::new();
    let Ok(mut call) = h.with_model(|r| node.with(|n, _| model.begin_read(r, n))) else {
        return Err(keep);
    };
    if payments_out {
        call.ask_payments_out();
    }
    let mut core = node.with(|_, make| make(call.values()));
    let api = crate::balance_round::api_in_use();
    let slot = Arc::new(Mutex::new(Some(call)));
    let theirs = slot.clone();
    let kept = Arc::new(Mutex::new(Some((keep, model))));
    let back = kept.clone();
    let spawned = worker::spawn_blocking(
        move || {
            let call = theirs.lock().ok()?.take()?;
            Some(balance::run_read(
                call,
                core.as_mut(),
                &SystemClock,
                api.as_ref(),
            ))
        },
        move |done| {
            let Some((keep, mut model)) = back.lock().ok().and_then(|mut j| j.take()) else {
                return;
            };
            on_window(|app, c| {
                let (handle, node) = {
                    let ctl = c.borrow();
                    (ctl.save.restore_handle(), ctl.node.clone())
                };
                if let Some(done) = done {
                    let now = local_time();
                    node.with(|n, _| model.finish_read(n, done, now));
                }
                let grid = handle
                    .as_ref()
                    .and_then(|h| h.with_model(|r| node.with_ref(|n| model.grid_read(r, n))));
                let rest = handle
                    .as_ref()
                    .map(|h| h.with_model(|r| node.with_ref(|n| model.not_placed(r, n))))
                    .unwrap_or_default();
                let unconfirmed_out = handle
                    .and_then(|h| h.with_model(|r| node.with_ref(|n| model.unconfirmed_out(r, n))));
                node.changed();
                let seen = Seen {
                    grid,
                    rest,
                    unconfirmed_out,
                };
                then(app, c, keep, seen);
            });
        },
    );
    if spawned.is_err() {
        if let Some(call) = slot.lock().ok().and_then(|mut s| s.take()) {
            node.with(|n, _| call.abandon(n));
        }
        if let Some((keep, _)) = kept.lock().ok().and_then(|mut k| k.take()) {
            return Err(keep);
        }
    }
    Ok(())
}

/// The coins of one read for spec 10; `false` when no read started.
pub(super) fn coins_read(c: &Shared, look: super::gone::Look) -> bool {
    let moved = look.moved();
    let started = balance_read(c, look, moved, super::gone::looked).is_ok();
    // `changed` draws the window: no borrow of `c` may be held over it.
    let node = c.borrow().node.clone();
    node.changed();
    started
}

/// The one read of the press: a Balance read when the setup is watched on this node, else one
/// `getblockchaininfo`.
fn read(app: &AppWindow, c: &Shared, job: Job) {
    let (handle, node) = {
        let ctl = c.borrow();
        (ctl.save.restore_handle(), ctl.node.clone())
    };
    let watched = handle
        .is_some_and(|h| h.with_model(|r| node.with_ref(|n| r.amounts(n) == Amounts::Watching)));
    let started = if watched {
        balance_read(c, job, false, |app, c, job, seen| {
            // Spec 8.1: the tip of this read, not of the Connect.
            let grid = seen.grid;
            let tip = grid.as_ref().map(|g| Tip {
                blocks: g.epochs.blocks,
                mediantime: g.epochs.mediantime,
            });
            build(app, c, job, tip, grid.map(coins_of));
        })
    } else {
        match node.with(|n, _| n.begin_job(JobKind::BalanceRead)) {
            Err(_) => Err(job),
            Ok(ticket) => {
                let core = node.with(|_, make| make(ticket.values()));
                // Held so that a thread that does not start gives the ticket and the job back.
                let held = Arc::new(Mutex::new(Some((ticket, core))));
                let kept = Arc::new(Mutex::new(Some(job)));
                let (taken, back) = (held.clone(), kept.clone());
                let spawned = worker::spawn_blocking(
                    move || {
                        let (ticket, mut core) = taken.lock().ok()?.take()?;
                        let end = {
                            let mut run = JobRun::new(&ticket, core.as_mut(), &SystemClock);
                            let _ = run.call(None, Method::GetBlockchainInfo, Vec::new());
                            run.end()
                        };
                        Some((ticket, end))
                    },
                    move |done| {
                        let job = back.lock().ok().and_then(|mut k| k.take());
                        let Some(((ticket, end), job)) = done.zip(job) else {
                            return;
                        };
                        on_window(|app, c| {
                            let node = c.borrow().node.clone();
                            let tip = end.tip;
                            node.with(|n, _| n.finish_job(ticket, end));
                            node.changed();
                            build(app, c, job, tip, None);
                        });
                    },
                );
                if spawned.is_ok() {
                    Ok(())
                } else {
                    if let Some((ticket, _)) = held.lock().ok().and_then(|mut h| h.take()) {
                        node.with(|n, _| n.abandon(ticket));
                    }
                    kept.lock()
                        .ok()
                        .and_then(|mut k| k.take())
                        .map_or(Ok(()), Err)
                }
            }
        }
    };
    node.changed();
    if let Err(job) = started {
        build(app, c, job, None, None);
    }
}

fn local_time() -> ClockTime {
    use chrono::Timelike;
    let now = chrono::Local::now();
    ClockTime {
        hour: u8::try_from(now.hour()).unwrap_or(0),
        minute: u8::try_from(now.minute()).unwrap_or(0),
    }
}

/// The set's coins of a watched read, by wallet and epoch.
type Coins = (String, Vec<(usize, u64)>);

/// The epochs that count of a watched read (spec 10.4): those with a coin; of an incomplete read
/// every epoch up to the one in use too, and with none in use every epoch `mr` hands out, since a
/// coin it did not see can be in any of them.
fn coins_of(g: GridRead) -> Coins {
    let mut held: BTreeSet<(usize, u64)> = g
        .wallets
        .iter()
        .filter(|w| !w.coins.is_empty())
        .map(|w| (w.k, w.e))
        .collect();
    if !g.complete {
        for (k, d) in g.epochs.d.iter().enumerate() {
            let last = match d {
                FirstEpoch::Epoch(e) => *e,
                FirstEpoch::None => g.epochs.limit.get(k).copied().flatten().unwrap_or(0),
                // The page is refused with this line (KP-50a).
                FirstEpoch::Refused(_) => 0,
            };
            held.extend((0..=last).map(|e| (k, e)));
        }
    }
    (g.set_id, held.into_iter().collect())
}

/// Build the page on a thread with `mr`'s stack, then show the dialog.
fn build(app: &AppWindow, c: &Shared, job: Job, tip: Option<Tip>, coins: Option<Coins>) {
    let (records, seams, several, state) = {
        let ctl = c.borrow();
        let Some(page) = ctl.save.kits.page.as_ref() else {
            return;
        };
        // Another item, person or page: the answer is not this one's.
        if page.making != Some(job.token) {
            return;
        }
        (
            page.records.clone(),
            super::seams(&ctl),
            page.several,
            ctl.node.with_ref(|n| n.state().name().to_owned()),
        )
    };
    let Some(tip) = tip else {
        let refusal = if state == "Synced" {
            page::failed()
        } else {
            NoPage::Waits(words::KP_55.replace("<state>", &state))
        };
        built(app, c, job.token, job.person, records, Err(refusal));
        return;
    };
    let token = job.token;
    let spawned = std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            let view = NodeView {
                state,
                tip: Some(tip),
                coins: None,
            };
            let mut seams = seams;
            seams.node = view.clone();
            let person = job.person.clone();
            let result = match KitsModel::open(&records, seams.clone(), None, several) {
                Err(_) => Err(page::failed()),
                Ok(model) => {
                    let view = with_coins(view, &model.record().set, coins);
                    let press = Press {
                        node: &view,
                        address: seams.address,
                        release: seams.release,
                    };
                    match &person {
                        Some(name) => match model.person(name) {
                            Some(i) => page::make_page(
                                &records,
                                &model,
                                i,
                                &press,
                                &crate::create_round::qr_svg,
                            ),
                            None => Err(page::failed()),
                        },
                        None => page::box_page(&records, &model, &job.answers, &view),
                    }
                }
            };
            let _ = slint::invoke_from_event_loop(move || {
                on_window(|app, c| built(app, c, token, person, records, result));
            });
        });
    if spawned.is_err() {
        built(app, c, token, None, Vec::new(), Err(page::failed()));
    }
}

/// The view with the epochs that hold coins, when the watched read was of this set.
fn with_coins(mut view: NodeView, this_set: &str, coins: Option<Coins>) -> NodeView {
    if let Some((set, held)) = coins
        && set == this_set
    {
        let wallets = held.iter().map(|(k, _)| k + 1).max().unwrap_or(0);
        let mut out = vec![BTreeSet::new(); wallets];
        for (k, e) in held {
            out[k].insert(e);
        }
        view.coins = Some(out);
    }
    view
}

/// The page, or why none was made. Only for the page still waiting for it.
fn built(
    app: &AppWindow,
    c: &Shared,
    token: u64,
    person: Option<String>,
    records: Vec<refugium_view::saveload::format::Record>,
    result: Result<KitPage, NoPage>,
) {
    let path = {
        let mut ctl = c.borrow_mut();
        let home = ctl.home.clone();
        let Some(page) = ctl.save.kits.page.as_mut() else {
            return;
        };
        if page.making != Some(token) {
            return;
        }
        page.making = None;
        if !records.is_empty() && page.records != records {
            None
        } else {
            match result {
                Ok(made) => {
                    let path = home.join(&made.file).display().to_string();
                    page.made = Some(Made {
                        page: made,
                        person,
                        asked: None,
                        message: String::new(),
                    });
                    Some(path)
                }
                Err(refusal) => {
                    // A person's page says so under its button (spec 6).
                    if person.is_some() {
                        page.say_paged(texts(refusal));
                    } else {
                        page.message = texts(refusal);
                    }
                    None
                }
            }
        }
    };
    if let Some(path) = path {
        app.global::<KitsBridge>().set_save_path(path.into());
    }
    draw(app, c);
}

/// The text of each refusal.
fn texts(refusal: NoPage) -> Vec<String> {
    match refusal {
        NoPage::Unwritten(lines) => lines,
        NoPage::Waits(t)
        | NoPage::DoesNotOpen(t)
        | NoPage::NoAddress(t)
        | NoPage::NoSquare(t)
        | NoPage::Failed(t) => vec![t],
    }
}

/// The dialog's state on the window.
pub(super) fn show_dialog(app: &AppWindow, made: Option<&Made>) {
    let b = app.global::<KitsBridge>();
    b.set_save_open(made.is_some());
    let Some(made) = made else {
        return;
    };
    b.set_save_field_label(refugium_view::create::SAVE_FIELD_LABEL.into());
    b.set_save_message(made.message.as_str().into());
    b.set_save_ask_replace(made.asked.is_some());
    b.set_save_question(
        made.asked
            .as_deref()
            .map(refugium_view::create::replace_question)
            .unwrap_or_default()
            .into(),
    );
}

/// [Save] (`replace` false) or [Replace] of the dialog.
pub(super) fn save(app: &AppWindow, c: &Shared, replace: bool) {
    let path = app.global::<KitsBridge>().get_save_path().trim().to_owned();
    // A page is written only when the move that follows can be saved (spec 5.4).
    if !writable(c) {
        if super::saving(c) {
            super::with_page(c, |p| p.busy = true);
        }
        draw(app, c);
        return;
    }
    let followed = {
        let mut ctl = c.borrow_mut();
        let Some(page) = ctl.save.kits.page.as_mut() else {
            return;
        };
        let Some(made) = page.made.as_mut() else {
            return;
        };
        let file_path = Path::new(&path);
        if path.is_empty() {
            return;
        }
        let followed = if let Some(refusal) = file::export_refusal(&StdOps, file_path) {
            made.message = refusal;
            made.asked = None;
            None
        } else if std::fs::symlink_metadata(file_path).is_ok()
            && !(replace && made.asked.as_deref() == Some(path.as_str()))
        {
            made.message.clear();
            made.asked = Some(path.clone());
            None
        } else if let Err(e) = made.page.save_to(file_path) {
            made.message = super::write_refusal(&e);
            made.asked = None;
            None
        } else {
            let mut lines = made.page.said.clone();
            lines.extend(made.page.make_again());
            let person = made.person.clone();
            let good = made.page.said.clone();
            page.made = None;
            Some((person, lines, good))
        };
        // A person's page that was not written: said under its button too, behind the dialog.
        if followed.is_none()
            && let Some(made) = page.made.as_ref()
            && made.person.is_some()
        {
            page.paged = Some(made.message.clone())
                .filter(|m| !m.is_empty())
                .into_iter()
                .collect();
        }
        followed
    };
    if let Some((person, lines, good)) = followed {
        match person {
            Some(name) => {
                let i = {
                    let ctl = c.borrow();
                    let page = ctl.save.kits.page.as_ref();
                    page.and_then(|p| p.model.as_ref().ok())
                        .and_then(|m| m.person(&name))
                };
                if let Some(person) = i {
                    let done = Done::PageMade {
                        lines,
                        good,
                        person: name,
                    };
                    do_move(app, c, &Move::PageMade { person }, done);
                }
            }
            // The box's page: nothing is marked; KP-13 stands for each card not there.
            None => super::with_page(c, |p| p.box_said = lines),
        }
    }
    draw(app, c);
}

/// [Go back].
pub(super) fn cancel(app: &AppWindow, c: &Shared) {
    super::with_page(c, |p| {
        p.made = None;
        // Why it was not written stands at the button: the view goes there.
        if !p.paged.is_empty() {
            p.focus = Some(super::PAGED.to_owned());
        }
    });
    draw(app, c);
}

/// Each seed of the card once, seats rising, with its holder.
fn seeds_of(model: &KitsModel) -> Vec<(Seed, String)> {
    let mut all: Vec<(Seed, String)> = model
        .people()
        .iter()
        .flat_map(|p| p.seeds.iter().map(move |s| (s.clone(), p.name.clone())))
        .collect();
    all.sort_by_key(|(s, _)| s.seat());
    all
}

/// The one question of the box's page that shows, or `false` when every seed is answered.
pub(super) fn box_question(r: &mut Rows, ask: &BoxAsk, model: &KitsModel) -> bool {
    let all = seeds_of(model);
    let label = |s: &Seed| {
        let same = all.iter().filter(|(x, _)| x.letter == s.letter).count();
        seed_label(s.letter, s.seat(), same)
    };
    let found = match ask.card_of {
        Some(seat) => all.iter().find(|(s, _)| s.seat() == seat),
        None => all
            .iter()
            .find(|(s, _)| !ask.answers.contains_key(&s.seat())),
    };
    let Some((seed, name)) = found else {
        return false;
    };
    let seat = seed.seat();
    if ask.card_of.is_some() {
        let (body, labels) = cut(&care::KP_90A.replace("<name>", name));
        r.text(body);
        for (text, id) in labels.iter().zip(["box-card-yes", "box-card-no"]) {
            r.button(text, id, true);
        }
    } else {
        let text = care::KP_90
            .replace("SEED <L>", &label(seed))
            .replace("<name>", name);
        let (body, labels) = cut(&text);
        r.text(body);
        for (text, id) in labels.iter().zip(["box-own", "box-root", "box-no"]) {
            r.button(text, format!("{id}:{seat}"), true);
            r.of_seed(&label(seed));
        }
    }
    true
}

/// An answer of KP-90 or KP-90a; after the last one the page is made.
pub(super) fn box_answer(app: &AppWindow, c: &Shared, verb: &str, seat: Option<u8>) {
    let done = {
        let mut ctl = c.borrow_mut();
        let Some(page) = ctl.save.kits.page.as_mut() else {
            return;
        };
        let (Some(ask), Ok(model)) = (page.boxq.as_mut(), page.model.as_ref()) else {
            return;
        };
        match (verb, seat, ask.card_of) {
            ("box-own", Some(s), None) => {
                ask.answers.insert(s, InBox::Own);
            }
            ("box-root", Some(s), None) => {
                ask.answers.insert(s, InBox::Root);
            }
            ("box-no", Some(s), None) => ask.card_of = Some(s),
            ("box-card-yes" | "box-card-no", _, Some(s)) => {
                let card = verb == "box-card-yes";
                ask.answers.insert(s, InBox::No { card });
                ask.card_of = None;
            }
            _ => return,
        }
        let asked = seeds_of(model).len();
        (ask.answers.len() == asked && ask.card_of.is_none()).then(|| ask.answers.clone())
    };
    if let Some(answers) = done {
        super::with_page(c, |p| p.boxq = None);
        start(app, c, None, answers);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kits_page_coins_of_the_watched_read_reach_the_view() {
        let read = |set: &str| Some((set.to_owned(), vec![(1, 3), (1, 4), (0, 0)]));
        let view = with_coins(NodeView::default(), "a", read("a"));
        let held = vec![BTreeSet::from([0]), BTreeSet::from([3, 4])];
        assert_eq!(view.coins, Some(held));
        // Another set's read says nothing of this one's coins.
        assert_eq!(with_coins(NodeView::default(), "a", read("b")).coins, None);
    }

    /// An incomplete read: every epoch up to the one in use and each epoch a coin was seen in.
    /// With no epoch that takes deposits any more, every epoch of the card.
    #[test]
    fn kits_page_epochs_of_an_incomplete_read() {
        use refugium_view::dashboard::grid::{GridCoin, GridWallet};
        let coin = GridCoin {
            before: None,
            sats: 1,
            confirmations: 3,
            txid: String::new(),
            vout: 0,
            time: None,
        };
        let wallet = |k, e, coins| GridWallet {
            descriptor: String::new(),
            k,
            e,
            s: 0,
            label: String::new(),
            coins,
        };
        let read = |d: FirstEpoch, complete| GridRead {
            wallets: vec![wallet(0, 4, vec![coin.clone()]), wallet(1, 0, vec![])],
            epochs: refugium_view::epoch::EpochValues {
                d: vec![d.clone(), d],
                limit: vec![Some(6), None],
                ..Default::default()
            },
            set_id: "a".into(),
            complete,
            ..Default::default()
        };
        let of = |d, complete| coins_of(read(d, complete)).1;
        let one = FirstEpoch::Epoch(1);
        assert_eq!(of(one.clone(), true), [(0, 4)]);
        assert_eq!(of(one, false), [(0, 0), (0, 1), (0, 4), (1, 0), (1, 1)]);
        assert_eq!(of(FirstEpoch::None, true), [(0, 4)]);
        let all: Vec<_> = (0..=6).map(|e| (0, e)).chain([(1, 0)]).collect();
        assert_eq!(of(FirstEpoch::None, false), all);
    }

    #[test]
    fn kits_page_every_refusal_has_its_text() {
        let t = |s: &str| s.to_owned();
        for refusal in [
            NoPage::Waits(t("waits")),
            NoPage::DoesNotOpen(t("does not open")),
            NoPage::NoAddress(t("no address")),
            NoPage::NoSquare(t("no square")),
            NoPage::Failed(t("failed")),
        ] {
            let shown = format!("{refusal:?}");
            let said = texts(refusal);
            assert_eq!(said.len(), 1, "{shown}");
            assert!(shown.contains(&said[0]), "{shown}");
        }
        let two = vec![t("first path"), t("second path")];
        assert_eq!(texts(NoPage::Unwritten(two.clone())), two);
    }
}
