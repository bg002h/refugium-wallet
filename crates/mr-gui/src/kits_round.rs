//! The Kits page's glue (`design/SPEC_kits_slice1_v0_1.md` 5 and 6): the page's rows, the
//! presses, the files and the saves. Every rule is refugium-view's `kits`; a change counts only
//! when its save answers Ok (spec 5.4).
#![deny(clippy::unwrap_used, clippy::expect_used)]

mod gone;
mod make;
mod pack;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::rc::Rc;

use refugium_view::app::kits_care_words as care;
use refugium_view::app::kits_words as words;
use refugium_view::create::sitting::read_regular_bounded;
use refugium_view::kits::endings::Ending;
use refugium_view::kits::files::{self, PlanFile};
use refugium_view::kits::moves::{Move, Refusal};
use refugium_view::kits::people::{Names, NamesNeed, Seed, name_refusal};
use refugium_view::kits::record::{Form, Keep};
use refugium_view::kits::states::State;
use refugium_view::kits::{
    DOWNLOAD_ADDRESS, HasIt, KIT_SEED_COMMAND, KIT_WRITE_COMMAND, KITS_PAGE, KitsModel, NodeView,
    OpenKits, Pending, Seams, missing_text,
};
use refugium_view::saveload::format::{
    KIND_BACKUP_STATUS, KIND_CARD_TEXT, KIND_CHAIN_READ, KIND_GRID_SETTINGS, Record,
};
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use zeroize::Zeroize;

use crate::create_round::Shared;
use crate::picker::{Picker, SystemPicker};
use crate::ui::{AppWindow, KitsBridge, KitsRow, Route, ShellBridge};

/// The window titles of the page's choosers (spec 5.1).
const TITLE_REQUEST: &str = words::TITLE_REQUEST;
const TITLE_PLANS: &str = words::TITLE_PLANS;
const TITLE_PRINT: &str = words::TITLE_PRINT;
const TITLE_CHECK: &str = words::TITLE_CHECK;

/// What the file chooser was opened for.
#[derive(Clone, Debug)]
enum For {
    /// The request; the lines shown once it is saved (KP-18b).
    Request(Vec<String>),
    Plans,
    Print(String),
    Check,
}

/// A question shown above the page until it is answered.
#[derive(Clone, Debug)]
enum Ask {
    /// KP-18, before the request is saved.
    Request,
    /// KP-95 or KP-12 for one seed.
    Has { seat: u8, text: String },
    /// KP-66, before a bag is unpacked.
    Unpack(&'static str),
    /// Spec 10: a kit gone, a seal broken, a kit in the wrong hands, new wallets.
    Gone(gone::Step),
}

/// What follows the save that runs.
enum After {
    /// A move of the model.
    Move(Box<Pending>, Done),
    /// The names (KP-04, KP-05).
    Names,
}

/// [`Page::focus`] after the page's button: the lines under it, and the next step.
const PAGED: &str = "paged";

/// What a saved move shows.
enum Done {
    Nothing,
    Lines(Vec<String>),
    /// The lines of `person`'s page written to its file: they stand under its button.
    PageMade {
        lines: Vec<String>,
        /// The lines that report success: those are not drawn as warnings.
        good: Vec<String>,
        person: String,
    },
    /// KP-32: the check file and its code are used up.
    Read(Vec<String>, String),
    /// KP-51 is answered.
    Arranged(Option<String>),
    /// The ending's line (KP-40) for `person`'s page, and `typed` leaves the field.
    Ticked {
        line: String,
        person: String,
        typed: String,
    },
}

/// The page over one item's records.
struct Page {
    records: Vec<Record>,
    model: Result<KitsModel, OpenKits>,
    /// The names typed at KP-04, by seat; the seat KP-05 names.
    typed: BTreeMap<u8, String>,
    owner: Option<u8>,
    one_person: BTreeSet<String>,
    /// KP-96 or KP-96a under a name field.
    refused: BTreeMap<u8, String>,
    /// The field that gets the cursor.
    focus: Option<String>,
    /// The person whose page shows, by name.
    person: Option<String>,
    ask: Option<Ask>,
    /// The last result or failure, at the top.
    message: Vec<String>,
    /// The check file read, and what is typed for its code.
    found: Option<refugium_view::kits::check::CheckFound>,
    code: String,
    /// What is typed in the ending's field, and the line under it.
    ending: String,
    said: String,
    /// Enter was pressed on the ending while a save ran: nothing was taken.
    held: bool,
    /// That save ended: the field's text is selected, so that typing replaces it.
    select: bool,
    /// What is typed for KP-51.
    arranged: String,
    /// Persons who chose [Check them] at KP-25.
    check_them: BTreeSet<String>,
    /// The Payload Digest and file name of each person's saved kit files.
    digests: BTreeMap<String, Vec<(String, String)>>,
    /// [Later] at KP-13, until the page is opened again.
    later: BTreeSet<u8>,
    /// KP-02 shows.
    ask_new_wallets: bool,
    /// A file window answered while a save ran, and nothing was written.
    busy: bool,
    /// The session holds no file: nothing is written.
    unsaved: bool,
    several: bool,
    /// The kit being packed or given.
    flow: Option<pack::Flow>,
    /// What is typed in the flow's field, and the line under it.
    entry: String,
    /// When the last [Yes] or [No] of the packing was pressed: the next question's buttons stand
    /// in the same place.
    answered: Option<std::time::Instant>,
    note: String,
    /// The press of [Make ... page] that is being worked on.
    making: Option<u64>,
    /// The page made and not yet saved.
    made: Option<make::Made>,
    /// The box's page's questions.
    boxq: Option<make::BoxAsk>,
    /// KP-13 and the make-again line after the box's page was saved.
    box_said: Vec<String>,
    /// Under the button that makes the person's page: it was written, or why it was not.
    paged: Vec<String>,
    /// The lines that report success: of `paged`, those not drawn as warnings.
    paged_good: Vec<String>,
    /// KP-54 of the person shown, by name.
    unwritten: Option<(String, Vec<String>)>,
    /// KP-69 by person, for the list.
    looks: BTreeMap<usize, Option<String>>,
    /// The lines of spec 10 of the person shown, by name.
    gone_lines: Option<(String, Vec<String>)>,
    /// The coins of the last watched read, and the tip they were read at.
    coins: Option<(refugium_node::node::Tip, refugium_view::kits::gone::Held)>,
    /// The read of the coins that is still awaited.
    reading: Option<u64>,
    /// The node the page was last drawn for.
    node_seen: Option<(&'static str, bool, Option<refugium_node::node::Tip>)>,
}

/// The page's state inside the window's save state.
pub(crate) struct Kits {
    picker: Rc<dyn Picker>,
    /// [`KITS_PAGE`], or what a test sets.
    switch: bool,
    /// The most codes and bytes of one kit file.
    limits: (usize, usize),
    page: Option<Page>,
    after: Option<After>,
    /// A save's failure that came after Close: said when Kits opens again, once.
    unsaid: Option<String>,
    /// Raised when the page or the item it was opened over is left: a chooser opened before
    /// answers nothing.
    generation: u64,
    chooser_open: bool,
    chooser_reminder: bool,
    rows: Rc<VecModel<KitsRow>>,
    /// What stood at the top at the last drawing: the person, a question, the lines.
    top: Option<(Option<String>, bool, Vec<String>)>,
    /// Counts the presses that make a page.
    jobs: u64,
}

impl Default for Kits {
    fn default() -> Self {
        Kits {
            picker: Rc::new(SystemPicker),
            switch: KITS_PAGE,
            limits: (files::MAX_CODES, files::MAX_BYTES),
            page: None,
            after: None,
            unsaid: None,
            generation: 0,
            chooser_open: false,
            chooser_reminder: false,
            rows: Rc::new(VecModel::default()),
            top: None,
            jobs: 0,
        }
    }
}

impl Kits {
    /// Open choosers' answers no longer apply: the page was closed or opened again, or the
    /// work was replaced, closed or locked.
    pub(crate) fn drop_chooser_answers(&mut self) {
        self.generation = self.generation.wrapping_add(1);
    }
}

thread_local! {
    /// The window of this thread: what a chooser's answer and a test reach the page through.
    static CURRENT: RefCell<Option<(slint::Weak<AppWindow>, Shared)>> = const { RefCell::new(None) };
}

/// The page's seams, for [`crate::shell::Installed`].
#[derive(Clone)]
pub struct KitsHandle {
    ctl: Shared,
}

/// The handle of the window installed last on this thread.
pub(crate) fn handle() -> Option<KitsHandle> {
    CURRENT.with(|c| {
        c.borrow()
            .as_ref()
            .map(|(_, ctl)| KitsHandle { ctl: ctl.clone() })
    })
}

impl KitsHandle {
    /// The choosers the page opens; the app keeps `SystemPicker`.
    pub fn set_picker(&self, picker: Rc<dyn Picker>) {
        self.ctl.borrow_mut().save.kits.picker = picker;
    }

    /// Whether the "Kits" buttons may show; the app keeps [`KITS_PAGE`].
    pub fn set_switch(&self, app: &AppWindow, on: bool) {
        self.ctl.borrow_mut().save.kits.switch = on;
        sync(app, &self.ctl);
    }

    /// The most codes and bytes of one kit file; the app keeps 255 and 32,734.
    pub fn set_limits(&self, codes: usize, bytes: usize) {
        self.ctl.borrow_mut().save.kits.limits = (codes, bytes);
    }

    /// Show the page over `records` with no save file behind it (spec 5.4's KP-08).
    pub fn show_unsaved(&self, app: &AppWindow, records: Vec<Record>) {
        {
            let mut ctl = self.ctl.borrow_mut();
            let seams = seams(&ctl);
            let page = Page::new(records, seams, false, true);
            ctl.save.kits.page = Some(page);
            ctl.save.kits.drop_chooser_answers();
        }
        app.global::<ShellBridge>().invoke_navigate(Route::RailKits);
        draw(app, &self.ctl);
    }
}

fn seams(ctl: &crate::create_round::Ctl) -> Seams {
    let (clock, random) = ctl.save.clock_and_random();
    Seams {
        clock,
        random,
        node: NodeView::default(),
        address: DOWNLOAD_ADDRESS,
        release: !cfg!(debug_assertions),
    }
}

impl Page {
    fn new(records: Vec<Record>, seams: Seams, several: bool, unsaved: bool) -> Page {
        let model = KitsModel::open(&records, seams, None, several);
        Page {
            records,
            model,
            typed: BTreeMap::new(),
            owner: None,
            one_person: BTreeSet::new(),
            refused: BTreeMap::new(),
            focus: None,
            person: None,
            ask: None,
            message: Vec::new(),
            found: None,
            code: String::new(),
            ending: String::new(),
            said: String::new(),
            arranged: String::new(),
            check_them: BTreeSet::new(),
            digests: BTreeMap::new(),
            later: BTreeSet::new(),
            ask_new_wallets: false,
            busy: false,
            held: false,
            select: false,
            unsaved,
            several,
            flow: None,
            entry: String::new(),
            answered: None,
            note: String::new(),
            making: None,
            made: None,
            boxq: None,
            box_said: Vec::new(),
            paged: Vec::new(),
            paged_good: Vec::new(),
            unwritten: None,
            looks: BTreeMap::new(),
            gone_lines: None,
            coins: None,
            reading: None,
            node_seen: None,
        }
    }

    /// The open questions and the page not yet saved are dropped, and what was typed wiped.
    fn drop_steps(&mut self) {
        self.flow = None;
        self.entry.zeroize();
        self.note.clear();
        self.answered = None;
        self.making = None;
        self.made = None;
        self.boxq = None;
    }

    fn names(&self, seeds: &[Seed]) -> Names {
        Names {
            by_seat: seeds
                .iter()
                .map(|s| {
                    let n = self.typed.get(&s.seat()).cloned().unwrap_or_default();
                    (s.seat(), n)
                })
                .collect(),
            owner: self.owner.unwrap_or_default(),
            one_person: self.one_person.clone(),
        }
    }

    fn seeds(&self) -> Vec<Seed> {
        match &self.model {
            Err(OpenKits::Names { seeds, .. }) => seeds.clone(),
            _ => Vec::new(),
        }
    }

    /// Show this person's page, or the list; nothing typed for another person stays.
    fn show(&mut self, name: Option<String>) {
        self.person = name;
        self.ask = None;
        self.focus = None;
        self.message.clear();
        self.found = None;
        self.said.clear();
        self.box_said.clear();
        self.paged.clear();
        self.unwritten = None;
        self.gone_lines = None;
        self.reading = None;
        self.drop_steps();
        self.wipe_fields();
    }

    /// `lines` stand under the button that makes the page, and the view goes there.
    fn say_paged(&mut self, lines: Vec<String>) {
        self.paged = lines;
        self.focus = Some(PAGED.to_owned());
    }

    /// Text typed on a person's page can be a passphrase: it is wiped, not only dropped.
    fn wipe_fields(&mut self) {
        self.code.zeroize();
        self.ending.zeroize();
        self.arranged.zeroize();
        self.entry.zeroize();
        self.held = false;
        self.select = false;
    }

    /// The rail leaves the page: nothing typed in any field, and no open question, stays.
    fn leave(&mut self) {
        self.drop_steps();
        self.wipe_fields();
        self.typed.values_mut().for_each(Zeroize::zeroize);
        self.refused.clear();
        self.ask = None;
        self.reading = None;
    }

    fn person_at(&self) -> Option<usize> {
        let m = self.model.as_ref().ok()?;
        m.person(self.person.as_deref()?)
    }
}

impl Drop for Page {
    /// Close, another item and a closed file end the page: what was typed goes with it.
    fn drop(&mut self) {
        self.wipe_fields();
        self.typed.values_mut().for_each(Zeroize::zeroize);
    }
}

/// Put `text` where `field` is, without leaving the old text behind.
fn set_typed(field: &mut String, text: &str) {
    field.zeroize();
    field.push_str(text);
}

/// Register the page's callbacks; called once, when Restore is attached.
pub(crate) fn wire(app: &AppWindow, c: &Shared) {
    CURRENT.with(|cur| *cur.borrow_mut() = Some((app.as_weak(), c.clone())));
    let b = app.global::<KitsBridge>();
    let rows = c.borrow().save.kits.rows.clone();
    b.set_rows(ModelRc::from(rows));
    let (weak, ctl) = (app.as_weak(), c.clone());
    b.on_open(move || {
        if let Some(app) = weak.upgrade() {
            open(&app, &ctl);
        }
    });
    let (weak, ctl) = (app.as_weak(), c.clone());
    b.on_close(move || {
        if let Some(app) = weak.upgrade() {
            close(&app, &ctl);
        }
    });
    let (weak, ctl) = (app.as_weak(), c.clone());
    b.on_press(move |id| {
        if let Some(app) = weak.upgrade() {
            press(&app, &ctl, &id);
            draw(&app, &ctl);
        }
    });
    let (weak, ctl) = (app.as_weak(), c.clone());
    b.on_edited(move |id, text| {
        if let Some(app) = weak.upgrade() {
            edited(&ctl, &id, &text);
            draw(&app, &ctl);
        }
    });
    let (weak, ctl) = (app.as_weak(), c.clone());
    b.on_accepted(move |id| {
        if let Some(app) = weak.upgrade() {
            left(&app, &ctl, &id, true);
            draw(&app, &ctl);
        }
    });
    let (weak, ctl) = (app.as_weak(), c.clone());
    b.on_left(move |id| {
        if let Some(app) = weak.upgrade() {
            left(&app, &ctl, &id, false);
            draw(&app, &ctl);
        }
    });
    let (weak, ctl) = (app.as_weak(), c.clone());
    b.on_save_page(move || {
        if let Some(app) = weak.upgrade() {
            make::save(&app, &ctl, false);
        }
    });
    let (weak, ctl) = (app.as_weak(), c.clone());
    b.on_replace_page(move || {
        if let Some(app) = weak.upgrade() {
            make::save(&app, &ctl, true);
        }
    });
    let (weak, ctl) = (app.as_weak(), c.clone());
    b.on_cancel_page(move || {
        if let Some(app) = weak.upgrade() {
            make::cancel(&app, &ctl);
        }
    });
    // The page is drawn again when the node's state changes (spec 8.1).
    let node = c.borrow().node.clone();
    node.on_change(Rc::new(|| {
        let _ = slint::invoke_from_event_loop(node_changed);
    }));
}

fn node_changed() {
    let found = CURRENT.with(|c| {
        c.borrow()
            .as_ref()
            .map(|(weak, ctl)| (weak.clone(), ctl.clone()))
    });
    let Some((app, c)) = found.and_then(|(w, c)| Some((w.upgrade()?, c))) else {
        return;
    };
    let changed = {
        let mut ctl = c.borrow_mut();
        let seen = ctl
            .node
            .with_ref(|n| (n.state().name(), n.job_line().is_none(), n.session_tip()));
        match ctl.save.kits.page.as_mut() {
            Some(p) if p.node_seen.as_ref() != Some(&seen) => {
                p.node_seen = Some(seen);
                p.unwritten = None;
                p.gone_lines = None;
                p.looks.clear();
                true
            }
            _ => false,
        }
    };
    if changed {
        draw(&app, &c);
    }
}

/// Another route shows: what was typed on this page goes (spec 5.4).
pub(crate) fn route_changed(app: &AppWindow, c: &Shared) {
    if app.global::<ShellBridge>().get_route() == Route::RailKits {
        return;
    }
    {
        let mut ctl = c.borrow_mut();
        let Some(page) = ctl.save.kits.page.as_mut() else {
            return;
        };
        page.leave();
        ctl.save.kits.drop_chooser_answers();
    }
    draw(app, c);
}

/// The "Kits" button: a new page over the open item.
fn open(app: &AppWindow, c: &Shared) {
    {
        let mut ctl = c.borrow_mut();
        let Some(records) = ctl.save.session.kits_records() else {
            return;
        };
        let several = ctl.save.session.is_read_only();
        let seams = seams(&ctl);
        let mut page = Page::new(records, seams, several, false);
        page.message.extend(ctl.save.kits.unsaid.take());
        ctl.save.kits.page = Some(page);
        ctl.save.kits.drop_chooser_answers();
    }
    app.global::<ShellBridge>().invoke_navigate(Route::RailKits);
    draw(app, c);
}

/// Another item opened, or the item ended: the page's work is over.
pub(crate) fn item_changed(app: &AppWindow, c: &Shared) {
    c.borrow_mut().save.kits.drop_chooser_answers();
    // Another item's page never says this one's failure.
    c.borrow_mut().save.kits.unsaid = None;
    let had = c.borrow_mut().save.kits.page.take().is_some();
    if had && app.global::<ShellBridge>().get_route() == Route::RailKits {
        app.global::<ShellBridge>().invoke_close_page();
    }
}

/// Whether two reads of the item hold the same records, but for those the app writes by itself:
/// they say nothing of the kits.
fn same_records(a: &[Record], b: &[Record]) -> bool {
    let own = |r: &&Record| r.kind != KIND_CHAIN_READ && r.kind != KIND_GRID_SETTINGS;
    a.iter().filter(own).eq(b.iter().filter(own))
}

/// Whether the "Kits" button shows, and the page as the item's records now are.
pub(crate) fn sync(app: &AppWindow, c: &Shared) {
    let show = {
        let ctl = c.borrow();
        let session = &ctl.save.session;
        match session.kits_records() {
            _ if !ctl.save.kits.switch || !session.item_open() => false,
            // A save holds the file: what showed stays.
            None => app.global::<KitsBridge>().get_show_button(),
            Some(records) => {
                records.iter().any(|r| r.kind == KIND_CARD_TEXT)
                    && !records.iter().any(|r| r.kind == KIND_BACKUP_STATUS)
                    && (!session.item_on_restore()
                        || session.item_is_setup_on_restore()
                        || check_passed(&ctl))
            }
        }
    };
    app.global::<KitsBridge>().set_show_button(show);
    {
        let mut ctl = c.borrow_mut();
        let records = ctl.save.session.kits_records();
        let seams = seams(&ctl);
        let running = ctl.save.is_saving();
        let kits = &mut ctl.save.kits;
        if let Some(page) = kits.page.as_mut()
            && !running
            && std::mem::take(&mut page.held)
        {
            page.select = true;
        }
        if let (Some(page), Some(records)) = (kits.page.as_mut(), records)
            && !page.unsaved
            && kits.after.is_none()
            && !same_records(&page.records, &records)
        {
            let names = match &page.model {
                Ok(_) => None,
                Err(_) => Some(page.names(&page.seeds())),
            };
            page.model = KitsModel::open(&records, seams, names.as_ref(), page.several);
            page.records = records;
            page.unwritten = None;
            page.gone_lines = None;
            page.looks.clear();
            page.made = None;
            page.making = None;
        }
    }
    draw(app, c);
}

fn check_passed(ctl: &crate::create_round::Ctl) -> bool {
    ctl.save
        .restore_handle()
        .is_some_and(|h| h.with_model(|m| ctl.node.with_ref(|n| m.step5(n).state.watchable())))
}

fn close(app: &AppWindow, c: &Shared) {
    {
        let mut ctl = c.borrow_mut();
        ctl.save.kits.page = None;
        ctl.save.kits.drop_chooser_answers();
    }
    // The drawn rows hold what was typed: they go now (spec 5.4).
    draw(app, c);
    app.global::<ShellBridge>().invoke_close_page();
}

/// Start the save of `bytes`, with `after` to do when it answers Ok.
fn save(app: &AppWindow, c: &Shared, bytes: Vec<u8>, after: After) {
    // While a save runs no second one starts, and what follows the running one stays. A
    // dialog's save counts too: a write now would go to the file a Save as is leaving.
    if c.borrow().save.job_runs() {
        with_page(c, |p| p.busy = true);
        draw(app, c);
        return;
    }
    if c.borrow().save.is_saving() {
        return;
    }
    c.borrow_mut().save.kits.after = Some(after);
    if !crate::save_load::start_kits_save(app, c, bytes) {
        c.borrow_mut().save.kits.after = None;
    }
}

/// Propose `mv` and save it.
fn do_move(app: &AppWindow, c: &Shared, mv: &Move, done: Done) {
    // Said before anything is dropped: the question or the made page stays.
    if c.borrow().save.job_runs() {
        with_page(c, |p| p.busy = true);
        draw(app, c);
        return;
    }
    let pending = {
        let mut ctl = c.borrow_mut();
        let node = gone::node_view(&ctl);
        let Some(page) = ctl.save.kits.page.as_mut() else {
            return;
        };
        // No open question or unsaved page outlives a move.
        page.drop_steps();
        let Ok(model) = page.model.as_ref() else {
            return;
        };
        match model.propose(mv) {
            Ok(p) => p,
            Err(r) => {
                let text = r.text().map(str::to_owned).or_else(|| match mv {
                    Move::NewKit { person } => refugium_view::kits::gone::refused_new_kit_at(
                        model,
                        *person,
                        r == Refusal::EverySeedBrought,
                        gone::held_at(page.coins.as_ref(), node.tip),
                        node.tip,
                    ),
                    _ if r == Refusal::CoinsNotMoved => Some(care::KP_74.to_owned()),
                    _ => None,
                });
                page.message = text.into_iter().collect();
                drop(ctl);
                draw(app, c);
                return;
            }
        }
    };
    let bytes = pending.bytes();
    save(app, c, bytes, After::Move(Box::new(pending), done));
}

/// The kits save answered; `result` is `finish_kits`'s.
pub(crate) fn saved(app: &AppWindow, c: &Shared, result: Result<(), String>) {
    let closed = {
        let mut ctl = c.borrow_mut();
        let open = ctl.save.session.is_open();
        let kits = &mut ctl.save.kits;
        let after = kits.after.take();
        if kits.page.is_none() {
            kits.unsaid = result.clone().err();
        }
        if let Some(page) = kits.page.as_mut() {
            page.unwritten = None;
            page.looks.clear();
            match after {
                Some(After::Move(pending, done)) => {
                    page.paged.clear();
                    // The person whose page was made still shows: its lines stand there.
                    let here = matches!(&done, Done::PageMade { person, .. }
                        if page.person.as_ref() == Some(person));
                    if let Ok(model) = page.model.as_mut() {
                        match model.commit(*pending, result) {
                            Ok(()) => match done {
                                Done::Nothing => page.message.clear(),
                                Done::Lines(l) => page.message = l,
                                Done::PageMade { lines, good, .. } if here => {
                                    page.message.clear();
                                    page.say_paged(lines);
                                    page.paged_good = good;
                                }
                                Done::PageMade { lines, .. } => page.message = lines,
                                Done::Read(l, typed) => {
                                    // Another file may wait for its code by now.
                                    if page.code == typed {
                                        page.found = None;
                                        page.code.zeroize();
                                    }
                                    page.message = l;
                                }
                                Done::Arranged(who) => {
                                    // Another person's page may show: its field is its own.
                                    if page.person == who {
                                        page.arranged.zeroize();
                                    }
                                    page.message.clear();
                                }
                                // Another page may show by now: its field is its own.
                                Done::Ticked {
                                    line,
                                    person,
                                    typed,
                                } => {
                                    if page.person == Some(person) {
                                        page.message.clear();
                                        // What was typed while the save ran stays.
                                        if let Some(rest) = page.ending.strip_prefix(&typed) {
                                            let rest = rest.to_owned();
                                            set_typed(&mut page.ending, &rest);
                                        }
                                        page.said = line;
                                    }
                                }
                            },
                            Err(e) if here => page.say_paged(vec![e]),
                            Err(e) => page.message = vec![e],
                        }
                    }
                }
                // Saved: `sync` reads the item's records again. A failed save leaves the names
                // screen and its typed text.
                Some(After::Names) => match result {
                    Ok(()) => page.message.clear(),
                    Err(e) => page.message = vec![e],
                },
                None => {}
            }
        }
        !open
    };
    // T20 closed the file: the page closes too (spec 5.4).
    if closed {
        close(app, c);
    }
    sync(app, c);
}

/// Text ending in `[..]` groups: the text, and the buttons' words.
fn cut(text: &str) -> (String, Vec<String>) {
    let mut body = text.trim_end();
    let mut labels = Vec::new();
    while let Some(rest) = body.strip_suffix(']') {
        let Some(at) = rest.rfind('[') else {
            break;
        };
        labels.push(rest[at + 1..].to_owned());
        body = rest[..at].trim_end();
    }
    labels.reverse();
    (body.to_owned(), labels)
}

/// The rows of one drawing.
struct Rows {
    out: Vec<KitsRow>,
    /// Whether controls that write are on.
    write: bool,
    /// Whether the ending's field is on: also while a save runs, so that no key is lost.
    typing: bool,
    /// Whether the node is synced, whether no job runs, and its name.
    node: (bool, bool, &'static str),
}

impl Rows {
    fn push(&mut self, row: KitsRow) {
        self.out.push(row);
    }

    fn of(kind: i32, text: impl Into<String>) -> KitsRow {
        KitsRow {
            kind,
            text: text.into().into(),
            enabled: true,
            ..Default::default()
        }
    }

    fn text(&mut self, text: impl Into<String>) {
        self.push(Self::of(0, text));
    }

    fn warn(&mut self, text: impl Into<String>) {
        self.push(Self::of(5, text));
    }

    fn head(&mut self, text: impl Into<String>) {
        self.push(Self::of(1, text));
    }

    /// A button; `writes` turns it off while nothing may be written.
    fn button(&mut self, text: &str, id: impl Into<String>, writes: bool) {
        let enabled = !writes || self.write;
        self.push(KitsRow {
            id: id.into().into(),
            enabled,
            ..Self::of(2, text)
        });
    }

    /// The last button's spoken name says which seed it is for: two seeds' buttons read alike.
    fn of_seed(&mut self, seed: &str) {
        if let Some(row) = self.out.last_mut() {
            row.note = format!("{}, {seed}", row.text).into();
        }
    }

    /// The last row takes the cursor.
    fn focus_last(&mut self) {
        if let Some(row) = self.out.last_mut() {
            row.focus = true;
        }
    }

    /// A button that needs a synced node and no running job; KP-55 stands beside it.
    fn node_button(&mut self, text: &str, id: &str, ready: bool) {
        let (synced, idle, state) = self.node;
        let enabled = self.write && synced && idle && ready;
        self.push(KitsRow {
            id: id.into(),
            enabled,
            ..Self::of(2, text)
        });
        if !synced {
            self.warn(words::KP_55.replace("<state>", state));
        }
    }

    /// A button that stands for a stored answer.
    fn choice(&mut self, text: &str, id: impl Into<String>, marked: bool) {
        let enabled = self.write;
        self.push(KitsRow {
            id: id.into().into(),
            enabled,
            markable: true,
            marked,
            ..Self::of(2, text)
        });
    }

    fn field(&mut self, kind: i32, label: impl Into<String>, id: &str, value: &str, note: &str) {
        let enabled = self.write;
        self.push(KitsRow {
            id: id.into(),
            value: value.into(),
            note: note.into(),
            enabled,
            ..Self::of(kind, label)
        });
    }

    /// A text of the spec with its bracketed buttons.
    fn asked(&mut self, text: &str, ids: &[&str], writes: bool) {
        let (body, labels) = cut(text);
        self.text(body);
        for (label, id) in labels.iter().zip(ids) {
            self.button(label, *id, writes);
        }
    }
}

/// Draw the page's rows.
pub(crate) fn draw(app: &AppWindow, c: &Shared) {
    fill_caches(c);
    let node = make::node_ready(c);
    let (rows, model) = {
        let ctl = c.borrow();
        let kits = &ctl.save.kits;
        let Some(page) = kits.page.as_ref() else {
            drop_rows(&kits.rows);
            make::show_dialog(app, None);
            return;
        };
        let session = &ctl.save.session;
        let no_file = page.unsaved || !session.is_open();
        let running = ctl.save.is_saving();
        let mut r = Rows {
            out: Vec::new(),
            write: !no_file && !page.several && !running,
            typing: !no_file && !page.several,
            node,
        };
        if page.several {
            r.warn(refugium_view::saveload::texts::T46.replace("<file name>", session.file_name()));
        }
        if no_file {
            let (body, labels) = cut(words::KP_08);
            r.warn(body);
            for l in labels {
                r.button(&l, "save", false);
            }
        }
        if kits.chooser_reminder {
            r.warn(words::FINISH_CHOOSING);
        }
        for line in top_lines(page) {
            // render already supplies this notice for every newer record.
            if line == words::KP_07
                && page
                    .model
                    .as_ref()
                    .is_ok_and(|m| m.notice() == Some(words::KP_07))
            {
                continue;
            }
            gone::line(&mut r, &line);
        }
        render(&mut r, page);
        (r.out, kits.rows.clone())
    };
    replace_rows(&model, &rows);
    make::show_dialog(
        app,
        c.borrow()
            .save
            .kits
            .page
            .as_ref()
            .and_then(|p| p.made.as_ref()),
    );
    // Another page, a question or a new line at the top: the page shows from its top.
    let mut ctl = c.borrow_mut();
    let kits = &mut ctl.save.kits;
    let now = kits
        .page
        .as_ref()
        .map(|p| (p.person.clone(), p.ask.is_some(), top_lines(p)));
    if kits.top != now {
        let line = now.as_ref().is_some_and(|n| !n.2.is_empty());
        let moved = kits.top.as_ref().map(|t| (&t.0, t.1)) != now.as_ref().map(|t| (&t.0, t.1));
        kits.top = now;
        if moved || line {
            let b = app.global::<KitsBridge>();
            b.set_view(b.get_view().wrapping_add(1));
        }
    }
}

/// KP-54 of the person shown and KP-69 of each given heir: each takes mr's calls, so it is read
/// once and kept until the records or the node change.
fn fill_caches(c: &Shared) {
    let mut ctl = c.borrow_mut();
    let mut seams = seams(&ctl);
    let (state, tip) = ctl
        .node
        .with_ref(|n| (n.state().name().to_owned(), n.session_tip()));
    let Some(page) = ctl.save.kits.page.as_mut() else {
        return;
    };
    let Ok(model) = page.model.as_ref() else {
        return;
    };
    match page.person.clone() {
        Some(name) => {
            let Some(i) = model.person(&name) else {
                return;
            };
            if page.unwritten.as_ref().is_none_or(|(n, _)| *n != name) {
                let node = NodeView {
                    state: state.clone(),
                    tip,
                    coins: None,
                };
                let lines = refugium_view::kits::page::unwritten(&page.records, model, i, &node);
                page.unwritten = Some((name.clone(), lines));
            }
            if page.gone_lines.as_ref().is_none_or(|(n, _)| *n != name) {
                let node = NodeView {
                    tip: tip.filter(|_| state == "Synced"),
                    state,
                    coins: None,
                };
                gone::fill(page, &node, i, &name);
            }
        }
        None => {
            let people = model.people().len();
            if (0..people).all(|i| page.looks.contains_key(&i)) {
                return;
            }
            // Spec 9.3: with a synced node a path whose block or date has come counts too.
            let synced = (state == "Synced" && tip.is_some())
                .then(|| {
                    seams.node = NodeView {
                        state,
                        tip,
                        coins: None,
                    };
                    KitsModel::open(&page.records, seams, None, page.several).ok()
                })
                .flatten();
            let model = synced.as_ref().unwrap_or(model);
            for i in 0..people {
                page.looks
                    .entry(i)
                    .or_insert_with(|| model.yearly_look(&page.records, i));
            }
        }
    }
}

/// The results and failures that stand at the page's top.
fn top_lines(page: &Page) -> Vec<String> {
    let mut lines = page.message.clone();
    if page.busy {
        lines.push(words::NOT_SAVED_BUSY.to_owned());
    }
    lines
}

/// Put `rows` into the model, keeping the row (and so its field, with its cursor) of each one
/// that stays: a row that appears or goes above a field must not give the field another's text.
fn replace_rows(model: &VecModel<KitsRow>, rows: &[KitsRow]) {
    let same = |a: &KitsRow, b: &KitsRow| {
        a.kind == b.kind && a.id == b.id && (!a.id.is_empty() || a.text == b.text)
    };
    for (i, row) in rows.iter().enumerate() {
        match model.row_data(i) {
            Some(old) if same(&old, row) => {
                if old != *row {
                    model.set_row_data(i, row.clone());
                }
            }
            // The row that stood here comes later, or `row` is new.
            Some(_) => {
                let later = (i + 1..model.row_count())
                    .find(|&k| model.row_data(k).is_some_and(|o| same(&o, row)));
                match later {
                    Some(k) => {
                        for _ in i..k {
                            model.remove(i);
                        }
                        model.set_row_data(i, row.clone());
                    }
                    None => model.insert(i, row.clone()),
                }
            }
            None => model.push(row.clone()),
        }
    }
    while model.row_count() > rows.len() {
        model.remove(model.row_count() - 1);
    }
}

fn drop_rows(model: &VecModel<KitsRow>) {
    model.set_vec(Vec::new());
}

fn render(r: &mut Rows, page: &Page) {
    let model = match &page.model {
        Ok(m) => m,
        Err(OpenKits::NoCard) => return,
        Err(OpenKits::Missing(m)) => {
            r.text(missing_text(m));
            return;
        }
        Err(OpenKits::Names { need, seeds }) => {
            names_screen(r, page, need, seeds);
            return;
        }
    };
    if let Some(notice) = model.notice() {
        if model.other_card() {
            r.asked(notice, &["newlist", "newlist-no"], true);
        } else {
            r.warn(notice);
        }
    }
    if let Some(Ask::Gone(step)) = page.ask {
        if let Some(i) = page.person_at() {
            gone::question(r, model, i, step, page.reading.is_some());
        }
        return;
    }
    if let Some(ask) = &page.ask {
        question(r, ask);
        return;
    }
    if let Some(boxq) = &page.boxq {
        r.button(words::ALL_KITS, "list", false);
        make::box_question(r, boxq, model);
        return;
    }
    if let Some(i) = page.person_at() {
        r.button(words::ALL_KITS, "list", false);
        if let Some(flow) = &page.flow {
            // The screen shows this person's kit and no other (spec 9.1).
            r.head(row_name(model, i));
            pack::flow(r, page, flow);
            return;
        }
        person_page(r, page, model, i);
        kp13(r, page, model);
    } else {
        list(r, page, model);
    }
    if all_checked(model) {
        r.text(words::KP_92);
    }
}

/// `SEED A`, or `SEED A, seat @1` when another seed of the card has the letter (spec 5.1).
fn seed_label(seed: &Seed, all: &[&Seed]) -> String {
    if all.iter().filter(|s| s.letter == seed.letter).count() > 1 {
        format!("SEED {}, seat @{}", seed.letter, seed.seat())
    } else {
        format!("SEED {}", seed.letter)
    }
}

fn names_screen(r: &mut Rows, page: &Page, need: &NamesNeed, seeds: &[Seed]) {
    let mut seeds: Vec<&Seed> = seeds.iter().collect();
    seeds.sort_by_key(|s| s.seat());
    for s in &seeds {
        let id = format!("name:{}", s.seat());
        r.field(
            3,
            words::KP_04.replace("SEED <L>", &seed_label(s, &seeds)),
            &id,
            page.typed.get(&s.seat()).map_or("", String::as_str),
            page.refused.get(&s.seat()).map_or("", String::as_str),
        );
        if page.focus.as_deref() == Some(&id)
            && let Some(last) = r.out.last_mut()
        {
            last.focus = true;
        }
    }
    r.text(words::KP_05);
    for s in &seeds {
        r.choice(
            &seed_label(s, &seeds),
            format!("owner:{}", s.seat()),
            page.owner == Some(s.seat()),
        );
    }
    if let NamesNeed::Same(same) = need
        && page.owner.is_some()
    {
        r.asked(&same.text(), &["same-yes", "same-no"], true);
    }
}

fn row_name(model: &KitsModel, i: usize) -> String {
    let Some(p) = model.people().get(i) else {
        return String::new();
    };
    if p.role == refugium_view::kits::record::Role::Owner {
        words::OWN_SPARE_SET.to_owned()
    } else {
        p.name.clone()
    }
}

fn list(r: &mut Rows, page: &Page, model: &KitsModel) {
    if model.record().keep.is_none() {
        r.asked(words::KP_01, &["keep", "keep-new", "keep-later"], true);
    }
    if page.ask_new_wallets {
        r.text(words::KP_02);
    }
    for line in model.marks_of_nobody() {
        r.warn(line);
    }
    r.text(words::KP_09);
    let moved = model.record().moved.is_some();
    for i in 0..model.people().len() {
        let Some(state) = model.state(i) else {
            continue;
        };
        let name = row_name(model, i);
        let role = model.people()[i].role;
        r.head(name.clone());
        r.text(state.word(role));
        if let Some(button) = state.button(role, moved) {
            r.button(button, format!("open:{i}"), false);
            if let Some(last) = r.out.last_mut() {
                last.note = format!("{button}, {name}").into();
            }
        } else if moved && state == State::Gone {
            r.text(words::KP_98.replace("<name>", &model.people()[i].name));
        }
        if state == State::OldKit {
            r.warn(care::KP_83.replace("<name>", &model.people()[i].name));
        }
        if let Some(text) = model.old_bag_cards_row(i) {
            r.text(text);
        }
        if let Some(Some(text)) = page.looks.get(&i) {
            pack::look(r, i, text);
        }
    }
    r.node_button(words::MAKE_BOX_PAGE, "boxpage", page.making.is_none());
    for (n, line) in page.box_said.iter().enumerate() {
        let (body, labels) = cut(line);
        r.warn(body);
        for (label, id) in labels.iter().zip(["box-check", "box-later"]) {
            r.button(label, format!("{id}:{n}"), false);
        }
    }
    kp13(r, page, model);
}

fn owner_of(model: &KitsModel) -> Option<usize> {
    model
        .people()
        .iter()
        .position(|p| p.role == refugium_view::kits::record::Role::Owner)
}

/// KP-13: for each brought seed's key whose card the owner has not yet checked (spec 6.1).
fn kp13(r: &mut Rows, page: &Page, model: &KitsModel) {
    let Some(owner) = owner_of(model) else {
        return;
    };
    let cards = model.cards(owner);
    let ticks = model
        .person_state(owner)
        .map(|s| s.ticks.clone())
        .unwrap_or_default();
    let all: Vec<&Seed> = model.people().iter().flat_map(|p| &p.seeds).collect();
    for (i, p) in model.people().iter().enumerate() {
        let Some(state) = model.person_state(i) else {
            continue;
        };
        let kept: Vec<u8> = model.kit_seeds(i).iter().map(Seed::seat).collect();
        for s in &p.seeds {
            let seat = s.seat();
            if !state.wheres.contains_key(&seat)
                || kept.contains(&seat)
                || page.later.contains(&seat)
            {
                continue;
            }
            let mut at = 0;
            let mut unchecked = false;
            for card in &cards {
                let n = card.strings.len();
                if card.seat.is_some_and(|c| s.seats.contains(&c))
                    && (at..at + n).any(|k| ticks.get(k) != Some(&true))
                {
                    unchecked = true;
                }
                at += n;
            }
            if unchecked {
                let text = words::KP_13.replace("<name>", &p.name);
                let (body, labels) = cut(&text);
                r.warn(body);
                for (label, id) in labels.iter().zip(["check-now", "later"]) {
                    r.button(label, format!("{id}:{seat}"), false);
                    r.of_seed(&seed_label(s, &all));
                }
            }
        }
    }
}

/// Every kit that is made here is checked: each seed's second copy, and each code of a kit whose
/// bag does not stay sealed.
fn all_checked(model: &KitsModel) -> bool {
    let kits: Vec<usize> = (0..model.people().len())
        .filter(|&i| !model.kit_seeds(i).is_empty())
        .collect();
    !kits.is_empty()
        && kits.iter().all(|&i| {
            model.person_state(i).is_some_and(|s| {
                let seeds = model
                    .kit_seeds(i)
                    .iter()
                    .all(|k| s.seeds.iter().any(|e| e.seat == k.seat()));
                let codes = !s.ticks.is_empty() && s.ticks.iter().all(|t| *t);
                seeds && (s.oldbag == Some(true) || codes)
            })
        })
}

fn question(r: &mut Rows, ask: &Ask) {
    match ask {
        Ask::Request => r.asked(
            words::KP_18,
            &["req-no", "req-cut", "req-clear", "req-unsure"],
            true,
        ),
        Ask::Has { text, .. } => {
            r.asked(text, &["has-yes", "has-no"], true);
        }
        Ask::Unpack(text) => r.asked(text, &["unpack-yes", "unpack-no"], true),
        // `render` shows these: they need the person.
        Ask::Gone(_) => {}
    }
}

fn kp10(r: &mut Rows, name: &str, seed: &str, seat: u8, answer: Option<bool>) {
    let text = words::KP_10
        .replace("<name>", name)
        .replace("SEED <L>", seed);
    let (body, labels) = cut(&text);
    r.text(body);
    for (i, label) in labels.iter().enumerate() {
        let (id, mine) = if i == 0 {
            ("box", Some(true))
        } else {
            ("has", Some(false))
        };
        r.choice(label, format!("{id}:{seat}"), answer == mine);
        r.of_seed(seed);
    }
}

fn person_page(r: &mut Rows, page: &Page, model: &KitsModel, i: usize) {
    let (Some(person), Some(_), Some(now)) =
        (model.people().get(i), model.person_state(i), model.state(i))
    else {
        return;
    };
    let name = person.name.clone();
    r.head(row_name(model, i));
    for line in page
        .unwritten
        .as_ref()
        .filter(|(n, _)| *n == name)
        .map_or(&[][..], |(_, l)| l.as_slice())
    {
        r.warn(line.clone());
    }
    // Spec 10: a gone kit or a seed that may be copied is said first, and stays.
    gone::lines(r, page, model, &name);
    let moved = model.record().moved.is_some();
    if matches!(now, State::Gone | State::OldKit) {
        r.text(now.word(person.role));
        if now == State::OldKit {
            r.warn(care::KP_83.replace("<name>", &name));
        }
        if let Some(button) = now.button(person.role, moved) {
            r.button(button, "newkit", true);
        }
        return;
    }
    if now.closed() {
        r.text(now.word(person.role));
        if let Some(since) = model.held_since(i) {
            r.text(since);
        }
        if let Some(text) = model.old_bag_cards_row(i) {
            r.text(text);
        }
        // Spec 5.6: a given kit's page is made again.
        if now == State::Given && !model.kit_seeds(i).is_empty() {
            page_step(r, page, &name);
        }
        pack::packed_buttons(r, model, i);
        gone::buttons(r, model, i, &now);
        return;
    }
    open_kit(r, page, model, i, now);
    gone::buttons(r, model, i, &now);
}

/// The steps of a kit that is not packed yet.
fn open_kit(r: &mut Rows, page: &Page, model: &KitsModel, i: usize, now: State) {
    let (Some(person), Some(state)) = (model.people().get(i), model.person_state(i)) else {
        return;
    };
    let name = person.name.clone();
    let mut seeds: Vec<&Seed> = person.seeds.iter().collect();
    seeds.sort_by_key(|s| s.seat());
    let all: Vec<&Seed> = model.people().iter().flat_map(|p| &p.seeds).collect();
    for s in &seeds {
        let answer = state
            .wheres
            .get(&s.seat())
            .map(|w| *w == refugium_view::kits::record::Where::InBox);
        kp10(r, &name, &seed_label(s, &all), s.seat(), answer);
        if answer.is_none() {
            return;
        }
    }
    let kit = model.kit_seeds(i);
    if kit.is_empty() {
        return;
    }
    let heir_sealed = state.oldbag == Some(true);
    if model.asks_oldbag(i) {
        r.asked(
            &words::KP_11.replace("<name>", &name),
            &["sealed", "unsealed"],
            true,
        );
        return;
    }
    if heir_sealed {
        r.text(sealed_text(&kit, &name));
        seed_step(r, page, model, i, &kit);
    } else {
        steps(r, page, model, i, &kit, now);
    }
    if let Some(text) = model.old_bag_cards_row(i) {
        r.text(text);
    }
    let last_paged = page_step(r, page, &name);
    r.head(words::STEP_PACK);
    pack::pack_step(r, model, i, &name);
    if page.focus.as_deref() == Some(PAGED) && last_paged.is_some() {
        // The view goes to the next step's button, the lines just above it; with no such
        // button, to the last line.
        let at = r.out.iter().position(|row| row.id == "pack").or(last_paged);
        if let Some(row) = at.and_then(|n| r.out.get_mut(n)) {
            row.focus = true;
        }
    }
}

/// Step 5: the page's button, then what came of the last press; the row of its last line.
fn page_step(r: &mut Rows, page: &Page, name: &str) -> Option<usize> {
    r.head(words::STEP_PAGE);
    let button = words::MAKE_PAGE.replace("<name>", name);
    let written = page
        .unwritten
        .as_ref()
        .is_some_and(|(n, l)| n == name && l.is_empty());
    r.node_button(&button, "page", written && page.making.is_none());
    for line in &page.paged {
        if page.paged_good.contains(line) {
            r.text(line.clone());
        } else {
            r.warn(line.clone());
        }
    }
    let last_paged = (!page.paged.is_empty()).then(|| r.out.len() - 1);
    if page.making.is_some() {
        r.text(refugium_view::mr_panel::WORKING);
    }
    last_paged
}

fn sealed_text(kit: &[Seed], name: &str) -> String {
    let letters: Vec<char> = kit.iter().map(|s| s.letter).collect();
    if let [a, b] = letters[..] {
        return words::KP_14_TWO
            .replace("SEED F and SEED G", &format!("SEED {a} and SEED {b}"))
            .replace("<NAME>", &name.to_uppercase())
            .replace("<name>", name);
    }
    words::KP_14
        .replace("SEED <L>", &refugium_view::kits::seed_names(&letters))
        .replace("<NAME>", &name.to_uppercase())
        .replace("<name>", name)
}

/// Step 1, also for a bag that stays sealed: its second seed plate is still made and checked.
fn seed_step(r: &mut Rows, page: &Page, model: &KitsModel, i: usize, kit: &[Seed]) {
    let Some(state) = model.person_state(i) else {
        return;
    };
    let name = model.people()[i].name.clone();
    let record = model.record();
    r.head(words::STEP_SEED);
    let checked = |seat: u8| state.seeds.iter().any(|e| e.seat == seat);
    for s in kit {
        let request = record.requests.last();
        let text = words::KP_20
            .replace("<name>", &name)
            .replace("<L>", &s.letter.to_string());
        let text = match request {
            None => text
                .split_once(" 2. ")
                .map_or(text.clone(), |(a, _)| a.to_owned()),
            Some(q) => text.replace(
                "<command>",
                &KIT_SEED_COMMAND
                    .replace("<set8>", record.set.get(..8).unwrap_or(&record.set))
                    .replace("<L>", &s.letter.to_string())
                    .replace("<seat>", &s.seat().to_string())
                    .replace("<req4>", q.id.get(..4).unwrap_or(&q.id)),
            ),
        };
        r.text(text);
        if request.is_some() {
            r.text(words::KP_20A);
            if !checked(s.seat()) {
                r.warn(words::KP_19.replace("<NAME>", &name.to_uppercase()));
            }
        }
    }
    r.button(words::SAVE_REQUEST, "request", true);
    r.button(words::READ_CHECK, "read", true);
    if let Some(found) = &page.found {
        r.field(4, found.says(&name), "code", &page.code, "");
    }
    for e in &state.seeds {
        if e.passphrase
            && state.role == refugium_view::kits::record::Role::Heir
            && state.arranged.is_none()
        {
            r.field(
                4,
                words::KP_51.replace("<name>", &name),
                "arranged",
                &page.arranged,
                "",
            );
            break;
        }
    }
}

fn steps(r: &mut Rows, page: &Page, model: &KitsModel, i: usize, kit: &[Seed], now: State) {
    let Some(state) = model.person_state(i) else {
        return;
    };
    let name = model.people()[i].name.clone();
    let cards = model.cards(i);
    let codes: usize = cards.iter().map(|c| c.strings.len()).sum();
    // KP-25 stays, with its answer marked, until every code is ticked.
    let skip = page.check_them.contains(&name);
    if state.ticks.iter().any(|t| !*t) {
        let (body, labels) = cut(&words::KP_25.replace("<name>", &name));
        r.text(body);
        for (label, id) in labels.iter().zip(["check-them", "cut-new"]) {
            r.choice(label, id, skip == (id == "check-them"));
        }
    }
    seed_step(r, page, model, i, kit);
    let paper = state.form == Form::Paper;
    if !skip {
        r.head(words::STEP_SAVE);
        let can_print = !state.oldbag.unwrap_or(false) && !now.closed();
        if !paper {
            r.text(words::KP_21);
            let nobody = model.plan_people().is_empty();
            r.button(words::SAVE_KITS, "plans", true);
            if nobody && let Some(last) = r.out.last_mut() {
                last.enabled = false;
            }
            for (file, digest) in page.digests.get(&name).map_or(&[][..], Vec::as_slice) {
                r.text(
                    words::KP_22
                        .replace("<command>", &KIT_WRITE_COMMAND.replace("<file>", file))
                        .replace("<digest>", digest),
                );
            }
        }
        if can_print {
            r.button(&words::PRINT.replace("<name>", &name), "print", true);
            if paper {
                r.button(&words::STEEL.replace("<name>", &name), "steel", true);
            }
        }
    }
    if !paper && !skip {
        r.head(words::STEP_CUT);
        let next = state.ticks.iter().position(|t| !*t);
        let mut at = 0;
        let mut k = cards.len();
        for (n, c) in cards.iter().enumerate() {
            at += c.strings.len();
            if next.is_some_and(|x| x < at) {
                k = n + 1;
                break;
            }
        }
        r.text(
            words::KP_23
                .replace("<N>", &cards.len().to_string())
                .replace("<k>", &k.to_string())
                .replace("<what it is>", &what(model, cards.get(k.saturating_sub(1)))),
        );
        for (n, c) in cards.iter().enumerate() {
            r.text(card_line(model, n, cards.len(), c));
        }
    }
    r.head(words::STEP_CHECK);
    r.text(words::KP_24);
    let note = if page.held {
        words::NOT_SAVED_BUSY
    } else {
        &page.said
    };
    r.field(4, words::STEP_CHECK, "end", &page.ending, note);
    let typing = r.typing;
    if let Some(last) = r.out.last_mut() {
        last.enabled = typing;
        last.focus = page.focus.as_deref() == Some("end");
        last.select = page.select;
    }
    r.button(words::WHOLE_LINE, "whole", false);
    let mut at = 0;
    for (n, c) in cards.iter().enumerate() {
        let len = c.strings.len();
        let found = (at..at + len)
            .filter(|k| state.ticks.get(*k) == Some(&true))
            .count();
        at += len;
        r.text(
            words::KP_40
                .replace("<k>", &(n + 1).to_string())
                .replace("<N>", &cards.len().to_string())
                .replace("<what it is>", &what(model, Some(c)))
                .replace("<m>", &found.to_string())
                .replace("<M>", &len.to_string()),
        );
        if found > 0 {
            r.button(words::UNTICK, format!("untick:{n}"), true);
        }
    }
    if codes > 0 && state.ticks.iter().all(|t| *t) {
        r.text(words::KP_46);
    }
}

/// What a card of the kit is.
fn what(model: &KitsModel, card: Option<&refugium_view::kits::people::KitCard>) -> String {
    match card.and_then(|c| c.seat) {
        None => words::CARD_WALLET.to_owned(),
        Some(seat) => words::CARD_KEY.replace(
            "<name>",
            model
                .people()
                .iter()
                .find(|p| p.seats().contains(&seat))
                .map_or("", |p| p.name.as_str()),
        ),
    }
}

fn card_line(
    model: &KitsModel,
    n: usize,
    of: usize,
    card: &refugium_view::kits::people::KitCard,
) -> String {
    format!("CARD {}/{of}: {}", n + 1, what(model, Some(card)))
}

fn press(app: &AppWindow, c: &Shared, id: &str) {
    let (verb, arg) = id.split_once(':').unwrap_or((id, ""));
    let seat: Option<u8> = arg.parse().ok();
    let index: Option<usize> = arg.parse().ok();
    with_page(c, |p| p.busy = false);
    if pack::press(app, c, verb, index) || gone::press(app, c, verb, index) {
        return;
    }
    match verb {
        "page" => {
            let person = c
                .borrow()
                .save
                .kits
                .page
                .as_ref()
                .and_then(|p| p.person.clone());
            if person.is_some() {
                make::start(app, c, person, BTreeMap::new());
            }
        }
        "boxpage" => with_page(c, |p| {
            p.drop_steps();
            p.box_said.clear();
            p.boxq = Some(make::BoxAsk::default());
        }),
        "box-own" | "box-root" | "box-no" | "box-card-yes" | "box-card-no" => {
            make::box_answer(app, c, verb, seat);
        }
        "box-check" => {
            let owner = owner_name(c);
            with_page(c, |p| {
                p.show(owner);
                p.focus = Some("end".into());
            });
        }
        "box-later" => with_page(c, |p| {
            if let Some(n) = index
                && n < p.box_said.len()
            {
                p.box_said.remove(n);
            }
        }),
        "save" => {
            app.global::<crate::ui::SaveLoadBridge>()
                .invoke_header_save();
        }
        "owner" => {
            with_page(c, |p| p.owner = seat);
            try_names(app, c);
        }
        "same-yes" | "same-no" => same(app, c, verb == "same-yes"),
        "keep" => do_move(app, c, &Move::Keep(Keep::Kits), Done::Nothing),
        "keep-later" => do_move(app, c, &Move::Keep(Keep::Later), Done::Nothing),
        "keep-new" => with_page(c, |p| p.ask_new_wallets = true),
        "newlist" => do_move(app, c, &Move::NewList, Done::Nothing),
        "newlist-no" => close(app, c),
        "open" => {
            let Some(i) = index else {
                return;
            };
            // Spec 6.1: any [Start] stores `kits`; no other button does.
            let (name, start) = {
                let ctl = c.borrow();
                let m = ctl
                    .save
                    .kits
                    .page
                    .as_ref()
                    .and_then(|p| p.model.as_ref().ok());
                (
                    m.and_then(|m| m.people().get(i)).map(|p| p.name.clone()),
                    m.is_some_and(|m| {
                        m.state(i) == Some(State::NotStarted) && m.record().keep != Some(Keep::Kits)
                    }),
                )
            };
            with_page(c, |p| p.show(name));
            if start {
                do_move(app, c, &Move::Keep(Keep::Kits), Done::Nothing);
            }
            gone::look(app, c);
        }
        "box" => {
            if let (Some(seat), Some(person)) = (seat, current(c)) {
                do_move(app, c, &Move::InBox { person, seat }, Done::Nothing);
            }
        }
        "has" => {
            let (Some(seat), Some(person)) = (seat, current(c)) else {
                return;
            };
            with_page(c, |p| {
                let text = p.model.as_ref().ok().and_then(|m| m.has_it(person, seat));
                p.ask = text.map(|t| Ask::Has {
                    seat,
                    text: match t {
                        HasIt::Kp95(t) | HasIt::Kp12(t) => t,
                    },
                });
            });
        }
        "has-yes" => {
            let Some(person) = current(c) else {
                return;
            };
            let Some(Ask::Has { seat, .. }) = take_ask(c) else {
                return;
            };
            do_move(app, c, &Move::Brought { person, seat }, Done::Nothing);
        }
        "has-no" => {
            take_ask(c);
        }
        "sealed" | "unsealed" => {
            if let Some(person) = current(c) {
                let mv = Move::OldBag {
                    person,
                    sealed: verb == "sealed",
                };
                do_move(app, c, &mv, Done::Nothing);
            }
        }
        "check-now" => {
            let owner = owner_name(c);
            with_page(c, |p| {
                p.show(owner);
                p.focus = Some("end".into());
            });
        }
        "list" => with_page(c, |p| p.show(None)),
        "later" => with_page(c, |p| {
            p.later.extend(seat);
        }),
        "check-them" => {
            with_page(c, |p| {
                if let Some(n) = p.person.clone() {
                    p.check_them.insert(n);
                }
            });
        }
        "cut-new" => with_page(c, |p| {
            if let Some(n) = p.person.clone() {
                p.check_them.remove(&n);
            }
        }),
        "request" => with_page(c, |p| p.ask = Some(Ask::Request)),
        "req-no" => {
            take_ask(c);
            choose(app, c, For::Request(Vec::new()));
        }
        "req-cut" => answer(c, words::KP_18A),
        "req-unsure" => answer(c, words::KP_18C),
        // KP-18b shows, then the file is saved (spec 6.2).
        "req-clear" => {
            answer(c, words::KP_18B);
            choose(app, c, For::Request(vec![words::KP_18B.to_owned()]));
        }
        "read" => choose(app, c, For::Check),
        "plans" => choose(app, c, For::Plans),
        "print" => {
            let name = c
                .borrow()
                .save
                .kits
                .page
                .as_ref()
                .and_then(|p| p.person.clone());
            if let Some(name) = name {
                choose(app, c, For::Print(name));
            }
        }
        "steel" => {
            if let Some(person) = current(c) {
                let mv = Move::ChangeForm {
                    person,
                    form: Form::Steel,
                };
                do_move(app, c, &mv, Done::Nothing);
            }
        }
        "whole" => with_page(c, |p| p.focus = Some("end".into())),
        "untick" => {
            if let (Some(person), Some(card)) = (current(c), index) {
                do_move(app, c, &Move::Untick { person, card }, Done::Nothing);
            }
        }
        _ => {}
    }
}

fn owner_name(c: &Shared) -> Option<String> {
    let ctl = c.borrow();
    let m = ctl
        .save
        .kits
        .page
        .as_ref()
        .and_then(|p| p.model.as_ref().ok())?;
    owner_of(m).map(|i| m.people()[i].name.clone())
}

fn with_page(c: &Shared, f: impl FnOnce(&mut Page)) {
    if let Some(page) = c.borrow_mut().save.kits.page.as_mut() {
        f(page);
    }
}

fn current(c: &Shared) -> Option<usize> {
    c.borrow().save.kits.page.as_ref().and_then(Page::person_at)
}

fn take_ask(c: &Shared) -> Option<Ask> {
    c.borrow_mut().save.kits.page.as_mut()?.ask.take()
}

/// The question is answered and `text` shows.
fn answer(c: &Shared, text: &str) {
    take_ask(c);
    with_page(c, |p| p.message = vec![text.to_owned()]);
}

fn edited(c: &Shared, id: &str, text: &str) {
    with_page(c, |p| {
        p.focus = None;
        p.select = false;
        match id.split_once(':') {
            Some(("name", seat)) => {
                if let Ok(seat) = seat.parse::<u8>() {
                    p.typed.insert(seat, text.to_owned());
                    p.refused.remove(&seat);
                }
            }
            _ => match id {
                "code" => set_typed(&mut p.code, text),
                "end" => {
                    set_typed(&mut p.ending, text);
                    p.said.clear();
                }
                "arranged" => set_typed(&mut p.arranged, text),
                "title" | "bag" | "word" => {
                    set_typed(&mut p.entry, text);
                    p.note.clear();
                }
                _ => {}
            },
        }
    });
}

/// A field was left (or Enter pressed).
fn left(app: &AppWindow, c: &Shared, id: &str, enter: bool) {
    with_page(c, |p| p.focus = None);
    if let Some(("name", seat)) = id.split_once(':') {
        if let Ok(seat) = seat.parse::<u8>() {
            with_page(c, |p| {
                if let Some(t) = p.typed.get(&seat).and_then(|n| name_refusal(n)) {
                    p.refused.insert(seat, t);
                }
            });
            try_names(app, c);
        }
        return;
    }
    match id {
        "title" | "bag" | "word" if enter => pack::entered(app, c, id),
        "code" => code(app, c),
        "end" if enter => ending(app, c),
        "arranged" => {
            let typed = c
                .borrow()
                .save
                .kits
                .page
                .as_ref()
                .is_some_and(|p| p.arranged.trim() == "arranged");
            if typed && let Some(person) = current(c) {
                let who = c
                    .borrow()
                    .save
                    .kits
                    .page
                    .as_ref()
                    .and_then(|p| p.person.clone());
                do_move(app, c, &Move::Arranged { person }, Done::Arranged(who));
            }
        }
        _ => {}
    }
}

/// Once every name is given and KP-05 answered, the names are read and saved.
fn try_names(app: &AppWindow, c: &Shared) {
    let named = {
        let mut ctl = c.borrow_mut();
        if ctl.save.is_saving() {
            return;
        }
        let seams = seams(&ctl);
        let Some(page) = ctl.save.kits.page.as_mut() else {
            return;
        };
        let seeds = page.seeds();
        if seeds.is_empty() || page.owner.is_none() || !page.refused.is_empty() {
            return;
        }
        let names = page.names(&seeds);
        if names.by_seat.values().any(|n| n.trim().is_empty()) {
            return;
        }
        match KitsModel::open(&page.records, seams, Some(&names), page.several) {
            Ok(model) => Some(model),
            // KP-94 and the refusals show on the names screen.
            Err(e) => {
                page.model = Err(e);
                None
            }
        }
    };
    if let Some(model) = named {
        save(app, c, model.record().to_bytes(), After::Names);
    }
}

/// KP-94's answer.
fn same(app: &AppWindow, c: &Shared, one: bool) {
    with_page(c, |p| {
        let Err(OpenKits::Names {
            need: NamesNeed::Same(same),
            seeds,
        }) = &p.model
        else {
            return;
        };
        let (same, mut names) = (same.clone(), p.names(seeds));
        if one {
            p.one_person
                .insert(refugium_view::kits::people::same_form(&same.name));
        } else {
            same.change(&mut names);
            p.typed = names.by_seat;
            let mut seats = same.seats.clone();
            seats.sort_unstable();
            p.focus = seats.get(1).map(|s| format!("name:{s}"));
            // KP-94 is answered: it goes, until the names are compared again.
            p.model = Err(OpenKits::Names {
                need: NamesNeed::Missing,
                seeds: seeds.clone(),
            });
        }
    });
    if one {
        try_names(app, c);
    }
}

fn code(app: &AppWindow, c: &Shared) {
    let (mv, lines, typed) = {
        let mut ctl = c.borrow_mut();
        let Some(page) = ctl.save.kits.page.as_mut() else {
            return;
        };
        let (Some(found), Ok(model)) = (page.found.as_ref(), page.model.as_ref()) else {
            return;
        };
        if page.code.trim().is_empty() {
            return;
        }
        let name = page.person.clone().unwrap_or_default();
        match model.code_typed(found, &page.code) {
            None => {
                page.message = vec![words::KP_31.to_owned()];
                return;
            }
            Some(mv) => (mv, found.done(&name), page.code.clone()),
        }
    };
    do_move(app, c, &mv, Done::Read(lines, typed));
}

fn ending(app: &AppWindow, c: &Shared) {
    let mv = {
        let mut ctl = c.borrow_mut();
        // While a save runs the text stays, and the holder is told that nothing took it.
        if ctl.save.is_saving() {
            if let Some(page) = ctl.save.kits.page.as_mut() {
                page.held = true;
                page.select = false;
            }
            drop(ctl);
            draw(app, c);
            return;
        }
        let Some(page) = ctl.save.kits.page.as_mut() else {
            return;
        };
        let Some(person) = page.person_at() else {
            return;
        };
        let Ok(model) = page.model.as_ref() else {
            return;
        };
        match model.ending(person, &page.ending) {
            Ending::Found(at) => {
                let cards = model.cards(person);
                let mut k = 0;
                let mut start = 0;
                for (n, card) in cards.iter().enumerate() {
                    if at < start + card.strings.len() {
                        k = n;
                        break;
                    }
                    start += card.strings.len();
                }
                let ticks = model
                    .person_state(person)
                    .map(|s| s.ticks.clone())
                    .unwrap_or_default();
                let len = cards.get(k).map_or(0, |c| c.strings.len());
                let m = 1
                    + (start..start + len)
                        .filter(|i| ticks.get(*i) == Some(&true))
                        .count();
                let line = words::KP_40
                    .replace("<k>", &(k + 1).to_string())
                    .replace("<N>", &cards.len().to_string())
                    .replace("<what it is>", &what(model, cards.get(k)))
                    .replace("<m>", &m.to_string())
                    .replace("<M>", &len.to_string());
                let done = Done::Ticked {
                    line,
                    person: page.person.clone().unwrap_or_default(),
                    typed: page.ending.clone(),
                };
                Some((Move::Tick { person, code: at }, done))
            }
            other => {
                let name = page.person.clone().unwrap_or_default();
                page.said = other.text(&name).unwrap_or_default();
                None
            }
        }
    };
    if let Some((mv, done)) = mv {
        do_move(app, c, &mv, done);
    }
}

/// Open a chooser; its answer comes back to [`picked`].
fn choose(app: &AppWindow, c: &Shared, why: For) {
    let (picker, generation) = {
        let mut ctl = c.borrow_mut();
        // While one is open no second opens.
        if ctl.save.kits.chooser_open {
            ctl.save.kits.chooser_reminder = true;
            // The line stands at the top and the button pressed can be far below: the next
            // drawing shows the page from its top.
            ctl.save.kits.top = None;
            return;
        }
        ctl.save.kits.chooser_open = true;
        (ctl.save.kits.picker.clone(), ctl.save.kits.generation)
    };
    let title = match &why {
        For::Request(_) => TITLE_REQUEST.to_owned(),
        For::Plans => TITLE_PLANS.to_owned(),
        For::Print(name) => TITLE_PRINT.replace("<name>", name),
        For::Check => TITLE_CHECK.to_owned(),
    };
    let file = matches!(why, For::Check);
    let start = std::env::home_dir().and_then(|h| crate::picker::default_start(&h));
    let weak = app.as_weak();
    let reply: crate::picker::PickReply = Box::new(move |path| {
        let _ = slint::invoke_from_event_loop(move || {
            let ctl = CURRENT.with(|c| c.borrow().as_ref().map(|(_, ctl)| ctl.clone()));
            let (Some(app), Some(ctl)) = (weak.upgrade(), ctl) else {
                return;
            };
            let stale = {
                let mut c = ctl.borrow_mut();
                c.save.kits.chooser_open = false;
                c.save.kits.chooser_reminder = false;
                c.save.kits.generation != generation
            };
            if stale {
                // The answer is dropped, and so is the line that asks for it.
                draw(&app, &ctl);
                return;
            }
            if let Some(path) = path {
                picked(&app, &ctl, why, &path);
            } else if matches!(why, For::Request(_)) {
                with_page(&ctl, |p| {
                    p.message = vec![words::NO_REQUEST_SAVED.to_owned()]
                });
            }
            draw(&app, &ctl);
        });
    });
    if file {
        picker.file_titled(&title, start.as_deref(), reply);
    } else {
        picker.folder_titled(&title, start.as_deref(), reply);
    }
}

/// The most bytes of a check file (spec 3).
const CHECK_MAX_BYTES: u64 = 65_536;

/// A chosen check file, read without a wait on a pipe and no further than one byte over the
/// limit. What cannot be read reads as empty, which the reader refuses (KP-27a); a file over
/// the limit keeps one byte more than the limit, which the reader refuses for its size.
fn read_check_file(path: &Path) -> Vec<u8> {
    let limit = CHECK_MAX_BYTES + 1;
    read_regular_bounded(path, limit).unwrap_or_else(|_| {
        let larger = std::fs::symlink_metadata(path).is_ok_and(|m| m.is_file() && m.len() > limit);
        if larger {
            vec![0; usize::try_from(limit).unwrap_or(0)]
        } else {
            Vec::new()
        }
    })
}

/// A save runs, a dialog's (Save as) included.
fn saving(c: &Shared) -> bool {
    let ctl = c.borrow();
    ctl.save.is_saving() || ctl.save.job_runs()
}

/// Whether the page's changes can be saved now (spec 5.4). No file is written while a save
/// runs: the move that follows would be refused.
fn writable(c: &Shared) -> bool {
    !saving(c) && {
        let ctl = c.borrow();
        let session = &ctl.save.session;
        ctl.save
            .kits
            .page
            .as_ref()
            .is_some_and(|p| !p.unsaved && !p.several && session.is_open())
    }
}

fn write_refusal(e: &refugium_view::kits::request::WriteError) -> String {
    use refugium_view::kits::request::WriteError;
    match e {
        WriteError::Exists(path) => words::KP_26.replace(
            "<file>",
            &path.file_name().unwrap_or_default().to_string_lossy(),
        ),
        WriteError::Secret => refugium_view::field_guard::SEED_RULE_TEXT.to_owned(),
        WriteError::Io(e) => e.to_string(),
    }
}

fn picked(app: &AppWindow, c: &Shared, why: For, path: &Path) {
    // A check file is only read here; every other choice writes a file, and only when the move
    // that follows can be saved (spec 5.4). A save may have started while the chooser was open.
    if !matches!(why, For::Check) && !writable(c) {
        if saving(c) {
            with_page(c, |p| p.busy = true);
        }
        return;
    }
    match why {
        For::Request(note) => {
            let result = c
                .borrow_mut()
                .save
                .kits
                .page
                .as_ref()
                .and_then(|p| p.model.as_ref().ok())
                .map(|m| m.save_request(path));
            match result {
                Some(Ok((_, mv))) => do_move(app, c, &mv, Done::Lines(note)),
                Some(Err(Some(e))) => with_page(c, |p| p.message = vec![write_refusal(&e)]),
                _ => {}
            }
        }
        For::Check => {
            let bytes = read_check_file(path);
            with_page(c, |p| {
                let Ok(model) = p.model.as_ref() else {
                    return;
                };
                p.message.clear();
                p.code.clear();
                p.found = None;
                match model.read_check(&bytes) {
                    Ok(found) => {
                        let name = model.people().get(found.person).map(|x| x.name.clone());
                        // Only the same holder keeps an unfinished ending.
                        // The check code and all other fields still reset.
                        let ending = (name.is_some() && p.person == name)
                            .then(|| std::mem::take(&mut p.ending));
                        p.show(name);
                        if let Some(ending) = ending {
                            p.ending = ending;
                        }
                        p.found = Some(found);
                    }
                    Err(refusal) => p.message = vec![refusal.text()],
                }
            });
        }
        For::Plans => plans(c, path),
        For::Print(name) => print(app, c, path, &name),
    }
}

fn plans(c: &Shared, dir: &Path) {
    let mut ctl = c.borrow_mut();
    let limits = ctl.save.kits.limits;
    let Some(page) = ctl.save.kits.page.as_mut() else {
        return;
    };
    let Ok(model) = page.model.as_ref() else {
        return;
    };
    let mut lines = Vec::new();
    let mut digests = BTreeMap::new();
    for i in model.plan_people() {
        let name = model.people()[i].name.clone();
        match model.plans(i, limits.0, limits.1) {
            Err(text) => lines.push(text.replace("<name>", &name)),
            Ok(plan) => match files::write(dir, &plan) {
                Ok(_) => {
                    let d = plan
                        .iter()
                        .map(|f| (f.name.clone(), f.digest.clone()))
                        .collect();
                    digests.insert(name, d);
                }
                Err(e) => lines.push(write_refusal(&e)),
            },
        }
    }
    page.digests.extend(digests);
    page.message = lines;
}

/// The printed list, then `paper` (spec 6.2); the file alone when it is `paper` already.
fn print(app: &AppWindow, c: &Shared, dir: &Path, name: &str) {
    let mv = {
        let mut ctl = c.borrow_mut();
        let Some(page) = ctl.save.kits.page.as_mut() else {
            return;
        };
        let Ok(model) = page.model.as_ref() else {
            return;
        };
        let Some(i) = model.person(name) else {
            return;
        };
        let Some((file, text)) = model.print_list(i) else {
            return;
        };
        let plan = PlanFile {
            name: file,
            text,
            digest: String::new(),
            x: 1,
            y: 1,
            cards: 0..0,
        };
        if let Err(e) = files::write(dir, &[plan]) {
            page.message = vec![write_refusal(&e)];
            return;
        }
        page.message.clear();
        let paper = model.person_state(i).is_some_and(|s| s.form == Form::Paper);
        (!paper).then_some(Move::ChangeForm {
            person: i,
            form: Form::Paper,
        })
    };
    if let Some(mv) = mv {
        do_move(app, c, &mv, Done::Nothing);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kits_check_file_read_stops_at_the_bound() {
        let path = std::env::temp_dir().join(format!("kits-check-bound-{}", std::process::id()));
        std::fs::write(&path, vec![b'x'; 200_000]).unwrap();
        let read = read_check_file(&path);
        std::fs::remove_file(&path).unwrap();
        assert_eq!(read.len(), 65_537);
    }

    #[test]
    fn kits_seeds_with_one_letter_show_their_seats() {
        let seeds = [('A', 0), ('A', 1), ('C', 2)].map(|(letter, seat)| Seed {
            letter,
            seats: vec![seat],
        });
        let all: Vec<&Seed> = seeds.iter().collect();
        let shown: Vec<String> = all.iter().map(|s| seed_label(s, &all)).collect();
        assert_eq!(shown, ["SEED A, seat @0", "SEED A, seat @1", "SEED C"]);
    }

    #[test]
    fn kits_sealed_text_names_both_seeds() {
        let kit = [('G', 0), ('K', 1)].map(|(letter, seat)| Seed {
            letter,
            seats: vec![seat],
        });
        let text = sealed_text(&kit, "Fay");
        assert!(text.contains("SEED G and SEED K are in"), "{text}");
        assert!(text.contains("marked FAY, SECRET"), "{text}");
    }
}
