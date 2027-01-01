//! The round's Create controller (plan lane D23, D23-3; UI §8.3): binds
//! refugium-view's [`CreateModel`] to `CreateBridge`. Every rule and text is
//! the model's; this module converts and forwards. Step 3's path line call
//! and every Mint job run on an mr worker thread with `STACK_BYTES` of stack
//! ([`worker::mr_call`]), their results coming back on the UI thread. Mint is
//! a job of the session's node ([`NodeHandle`]). It also asks the close
//! question (§8.3 Minted) and runs PMD-4's save dialog. No timer.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use refugium_node::node::{Clock, Node, SystemClock};
use refugium_view::create::menu::path::{self, EditorPart, Field, NbMode, PathId, PathKind, Unit};
use refugium_view::create::menu::{Band, Offer, RefugeId};
use refugium_view::create::warnings::WarningLine;
use refugium_view::create::{
    self, Consent, CreateApi, CreateModel, Disclosure, HeirCard, Level, MintCall, MintDone,
    PathDone, PathLine, RailStatus, RealApi, Role, RowId, SaveResult, SlotTable,
};
use refugium_view::mr_panel::{self, LegendContext, Panel, Shown};
use refugium_view::saveload::model::StepAccess;
use refugium_view::wizard::texts::fill;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::node_screen::NodeHandle;
use crate::picker::Picker;
use crate::round_fields::panel_view;
use crate::save_load::{self, SaveState};
use crate::sitting_spawn::EnvSnapshot;
use crate::ui::RoundBridge;
use crate::ui::{
    AppWindow, CrBand, CrCardLine, CrChoice, CrConsent, CrDateNote, CrEdPart, CrExtra, CrKit,
    CrLetter, CrOffer, CrPathRow, CrPerson, CrPickKind, CrPickPerson, CrPicker, CrPreset, CrRail,
    CrRefuge, CrRoleBox, CrRow, CrSeat, CrSeedBlock, CrSeedChoice, CrSet, CrStartRefuge,
    CrSummaryRefuge, CrSummaryRow, CrTile, CrWalkRow, CrWarning, CreateBridge, PanelView,
};
use crate::{diag, worker};

mod kits;
mod phone;
mod public_kit;
pub(crate) mod sitting;
mod sitting_map;

/// What the bridge last showed of each panel, so a refresh redraws a panel
/// only when it changed.
#[derive(Default)]
struct Shownd {
    path: Option<Panel>,
    shown: Option<Panel>,
    minted: Option<Panel>,
    refused: Option<Panel>,
}

/// What the open save dialog writes: the whole file, or one kit card's notes (S6-6).
#[derive(Clone, Copy, PartialEq, Eq)]
enum SaveTarget {
    Whole,
    Kit(usize),
    /// "Print kit notes": the imported `core`'s `holders` text (DS-18).
    Holders,
    /// OP-REG's "Save the registration file…" for refuge `k`.
    Registration(usize),
    /// K1's "Print wallet restore page" for the A10 kit at this row.
    RestorePage(usize),
}

impl Ctl {
    /// The work was replaced or its screen left: a chooser still open answers nothing.
    pub(crate) fn drop_chooser_answers(&mut self) {
        self.sit.drop_chooser_answers();
        self.save.kits.drop_chooser_answers();
        self.follow_wallet();
    }

    /// Another wallet is open than the pages showed: what they kept of the one before goes (its
    /// registration code, its restore page, the place in its seeds' screens, its sitting), and a
    /// Mint that still runs for it stops.
    fn follow_wallet(&mut self) {
        if *self.model.wallet() == self.wallet {
            return;
        }
        self.wallet = self.model.wallet().clone();
        self.walk_ui = create::walk_ui::WalkUi::new();
        self.walk_qr = None;
        self.k1_view = None;
        self.k1_note.clear();
        self.kit_notes_saved = false;
        self.sit.next_wallet();
        self.mint_stopped |= self.node.with(|n, _| n.stop_mint());
    }
}

pub(crate) struct Ctl {
    pub(crate) model: CreateModel,
    /// The wallet the pages show ([`Ctl::follow_wallet`]).
    wallet: refugium_node::identity::Identity,
    /// A Mint was stopped: the node's listeners are told at the next [`refresh`], and its working
    /// line goes.
    mint_stopped: bool,
    /// The latest Mint's working line.
    mint_line: worker::Hidden,
    pub(crate) node: NodeHandle,
    pub(crate) api: Arc<dyn CreateApi>,
    clock: Arc<dyn Clock>,
    pub(crate) home: PathBuf,
    save_open: bool,
    save_target: SaveTarget,
    /// K1: the line after a printed page that did not open.
    k1_note: String,
    /// K1: the Show view while it is open.
    k1_view: Option<create::k1::ShowView>,
    /// OP-REG's QR: the registration file's text, or the line that says why there is none.
    walk_qr: Option<Result<String, String>>,
    ask_replace: bool,
    /// The path the replace question named: "Replace" writes only it.
    asked: Option<String>,
    /// The card (set id, count of Mints) whose finish run has started by itself in this window.
    pub(crate) finish_started: Option<(String, u64)>,
    /// Test seam: while set, the finish run does not start by itself.
    finish_held: bool,
    save_message: String,
    pub(crate) close_asking: bool,
    /// The close question in its saved form (T28S): "Close" and "Go back".
    pub(crate) close_saved: bool,
    /// The save and load state (the open file, the dialogs, the autosave).
    pub(crate) save: SaveState,
    /// Path line calls started and not yet ended.
    paths_running: u32,
    mint_tx: Sender<MintDone>,
    mint_rx: Receiver<MintDone>,
    path_tx: Sender<PathDone>,
    path_rx: Receiver<PathDone>,
    walk_addr_tx: Sender<create::walk_address::WalkAddressDone>,
    walk_addr_rx: Receiver<create::walk_address::WalkAddressDone>,
    walk_addr_running: bool,
    extra_choices: Rc<VecModel<CrExtra>>,
    start_refuges: Rc<VecModel<CrStartRefuge>>,
    rows: Rc<VecModel<CrRow>>,
    people: Rc<VecModel<CrPerson>>,
    bands: Rc<VecModel<CrBand>>,
    seats: Rc<VecModel<CrSeat>>,
    seed_blocks: Rc<VecModel<CrSeedBlock>>,
    drawn: Shownd,
    /// W2 phase A: "The sitting" section's controller state.
    sit: sitting::SittingUi,
    /// The Open walk's page state: where the holder is inside one seed's screens.
    walk_ui: create::walk_ui::WalkUi,
    /// "Print kit notes" saved the text file: the line that says printing is the holder's to do.
    kit_notes_saved: bool,
    kit_reader: crate::kit_readback::ReadbackHandle,
    public_kit_id: Option<String>,
    public_kit: Option<create::public_kit::PublicKit>,
}

pub(crate) type Shared = Rc<RefCell<Ctl>>;

/// The round's Create, as [`install`] leaves it (D24-E35 items 5 and 6).
#[derive(Clone)]
pub struct CreateHandle {
    ctl: Shared,
}

impl CreateHandle {
    /// The `CreateApi` the round's path calls and Mints go through: tests
    /// give a scripted `CreateApi`; the app keeps `RealApi`.
    pub fn set_api(&self, api: Arc<dyn CreateApi>) {
        self.ctl.borrow_mut().api = api;
    }

    /// The wall clock Create's dates are judged against and Mint reads:
    /// tests give a clock they move; the app keeps `SystemClock`.
    pub fn set_clock(&self, clock: Arc<dyn Clock>) {
        self.ctl.borrow_mut().clock = clock;
    }

    /// Hold (or release) the finish run's start by itself: tests script the fake Core after the
    /// import made the card and before the run asks it.
    pub fn hold_finish(&self, app: &AppWindow, held: bool) {
        self.ctl.borrow_mut().finish_held = held;
        refresh(app, &self.ctl);
    }

    /// The home directory the choosers and save dialogs start from: tests give a temp
    /// one; the app keeps the holder's.
    pub fn set_home(&self, home: PathBuf) {
        self.ctl.borrow_mut().home = home;
    }

    /// The file system, clock, random source and key-derivation parameters
    /// the save and open dialogs and the autosave use: tests give their own;
    /// the app keeps `SaveServices::production()`.
    pub fn set_services(&self, services: refugium_view::saveload::file::SaveServices) {
        self.ctl.borrow().save.set_services(services);
    }

    /// Give the save bridge Restore's model, so Restore saves into the same
    /// open file (SL-10); [`install_round`](crate::shell::install_round) calls it.
    pub fn attach_restore(&self, app: &AppWindow, restore: &crate::restore_round::RestoreHandle) {
        crate::save_load::attach_restore(app, &self.ctl, restore);
    }

    /// The OS pickers "Choose the sitting folder…" and "Read a hand-back from another
    /// file…" open: tests give a stub; the app keeps `SystemPicker`.
    pub fn set_picker(&self, picker: Rc<dyn Picker>) {
        self.ctl.borrow_mut().sit.set_picker(picker);
    }

    /// The environment the terminal that runs `mr-sitting` is started from: tests
    /// give a snapshot; the app keeps the process's.
    pub fn set_env(&self, env: EnvSnapshot) {
        self.ctl.borrow_mut().sit.set_env(env);
    }

    /// W2-V-07 for a Receive read of `card`: the warnings of the open file's saved minted
    /// items that hold the same card, then those of the card Create shows Minted in this
    /// window when no saved item gave the same line (§W2-10 "Receive"). Display only.
    pub fn receive_warnings(&self, card: &[String]) -> Vec<String> {
        self.ctl.try_borrow().map_or_else(
            |_| Vec::new(),
            |c| {
                let mut out = c.save.receive_warnings(card);
                for w in c.model.receive_warnings_for(card) {
                    if !out.contains(&w) {
                        out.push(w);
                    }
                }
                out
            },
        )
    }

    /// What limits Receive of `card` at refuge `refuge` (spec 3.3.8, D8, D9): the walk of the
    /// card this window holds, else that of a saved item of the open file with the same card;
    /// `None` once the walk lifts the limit or for a card no walk limits. Fails closed (the
    /// first address only) when the walk that holds the card cannot be read or is busy.
    pub fn receive_limit(
        &self,
        card: &[String],
        refuge: usize,
        epoch: u64,
    ) -> Option<refugium_view::create::walk::ReceiveNote> {
        let Ok(c) = self.ctl.try_borrow() else {
            return Some(refugium_view::create::walk::ReceiveNote::closed());
        };
        // The live walk is the newest record of its card: it decides, lifted or not.
        if c.model.holds_card(card) {
            return c.model.receive_limit_for(card, refuge, epoch);
        }
        c.save.receive_limit(card, refuge, epoch)
    }

    /// What holds Receive of `card` off (flag true, E18) or only shows E17's line (flag false):
    /// the card this window holds, else a saved item of the open file with the same card.
    pub fn receive_gate(&self, card: &[String]) -> Option<(bool, String)> {
        self.kit_gate(card)
            .map(crate::balance_round::KitGate::requirement)
    }

    pub(crate) fn kit_gate(&self, card: &[String]) -> Option<crate::balance_round::KitGate> {
        use crate::balance_round::KitGate;
        let Ok(c) = self.ctl.try_borrow() else {
            return Some(KitGate::Blocked {
                line: refugium_view::create::k2::E18_LINE.to_owned(),
                offers_kits: false,
            });
        };
        if c.model.holds_card(card) {
            return c
                .model
                .receive_gate_for(card)
                .map(|g| KitGate::from_requirement(g, true));
        }
        c.save
            .receive_gate(card)
            .map(|g| KitGate::from_requirement(g, false))
    }

    /// Run `f` on the model, then redraw: the model seam of the rows of the sitting
    /// section, which set the draft up the way a holder would through steps 1 to 4.
    pub fn with_model<R>(&self, app: &AppWindow, f: impl FnOnce(&mut CreateModel) -> R) -> R {
        let r = f(&mut self.ctl.borrow_mut().model);
        refresh(app, &self.ctl);
        r
    }

    /// Show a recipient kit reconstructed from the open wallet's original Mint notes.
    pub fn open_saved_public_kit(&self, app: &AppWindow, kit: &create::public_kit::PublicKit) {
        let mut ctl = self.ctl.borrow_mut();
        let token: String = kit
            .title
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let file = format!("public-kit-{token}.txt");
        public_kit::show(app, &mut ctl, kit.clone(), file, None);
    }
    /// The route changed: the header's save line reads the new screen's work.
    pub fn route_changed(&self, app: &AppWindow) {
        if app.global::<CreateBridge>().get_public_kit_open() {
            public_kit::close(app, &mut self.ctl.borrow_mut());
        }
        crate::save_load::after_refresh(app, &self.ctl);
        crate::kits_round::route_changed(app, &self.ctl);
    }
}

/// A square of a page (kits spec 8.1) is drawn as the public kit's are.
pub(crate) fn qr_svg(value: &str) -> Option<String> {
    public_kit::qr_svg(value)
}

/// The home directory the save dialog starts in.
fn home_dir() -> PathBuf {
    std::env::home_dir().unwrap_or_default()
}

/// Install the round's Create on the window, over the session's node.
/// Makes no call.
pub fn install(app: &AppWindow, node: NodeHandle) -> CreateHandle {
    let (mint_tx, mint_rx) = channel();
    let (path_tx, path_rx) = channel();
    let (walk_addr_tx, walk_addr_rx) = channel();
    let extra_choices = Rc::new(VecModel::default());
    let start_refuges = Rc::new(VecModel::default());
    let rows = Rc::new(VecModel::default());
    let people = Rc::new(VecModel::default());
    let bands = Rc::new(VecModel::default());
    let seats = Rc::new(VecModel::default());
    let seed_blocks = Rc::new(VecModel::default());
    let model = CreateModel::new();
    let ctl: Shared = Rc::new(RefCell::new(Ctl {
        wallet: model.wallet().clone(),
        mint_stopped: false,
        mint_line: worker::Hidden::default(),
        model,
        node: node.clone(),
        api: Arc::new(RealApi),
        clock: Arc::new(SystemClock),
        home: home_dir(),
        save_open: false,
        save_target: SaveTarget::Whole,
        k1_note: String::new(),
        k1_view: None,
        walk_qr: None,
        finish_started: None,
        finish_held: false,
        ask_replace: false,
        asked: None,
        save_message: String::new(),
        close_asking: false,
        close_saved: false,
        save: SaveState::new(),
        paths_running: 0,
        mint_tx,
        mint_rx,
        path_tx,
        path_rx,
        walk_addr_tx,
        walk_addr_rx,
        walk_addr_running: false,
        extra_choices: extra_choices.clone(),
        start_refuges: start_refuges.clone(),
        rows: rows.clone(),
        people: people.clone(),
        bands: bands.clone(),
        seats: seats.clone(),
        seed_blocks: seed_blocks.clone(),
        drawn: Shownd::default(),
        sit: sitting::SittingUi::new(),
        walk_ui: create::walk_ui::WalkUi::new(),
        kit_notes_saved: false,
        kit_reader: crate::kit_readback::install(app),
        public_kit_id: None,
        public_kit: None,
    }));
    let b = app.global::<CreateBridge>();
    public_kit::install(app, &ctl);
    b.set_extra_choices(ModelRc::from(extra_choices));
    b.set_start_refuges(ModelRc::from(start_refuges));
    b.set_rows(ModelRc::from(rows));
    b.set_people(ModelRc::from(people));
    b.set_bands(ModelRc::from(bands));
    b.set_seats(ModelRc::from(seats));
    b.set_seed_blocks(ModelRc::from(seed_blocks));
    set_texts(&b);
    b.set_axis_above(create::menu::AXIS_ABOVE.into());
    b.set_axis_below(create::menu::AXIS_BELOW.into());
    b.set_w22_warning(create::menu::W22_WARNING.into());
    wire_plane(app, &ctl);
    wire_walk(app, &ctl);
    wire_print_kit_notes(app, &ctl);
    kits::wire(app, &ctl);
    sitting::wire(app, &ctl);
    phone::wire(app, &ctl);
    save_load::wire(app, &ctl);

    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_advanced(move |a| {
        if !editable(&c) {
            redraw(&w, &c);
            return;
        }
        let level = if a { Level::Advanced } else { Level::Guided };
        c.borrow_mut().model.set_level(level);
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_choose_preset(move |p| {
        if !editable(&c) {
            redraw(&w, &c);
            return;
        }
        // SH-1: a card adds (or, for an added preset, removes) a refuge and stays on Start;
        // a refused add (RF-S1) is the card's own disabled reason, shown on the card.
        let _ = if p.as_str() == create::menu::BMO_CARD {
            c.borrow_mut().model.start_build_my_own().map(|_| ())
        } else {
            c.borrow_mut().model.start_toggle_preset(&p)
        };
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_start_preset(move |p| {
        act(&w, &c, |model| {
            let _ = if p.as_str() == create::menu::BMO_CARD {
                model.start_build_my_own().map(|_| ())
            } else {
                model.start_toggle_preset(&p)
            };
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_toggle_extra_preset(move |_| redraw(&w, &c));
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_choose_slot(move |s| {
        if !editable(&c) {
            redraw(&w, &c);
            return;
        }
        let t = if s == SlotTable::Classic.name() {
            SlotTable::Classic
        } else {
            SlotTable::None
        };
        c.borrow_mut().model.choose_slot_table(t);
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_add_participant(move || {
        if !editable(&c) {
            redraw(&w, &c);
            return -1;
        }
        let id = c.borrow_mut().model.add_participant();
        redraw(&w, &c);
        i32::try_from(id.0).unwrap_or(i32::MAX)
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_remove_participant(move |id| {
        if !editable(&c) {
            redraw(&w, &c);
            return;
        }
        if let Some(id) = row_id(id) {
            c.borrow_mut().model.remove_participant(id);
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_tick_row_role(move |id, role, on| {
        if !editable(&c) {
            redraw(&w, &c);
            return;
        }
        if let (Some(id), Some(role)) = (row_id(id), role_at(role)) {
            c.borrow_mut().model.tick_row_role(id, role, on);
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_name(move |id, name| {
        if !editable(&c) {
            redraw(&w, &c);
            return;
        }
        if let Some(id) = row_id(id) {
            c.borrow_mut().model.set_name(id, &name);
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_toggle_row_letter(move |id, role, l| {
        if !editable(&c) {
            redraw(&w, &c);
            return;
        }
        if let (Some(id), Some(role), Some(l)) = (row_id(id), role_at(role), l.chars().next()) {
            c.borrow_mut().model.toggle_kit_letter(id, role, l);
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_heir_card(move |id, mode| {
        if !editable(&c) {
            redraw(&w, &c);
            return;
        }
        if let (Some(id), Some(mode)) = (row_id(id), heir_card(&mode)) {
            c.borrow_mut().model.set_heir_card(id, mode);
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_add_person(move || {
        if !editable(&c) {
            redraw(&w, &c);
            return -1;
        }
        let id = c.borrow_mut().model.add_person();
        redraw(&w, &c);
        i32::try_from(id.0).unwrap_or(i32::MAX)
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_remove_person(move |id| {
        if !editable(&c) {
            redraw(&w, &c);
            return;
        }
        if let Some(id) = row_id(id) {
            c.borrow_mut().model.remove_person(id);
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_tick_role(move |id, role, on| {
        if !editable(&c) {
            redraw(&w, &c);
            return;
        }
        if let (Some(id), Some(role)) = (row_id(id), role_at(role)) {
            c.borrow_mut().model.tick_role(id, role, on);
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_person_name(move |id, name| {
        if !editable(&c) {
            redraw(&w, &c);
            return;
        }
        if let Some(id) = row_id(id) {
            c.borrow_mut().model.set_person_name(id, &name);
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_person_heir_card(move |id, mode| {
        if !editable(&c) {
            redraw(&w, &c);
            return;
        }
        if let (Some(id), Some(mode)) = (row_id(id), heir_card(&mode)) {
            c.borrow_mut().model.set_person_heir_card(id, mode);
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_choose_seed(move |seat, letter| {
        if !editable(&c) {
            redraw(&w, &c);
            return;
        }
        if let (Ok(seat), Some(l)) = (usize::try_from(seat), letter.chars().next()) {
            c.borrow_mut().model.choose_seat_seed(seat, l);
        }
        redraw(&w, &c);
    });
    // A disclosure is not one of steps 1 to 3's inputs (R-2): it stays
    // enabled while a Mint runs and makes no call.
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_toggle_details(move |key| {
        if let Some(d) = disclosure(&key) {
            c.borrow_mut().model.toggle_details(d);
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_toggle_kit_notes(move |card| {
        if let Ok(card) = usize::try_from(card) {
            c.borrow_mut().model.toggle_kit_notes(card);
        }
        redraw(&w, &c);
    });
    let w = app.as_weak();
    b.on_copy_summary(move || {
        // As "Copy all" does (P-18d).
        if let Some(app) = w.upgrade() {
            let text = app.global::<CreateBridge>().get_summary_copy();
            app.global::<RoundBridge>().invoke_copy(text);
        }
    });
    let w = app.as_weak();
    b.on_copy_glance(move || {
        // As "Copy all" does (R-8).
        if let Some(app) = w.upgrade() {
            let text = app.global::<CreateBridge>().get_glance_copy();
            app.global::<RoundBridge>().invoke_copy(text);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_sibling(move |t| {
        if !editable(&c) {
            redraw(&w, &c);
            return;
        }
        c.borrow_mut().model.set_sibling_tick(t);
        sitting::watch_again(&c);
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_edit_key(move |seat, text| {
        if !editable(&c) {
            redraw(&w, &c);
            return;
        }
        if let Ok(seat) = usize::try_from(seat) {
            c.borrow_mut().model.edit_key(seat, &text);
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_open_step(move |n| {
        let Some(app) = w.upgrade() else {
            return false;
        };
        let n = u8::try_from(n).unwrap_or(0);
        let ok = {
            let mut ctl = c.borrow_mut();
            let ctl = &mut *ctl;
            let from = ctl.model.current_step();
            let ok = ctl.model.open_step(n);
            if ok && n != from {
                ctl.sit.drop_chooser_answers();
            }
            // Leaving a page that shows the note is its answer "keep".
            if ok && n != from && (from == 1 || from == ctl.model.seat_step()) {
                let d = ctl.node.with_ref(create::cards::dating);
                ctl.model.answer_start_date(d, false);
            }
            ok
        };
        if ok && n == c.borrow().model.seat_step() {
            start_path_call(&app, &c);
        }
        refresh(&app, &c);
        ok
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_mint(move || {
        if let Some(app) = w.upgrade() {
            start_mint(&app, &c, None);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_open_refugium(move || {
        if let Some(app) = w.upgrade() {
            open_refugium(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_toggle_consent(move |label| {
        let Some(app) = w.upgrade() else { return };
        // The tick passes its label: mr's flag, or for `hot_cold_seed` the
        // sentence naming the seeds (S4-8).
        let offered = {
            let ctl = c.borrow();
            ctl.node
                .with_ref(|n| ctl.model.consent_offers(n))
                .into_iter()
                .find(|o| o.label == label.as_str())
                .map(|o| o.consent)
        };
        let Some(consent) = offered.or_else(|| Consent::from_flag(&label)) else {
            return;
        };
        if c.borrow().model.consent_ticked(consent) {
            c.borrow_mut().model.untick_consent(consent);
            refresh(&app, &c);
        } else {
            start_mint(&app, &c, Some(consent));
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_job_ended(move || {
        if let Some(app) = w.upgrade() {
            mint_ended(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_path_ended(move || {
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            while let Ok(done) = ctl.path_rx.try_recv() {
                ctl.model.finish_path_call(done);
                ctl.paths_running = ctl.paths_running.saturating_sub(1);
            }
            while let Ok(done) = ctl.sit.anchor_rx.try_recv() {
                ctl.model.finish_anchor_call(done);
                ctl.sit.anchor_running = false;
            }
        }
        redraw(&w, &c);
    });

    // The save dialog (PMD-4; STOP 7's texts).
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_open_save(move || {
        let Some(app) = w.upgrade() else { return };
        {
            let mut ctl = c.borrow_mut();
            if ctl.model.save_text().is_none() || !ctl.model.save_gate().enabled {
                return;
            }
            let Some(path) = ctl.model.save_dialog_path(&ctl.home) else {
                return;
            };
            ctl.save_open = true;
            ctl.save_target = SaveTarget::Whole;
            ctl.ask_replace = false;
            ctl.save_message.clear();
            app.global::<CreateBridge>()
                .set_save_path(path.display().to_string().into());
        }
        refresh(&app, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_open_kit_save(move |card| {
        let Some(app) = w.upgrade() else { return };
        {
            let mut ctl = c.borrow_mut();
            let Ok(card) = usize::try_from(card) else {
                return;
            };
            if ctl.model.kit_save_text(card).is_none() || !ctl.model.kit_save_gate().enabled {
                return;
            }
            let Some(path) = ctl.model.kit_save_dialog_path(&ctl.home, card) else {
                return;
            };
            ctl.save_open = true;
            ctl.save_target = SaveTarget::Kit(card);
            ctl.ask_replace = false;
            ctl.save_message.clear();
            app.global::<CreateBridge>()
                .set_save_path(path.display().to_string().into());
        }
        refresh(&app, &c);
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
            let mut ctl = c.borrow_mut();
            if ctl.ask_replace {
                // "Go back" from the replace question writes nothing and
                // returns to the dialog.
                ctl.ask_replace = false;
            } else {
                ctl.save_open = false;
            }
            ctl.save_message.clear();
        }
        redraw(&w, &c);
    });

    // The close question (§8.3 Minted).
    let (c, w) = (ctl.clone(), app.as_weak());
    app.window()
        .on_close_requested(move || save_load::close_requested(&w, &c));
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_close_now(move || {
        if let Some(app) = w.upgrade() {
            save_load::close_now(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_close_back(move || {
        save_load::close_back(&c);
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_close_save(move || {
        if let Some(app) = w.upgrade() {
            save_load::close_save(&app, &c);
        }
    });

    // A change of the node (a Connect or another job) redraws the gates,
    // and makes step 3's path line call once the node is Synced while step
    // 3 is shown with no result (whole-diff r1 I-3; §8.3 Gating).
    let (c, w) = (ctl.clone(), app.as_weak());
    node.on_change(Rc::new(move || {
        let Some(app) = w.upgrade() else { return };
        let due = {
            let ctl = c.borrow();
            ctl.paths_running == 0 && ctl.node.with_ref(|n| ctl.model.path_call_due(n).is_some())
        };
        if due {
            start_path_call(&app, &c);
        }
        refresh(&app, &c);
    }));
    refresh(app, &ctl);
    CreateHandle { ctl }
}

/// Whether steps 1 to 3's inputs may be edited now (D23-3 STOP 8: not
/// while a Mint runs).
fn editable(c: &Shared) -> bool {
    let ctl = c.borrow();
    // The focus's lock first (FH-22, FH-23): a locked step changes nothing, a stray press included.
    let step = ctl.model.current_step();
    matches!(
        ctl.save.step_access(&ctl.model, step),
        StepAccess::On | StepAccess::Refuges
    ) && ctl.node.with_ref(|n| ctl.model.inputs_gate(n).enabled)
}

/// The disclosure of a `toggle-details` key: "step1", "step3", "result",
/// "minted", "refused", "checklist" or "other".
fn disclosure(key: &str) -> Option<Disclosure> {
    Some(match key {
        "step1" => Disclosure::Step1,
        "step3" => Disclosure::Step3,
        "result" => Disclosure::Step4Result,
        "minted" => Disclosure::Minted,
        "refused" => Disclosure::Refused,
        "checklist" => Disclosure::Checklist,
        "other" => Disclosure::OtherLines,
        _ => return None,
    })
}

fn row_id(id: i32) -> Option<RowId> {
    u32::try_from(id).ok().map(RowId)
}

fn heir_card(mode: &str) -> Option<HeirCard> {
    match mode {
        "sealed" => Some(HeirCard::Sealed),
        "open" => Some(HeirCard::Open),
        m => m
            .strip_prefix("executor:")
            .and_then(|id| id.parse::<i32>().ok())
            .map(|id| HeirCard::Executor(row_id(id))),
    }
}

fn redraw(w: &slint::Weak<AppWindow>, c: &Shared) {
    if let Some(app) = w.upgrade() {
        refresh(&app, c);
    }
}

/// The Open walk's page (spec 3.3.2 to 3.3.7): shown at step 6 once a result is imported.
fn draw_walk(
    b: &crate::ui::CreateBridge<'_>,
    m: &CreateModel,
    ui: &create::walk_ui::WalkUi,
    connected: bool,
    kit_notes_saved: bool,
    qr: Option<&Result<String, String>>,
) {
    let Some(walk) = m.walk().filter(|w| !w.is_left()) else {
        b.set_walk_open(false);
        b.set_walk_banner(SharedString::new());
        return;
    };
    // Spec 3.3.1: OP-OK or OP-SKIP, the model's own text, at the top of the walk.
    b.set_walk_banner(m.import_banner().unwrap_or_default().into());
    b.set_walk_kit_line(m.kit_page_line().unwrap_or_default().into());
    let mut walk = walk.clone();
    walk.set_connected(connected);
    walk.set_receive_gated(m.e18_holds());
    let v = ui.view(&walk, &m.walk_phone_accounts());
    let strs = |v: &[String]| -> ModelRc<SharedString> {
        ModelRc::new(VecModel::from(
            v.iter()
                .map(|s| s.as_str().into())
                .collect::<Vec<SharedString>>(),
        ))
    };
    b.set_walk_open(true);
    let (image, note) = match qr {
        Some(Ok(text)) => {
            let image = public_kit::qr_image(text);
            let note = if image.size().width == 0 {
                create::texts::REGISTRATION_QR_TOO_LONG.to_owned()
            } else {
                String::new()
            };
            (image, note)
        }
        Some(Err(line)) => (slint::Image::default(), line.clone()),
        None => (slint::Image::default(), String::new()),
    };
    b.set_walk_qr(image);
    b.set_walk_qr_note(note.into());
    b.set_print_kit_notes_reason(m.print_kit_notes_reason().unwrap_or_default().into());
    b.set_print_kit_notes_label(
        if kit_notes_saved {
            "Print kit notes again"
        } else {
            "Print kit notes"
        }
        .into(),
    );
    b.set_print_kit_notes_note(
        if kit_notes_saved {
            create::texts::PRINT_REASON
        } else {
            ""
        }
        .into(),
    );
    b.set_walk_title(v.title.into());
    b.set_walk_text(v.text.into());
    b.set_walk_more(v.more.into());
    b.set_walk_command(v.command.into());
    b.set_walk_buttons(strs(&v.buttons));
    b.set_walk_rows(ModelRc::new(VecModel::from(
        v.rows
            .iter()
            .map(|r| CrWalkRow {
                text: r.text.as_str().into(),
                buttons: strs(&r.buttons),
            })
            .collect::<Vec<_>>(),
    )));
}

/// "Print kit notes" (DS-18, ruling 12-09): printing is not part of this version, so the button
/// opens the save dialog for the imported `core`'s `holders` text.
fn wire_print_kit_notes(app: &AppWindow, ctl: &Shared) {
    let (c, w) = (ctl.clone(), app.as_weak());
    app.global::<CreateBridge>().on_print_kit_notes(move || {
        let Some(app) = w.upgrade() else { return };
        {
            let mut ctl = c.borrow_mut();
            if ctl.model.print_kit_notes_reason().is_some() {
                return;
            }
            let path = ctl.home.join(ctl.model.print_kit_notes_name());
            ctl.save_open = true;
            ctl.save_target = SaveTarget::Holders;
            ctl.ask_replace = false;
            ctl.save_message.clear();
            app.global::<CreateBridge>()
                .set_save_path(path.display().to_string().into());
        }
        refresh(&app, &c);
    });
}

/// The Open walk's buttons: the press goes to `WalkUi::press` (the phone wallet's rows come from
/// the card, RW-2 gap 2c); "Connect" runs the existing node-connect path (gap 2b); the walk's
/// record is kept with the wallet by the autosave, which sees every changed answer (gap 2e).
fn wire_walk(app: &AppWindow, ctl: &Shared) {
    let w = app.as_weak();
    app.global::<CreateBridge>().on_copy_walk_command(move || {
        if let Some(app) = w.upgrade() {
            let text = app.global::<CreateBridge>().get_walk_command();
            app.global::<RoundBridge>().invoke_copy(text);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    app.global::<CreateBridge>()
        .on_walk_press(move |row, button| {
            let action = {
                let mut guard = c.borrow_mut();
                let ctl = &mut *guard;
                ctl.walk_qr = None;
                let connected = ctl.node.with_ref(|n| n.connected_to().is_some());
                let accounts = ctl.model.walk_phone_accounts();
                match (ctl.model.walk_mut(), usize::try_from(button)) {
                    (Some(walk), Ok(button)) => {
                        walk.set_connected(connected);
                        ctl.walk_ui
                            .press(walk, &accounts, usize::try_from(row).ok(), button)
                    }
                    _ => None,
                }
            };
            match (action, w.upgrade()) {
                (Some(create::walk_ui::WalkAction::Connect), Some(app)) => {
                    app.global::<crate::ui::NodeBridge>().invoke_connect();
                }
                (Some(create::walk_ui::WalkAction::SaveRegistration(k)), Some(app)) => {
                    let mut ctl = c.borrow_mut();
                    if let Some(path) = ctl.model.walk_registration_dialog_path(&ctl.home, k) {
                        ctl.save_open = true;
                        ctl.save_target = SaveTarget::Registration(k);
                        ctl.ask_replace = false;
                        ctl.save_message.clear();
                        app.global::<CreateBridge>()
                            .set_save_path(path.display().to_string().into());
                    }
                }
                (Some(create::walk_ui::WalkAction::RegistrationQr(k)), Some(_)) => {
                    let mut ctl = c.borrow_mut();
                    ctl.walk_qr = Some(match ctl.model.walk_registration_file(k) {
                        Ok(f) => String::from_utf8(f.bytes).map_err(|e| e.to_string()),
                        Err(t) if t.is_empty() => {
                            Err(create::texts::REGISTRATION_QR_NONE.to_owned())
                        }
                        Err(t) => Err(t),
                    });
                }
                _ => {}
            }
            redraw(&w, &c);
        });
    let (c, w) = (ctl.clone(), app.as_weak());
    app.global::<CreateBridge>().on_first_ended(move || {
        let node = {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            ctl.walk_addr_running = false;
            while let Ok(done) = ctl.walk_addr_rx.try_recv() {
                ctl.node.with(|n, _| ctl.model.finish_walk_address(n, done));
            }
            ctl.node.clone()
        };
        node.changed();
        redraw(&w, &c);
    });
}

/// OP-ADDR's address (RW-2 gap 2a): while the holder stands on a refuge's OP-ADDR screen with
/// mr-gui connected, the first address is read through the node and epoch path, once.
fn maybe_start_walk_address(app: &AppWindow, c: &Shared) {
    let begun = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        if ctl.walk_addr_running {
            return;
        }
        let connected = ctl.node.with_ref(|n| n.connected_to().is_some());
        let Some(k) = ctl.model.walk().and_then(|w| ctl.walk_ui.address_wanted(w)) else {
            return;
        };
        if let Some(w) = ctl.model.walk_mut() {
            w.set_connected(connected);
        }
        let model = &mut ctl.model;
        ctl.node.with(|n, _| model.begin_walk_address(n, k))
    };
    let Some(call) = begun else { return };
    let (node, clock, tx, api, export) = {
        let mut ctl = c.borrow_mut();
        ctl.walk_addr_running = true;
        (
            ctl.node.clone(),
            ctl.clock.clone(),
            ctl.walk_addr_tx.clone(),
            crate::balance_round::api_in_use(),
            crate::restore_round::api_in_use(),
        )
    };
    let mut core = node.with(|_, make| make(call.values()));
    let slot = Arc::new(Mutex::new(Some(call)));
    let theirs = slot.clone();
    let started = worker::mr_call(
        app,
        move || {
            let call = theirs.lock().ok()?.take()?;
            Some(create::walk_address::run_walk_address(
                call,
                core.as_mut(),
                clock.as_ref(),
                api.as_ref(),
                export.as_ref(),
            ))
        },
        move |app: &AppWindow, done: Option<create::walk_address::WalkAddressDone>| {
            if let Some(done) = done {
                let _ = tx.send(done);
            }
            app.global::<CreateBridge>().invoke_first_ended();
        },
    );
    if let Err(e) = started {
        diag!("Walk address not started: {e:?}");
        c.borrow_mut().walk_addr_running = false;
        let left = slot.lock().ok().and_then(|mut s| s.take());
        if let Some(call) = left {
            node.with(|n, _| call.abandon(n));
        }
    }
    node.changed();
}

/// After an Open (save/load SL-5): the path line call the loaded inputs need.
pub(crate) fn start_due_path_call(app: &AppWindow, c: &Shared) {
    let due = {
        let ctl = c.borrow();
        ctl.paths_running == 0 && ctl.node.with_ref(|n| ctl.model.path_call_due(n).is_some())
    };
    if due {
        start_path_call(app, c);
    }
}

/// Step 3's path line call, when the seat step (3, or 4 for Build my own) opens or the node becomes Synced
/// while it is shown (no Core call).
fn start_path_call(app: &AppWindow, c: &Shared) {
    let (call, api, tx) = {
        let ctl = c.borrow();
        let call = ctl.node.with_ref(|n| ctl.model.path_call(n));
        (call, ctl.api.clone(), ctl.path_tx.clone())
    };
    let Some(call) = call else { return };
    c.borrow_mut().paths_running += 1;
    let started = worker::mr_call(
        app,
        move || create::run_path_call(call, api.as_ref()),
        move |app: &AppWindow, done| {
            let _ = tx.send(done);
            app.global::<CreateBridge>().invoke_path_ended();
        },
    );
    if let Err(e) = started {
        diag!("path line call not started: {e:?}");
        let mut ctl = c.borrow_mut();
        ctl.paths_running = ctl.paths_running.saturating_sub(1);
    }
}

/// Start a Mint job: Mint pressed, or a consent ticked (§8.3 [D24-E1]).
fn start_mint(app: &AppWindow, c: &Shared, consent: Option<Consent>) {
    let begun = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let model = &mut ctl.model;
        model.set_now(ctl.clock.now());
        ctl.node.with(|n, _| match consent {
            Some(k) => model.begin_consent(k, n),
            None => model.begin_mint(n).map(Some),
        })
    };
    let call = match begun {
        Ok(Some(call)) => call,
        // STOP 2 (A′): a re-tick of the kept card's consent runs no job.
        Ok(None) => {
            refresh(app, c);
            return;
        }
        Err(g) => {
            diag!("Mint not started: {:?}", g.reason);
            refresh(app, c);
            return;
        }
    };
    let (node, api, clock, tx) = {
        let ctl = c.borrow();
        (
            ctl.node.clone(),
            ctl.api.clone(),
            ctl.clock.clone(),
            ctl.mint_tx.clone(),
        )
    };
    let mut core = node.with(|_, make| make(call.values()));
    // The worker takes the call out; if its thread cannot start, the call is
    // still here and gives the lock back.
    let slot = Arc::new(Mutex::new(Some(call)));
    let theirs = slot.clone();
    let line = worker::Hidden::default();
    c.borrow_mut().mint_line = line.clone();
    let started = worker::mr_call_shown(
        app,
        line,
        move || {
            let call = theirs.lock().ok()?.take()?;
            Some(create::run_mint(
                call,
                core.as_mut(),
                clock.as_ref(),
                api.as_ref(),
            ))
        },
        move |app: &AppWindow, done: Option<MintDone>| {
            if let Some(done) = done {
                let _ = tx.send(done);
            }
            app.global::<CreateBridge>().invoke_job_ended();
        },
    );
    if let Err(e) = started {
        diag!("Mint not started: {e:?}");
        let left: Option<MintCall> = slot.lock().ok().and_then(|mut s| s.take());
        if let Some(call) = left {
            node.with(|n, _| call.abandon(n));
        }
    }
    node.changed();
}

/// A Mint job's result arrived.
fn mint_ended(app: &AppWindow, c: &Shared) {
    let (node, restore, landed) = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let model = &mut ctl.model;
        let mut landed = false;
        while let Ok(done) = ctl.mint_rx.try_recv() {
            landed |= ctl.node.with(|n, _| model.apply_mint(n, done));
        }
        (ctl.node.clone(), ctl.save.restore_handle(), landed)
    };
    // A new Mint replaces what Create's finish gave Restore (SP-4 item 3). First: the calls
    // below may start this Mint's own finish, which must stay.
    if let (true, Some(r)) = (landed, restore) {
        r.release_finish(app);
    }
    node.changed();
    refresh(app, c);
}

/// T-EN-01 (C9-8 item 4), enabled exactly while the ready note shows: the dashboard opens and
/// starts a Recheck balance read there (SP-4 item 1).
fn open_refugium(app: &AppWindow, c: &Shared) {
    let ready = {
        let ctl = c.borrow();
        ctl.node
            .with_ref(|n| ctl.model.ready_note().is_some() && ctl.model.finish_gate(n).enabled)
    };
    if !ready {
        diag!("Open your Refugium: not enabled");
        return;
    }
    app.global::<crate::ui::BalanceBridge>().invoke_opened();
    app.global::<crate::ui::ShellBridge>()
        .invoke_navigate(crate::ui::Route::Dashboard);
}

/// Create's finish run (SP-4 item 3, text (1'), C9-8 item 2): Restore gets the Minted card, its
/// digest, the plates `api::record_plates` makes of the Mint's keys and the Mint's seat checks,
/// then checks and, only when step 5 is Checked, watches. It starts by itself once per card in
/// this window, at the first moment step 9 is done and the finish's conditions hold; after that
/// only the run's own actions start it again.
fn maybe_start_finish(app: &AppWindow, c: &Shared) {
    if c.borrow().finish_held {
        return;
    }
    let (due, source, restore, key) = {
        let ctl = c.borrow();
        let due = ctl.node.with_ref(|n| ctl.model.finish_due(n));
        let source = ctl.model.finish_source();
        let key = source
            .as_ref()
            .map(|s| (s.set_id.clone(), ctl.model.mints_minted()));
        (due, source, ctl.save.restore_handle(), key)
    };
    let (true, Some(source), Some(restore), Some(key)) = (due, source, restore, key) else {
        return;
    };
    {
        let mut ctl = c.borrow_mut();
        if ctl.finish_started.as_ref() == Some(&key) {
            return;
        }
        ctl.finish_started = Some(key);
    }
    restore.finish(app, refugium_view::create::finish::held_inputs(&source));
}

fn save(app: &AppWindow, c: &Shared, replace: bool) {
    let path = app.global::<CreateBridge>().get_save_path().to_string();
    {
        let mut ctl = c.borrow_mut();
        // "Replace" writes only the file the replace question named: a path
        // edited since is asked about again.
        let replace = replace && ctl.asked.as_deref() == Some(path.as_str());
        ctl.asked = None;
        // SL-6 "Exports and the open file": refused before the Replace question.
        let result = if let Some(t) = ctl.save.export_refused(Path::new(&path)) {
            SaveResult::Failed(t)
        } else {
            match ctl.save_target {
                SaveTarget::Whole => ctl.model.save(Path::new(&path), replace),
                SaveTarget::Kit(card) => ctl.model.save_kit(card, Path::new(&path), replace),
                SaveTarget::Holders => ctl.model.save_holders(Path::new(&path), replace),
                SaveTarget::Registration(k) => {
                    ctl.model
                        .save_walk_registration(k, Path::new(&path), replace)
                }
                SaveTarget::RestorePage(row) => {
                    let kit = ctl.model.kits_rows().get(row).map(|r| r.id.clone());
                    match kit {
                        Some(kit) => ctl.model.save_k1_page(
                            &kit,
                            Path::new(&path),
                            replace,
                            &public_kit::qr_svg,
                        ),
                        None => SaveResult::NothingToSave,
                    }
                }
            }
        };
        match result {
            SaveResult::Saved | SaveResult::NothingToSave => {
                if matches!(ctl.save_target, SaveTarget::Holders)
                    && matches!(result, SaveResult::Saved)
                {
                    ctl.kit_notes_saved = true;
                }
                ctl.save_open = false;
                ctl.ask_replace = false;
                ctl.save_message.clear();
                // K1: the saved page opens in the system's default browser, after the save.
                if matches!(ctl.save_target, SaveTarget::RestorePage(_))
                    && matches!(result, SaveResult::Saved)
                    && let Err(e) = ctl.sit.open_in_default_program(Path::new(&path))
                {
                    ctl.k1_note = format!(
                        "The page was saved to {path}; it did not open ({e}). Open it from your file manager."
                    );
                }
            }
            SaveResult::AskReplace => {
                ctl.ask_replace = true;
                ctl.asked = Some(path.clone());
                ctl.save_message.clear();
            }
            SaveResult::Failed(t) => {
                ctl.ask_replace = false;
                ctl.save_message = t;
            }
            SaveResult::Waits => {
                ctl.ask_replace = false;
                // Ratification batch item 34, STOP 2 ruling (Brian
                // 2026-10-21): Guided shows no tick, so its own text.
                ctl.save_message = if ctl.model.level() == Level::Guided {
                    create::SAVE_WAITS_CONSENT_GUIDED
                } else {
                    create::SAVE_WAITS_CONSENT
                }
                .to_owned();
            }
        }
    }
    refresh(app, c);
}

/// Lines joined with line breaks: one selectable block (D24-E30).
fn block<S: AsRef<str>>(lines: &[S]) -> SharedString {
    lines
        .iter()
        .map(AsRef::as_ref)
        .collect::<Vec<&str>>()
        .join("\n")
        .into()
}

/// mr's warning lines shown outside a "Show details" [D24-E35 (a)], each
/// with whether the tip note stands under it [D24-E35 (c)].
fn warning_rows(lines: &[WarningLine]) -> ModelRc<CrWarning> {
    let v: Vec<CrWarning> = lines
        .iter()
        .map(|w| CrWarning {
            text: w.text.as_str().into(),
            note: w.tip_note,
        })
        .collect();
    ModelRc::new(VecModel::from(v))
}

fn strings<S: AsRef<str>>(v: &[S]) -> ModelRc<SharedString> {
    let v: Vec<SharedString> = v.iter().map(|s| s.as_ref().into()).collect();
    ModelRc::new(VecModel::from(v))
}

/// The texts set once.
fn set_texts(b: &CreateBridge) {
    b.set_tip_note(create::TIP_NOTE.into());
    b.set_people_instruction(create::menu::BMO_PEOPLE_INSTRUCTION.into());
    b.set_a4_more_options(create::A4_MORE_OPTIONS.into());
    b.set_a4_words_qr_label(create::A4_WORDS_QR_LABEL.into());
    b.set_a4_words_qr_more(create::A4_WORDS_QR_MORE.into());
    b.set_a4_passphrase_more(create::A4_PASSPHRASE_MORE.into());
    b.set_roles_label(create::menu::ROLES_LABEL.into());
    b.set_add_person_label(create::menu::ADD_PERSON.into());
    b.set_key_record_text(
        create::KEY_RECORD_TEXT
            .replace("signet", refugium_node::node::Network::session().chain())
            .into(),
    );
    b.set_other_cards_title(create::OTHER_CARDS_TITLE.into());
    b.set_other_cards_text(create::OTHER_CARDS_TEXT.into());
    b.set_manual_reason(create::MANUAL_REASON.into());
    b.set_sibling_label(create::SIBLING_TICK.into());
    b.set_letter_help(create::LETTER_HELP.into());
    b.set_letter_table(strings(&create::letter_table()));
    b.set_keep_copy_text(create::KEEP_COPY_TEXT.into());
    b.set_print_label(create::PRINT_LABEL.into());
    b.set_print_reason(create::PRINT_REASON.into());
    b.set_refused_heading(create::REFUSED_HEADING.into());
    b.set_checklist_sentence(create::CHECKLIST_SENTENCE.into());
    b.set_mk_note(create::MK_ENCODE_NOTE.into());
    b.set_save_field_label(create::SAVE_FIELD_LABEL.into());
    b.set_close_question(create::CLOSE_QUESTION.into());
}

/// Set a panel property when its panel changed since it was last drawn.
fn draw_panel(
    cache: &mut Option<Panel>,
    panel: Option<&Panel>,
    ctx: LegendContext,
    set: impl FnOnce(PanelView),
) {
    if cache.as_ref() == panel {
        return;
    }
    *cache = panel.cloned();
    set(panel.map_or_else(PanelView::default, |p| panel_view(p, ctx)));
}

fn lead(s: Option<&Shown>) -> ModelRc<SharedString> {
    strings(s.map_or(&[][..], Shown::lead))
}

/// Sync a row model with `want`, setting only rows that changed (a field the
/// holder is typing in keeps its cursor).
fn sync<T: Clone + PartialEq + 'static>(m: &VecModel<T>, want: Vec<T>) {
    while m.row_count() > want.len() {
        m.remove(m.row_count() - 1);
    }
    for (i, w) in want.into_iter().enumerate() {
        if i < m.row_count() {
            if m.row_data(i).as_ref() != Some(&w) {
                m.set_row_data(i, w);
            }
        } else {
            m.push(w);
        }
    }
}

/// Drop `m`'s rows from the first whose id differs from `want`'s at that
/// index, so Slint draws them afresh. A field the holder typed in has lost
/// its `text:` binding to its row (the typing replaced it); kept in place
/// and given another row's data, it would go on showing the old row's text.
fn drop_moved<T: Clone + 'static>(m: &VecModel<T>, want: &[i32], id: impl Fn(&T) -> i32) {
    let first = (0..m.row_count()).find(|&i| m.row_data(i).map(|o| id(&o)) != want.get(i).copied());
    if let Some(i) = first {
        while m.row_count() > i {
            m.remove(m.row_count() - 1);
        }
    }
}

/// The role at an index of Creator, Co-signer, Heir, Executor.
fn role_at(i: i32) -> Option<Role> {
    usize::try_from(i)
        .ok()
        .and_then(|i| Role::ALL.get(i).copied())
}

/// Step 2's rows, synced in place: a row that keeps its id keeps its role,
/// letter and heir-card models, updated row by row, so the controls they
/// draw stay the same elements and keyboard focus stays on the one the
/// holder pressed (walk1 M-1). A fresh model in their place made Slint draw
/// the row's controls again and drop the focus to the window's start.
fn sync_rows(m: &VecModel<CrRow>, want: Vec<CrRow>) {
    drop_moved(m, &want.iter().map(|w| w.id).collect::<Vec<_>>(), |o| o.id);
    let want = want
        .into_iter()
        .enumerate()
        .map(|(i, mut w)| {
            if let Some(old) = m.row_data(i).filter(|o| o.id == w.id) {
                w.boxes = keep(&old.boxes, &w.boxes);
                w.modes = keep(&old.modes, &w.modes);
                // The sets too, each with its letters, hints and notices: a
                // fresh model made the row differ, and Slint then drew its
                // ticks again and dropped the focus.
                w.sets = keep_with(&old.sets, &w.sets, |o, mut w| {
                    if o.role == w.role {
                        w.letters = keep(&o.letters, &w.letters);
                        w.hints = keep(&o.hints, &w.hints);
                        w.notices = keep(&o.notices, &w.notices);
                    }
                    w
                });
                w.card_notices = keep(&old.card_notices, &w.card_notices);
            }
            w
        })
        .collect();
    sync(m, want);
}

/// `old`, synced to `new`'s rows, when it is a `VecModel`; else `new`.
fn keep<T: Clone + PartialEq + 'static>(old: &ModelRc<T>, new: &ModelRc<T>) -> ModelRc<T> {
    match old.as_any().downcast_ref::<VecModel<T>>() {
        Some(v) => {
            sync(v, new.iter().collect());
            old.clone()
        }
        None => new.clone(),
    }
}

fn strings_of(v: Vec<String>) -> ModelRc<SharedString> {
    let v: Vec<SharedString> = v.into_iter().map(SharedString::from).collect();
    ModelRc::new(VecModel::from(v))
}

fn id_i32(n: u32) -> i32 {
    i32::try_from(n).unwrap_or(i32::MAX)
}

fn pills(items: &[(&str, &str, bool)]) -> ModelRc<CrChoice> {
    let v: Vec<CrChoice> = items
        .iter()
        .map(|(l, v, s)| CrChoice {
            label: (*l).into(),
            value: (*v).into(),
            selected: *s,
        })
        .collect();
    ModelRc::new(VecModel::from(v))
}

/// A path's editor parts, in the model's order (S4-5 "The path editor").
fn editor_parts(model: &CreateModel, p: PathId) -> Vec<CrEdPart> {
    let decaying = model.path_kind(p) == Some(PathKind::Decaying);
    let field = |f: Field| {
        (
            model.field_text(p, f),
            model.field_refusal(p, f),
            model.field_hint(p, f),
        )
    };
    let mut v = Vec::new();
    for part in model.editor_parts(p) {
        let base = CrEdPart::default();
        match part {
            EditorPart::People => v.push(CrEdPart {
                kind: 0,
                label: model.editor_people_line(p).into(),
                hint: path::EDITOR_PEOPLE_HINT.into(),
                ..base
            }),
            EditorPart::Keys => {
                let (lo, hi) = model.keys_range(p).unwrap_or((1, 1));
                if decaying {
                    v.push(CrEdPart {
                        kind: 1,
                        id: 0,
                        label: "Keys needed at first".into(),
                        number: id_i32(model.path_keys(p)),
                        lo: id_i32(lo),
                        hi: id_i32(hi),
                        fewer_spoken: "Fewer keys at first".into(),
                        more_spoken: "More keys at first".into(),
                        ..base.clone()
                    });
                    let (lo, hi) = model.keys_after_range(p).unwrap_or((1, 1));
                    v.push(CrEdPart {
                        kind: 1,
                        id: 1,
                        label: "Keys needed after the wait".into(),
                        number: id_i32(model.path_keys_after(p)),
                        lo: id_i32(lo),
                        hi: id_i32(hi),
                        fewer_spoken: "Fewer keys after the wait".into(),
                        more_spoken: "More keys after the wait".into(),
                        ..base
                    });
                } else {
                    v.push(CrEdPart {
                        kind: 1,
                        id: 0,
                        label: "Keys needed".into(),
                        number: id_i32(model.path_keys(p)),
                        lo: id_i32(lo),
                        hi: id_i32(hi),
                        fewer_spoken: "Fewer keys".into(),
                        more_spoken: "More keys".into(),
                        ..base
                    });
                }
            }
            EditorPart::Units => {
                let days = model.path_unit(p) == Unit::Days;
                v.push(CrEdPart {
                    kind: 2,
                    label: "Waits counted in".into(),
                    pills: pills(&[("Blocks", "blocks", !days), ("Days", "days", days)]),
                    ..base
                });
            }
            EditorPart::DecayWait => {
                let (text, refusal, hint) = field(Field::DecayWait);
                v.push(CrEdPart {
                    kind: 3,
                    id: 0,
                    label: "Wait before fewer keys are needed".into(),
                    text: text.into(),
                    refusal: refusal.unwrap_or_default().into(),
                    hint: hint.unwrap_or_default().into(),
                    ..base
                });
            }
            EditorPart::Wait => {
                let (text, refusal, hint) = field(Field::Wait);
                v.push(CrEdPart {
                    kind: 4,
                    id: 1,
                    label: "Wait after each deposit".into(),
                    field_label: "Wait after each deposit (number)".into(),
                    on: model.wait_on(p),
                    enabled: true,
                    text: text.into(),
                    refusal: refusal.unwrap_or_default().into(),
                    hint: hint.unwrap_or_default().into(),
                    ..base
                });
            }
            EditorPart::NotBefore => {
                let (text, refusal, hint) = field(Field::NotBefore);
                let date = model.nb_mode(p) == NbMode::Date;
                v.push(CrEdPart {
                    kind: 5,
                    id: 2,
                    label: "Not before".into(),
                    field_label: if date {
                        "Not before (date)".into()
                    } else {
                        "Not before (number)".into()
                    },
                    on: model.nb_on(p),
                    enabled: !model.nb_locked(p),
                    note: if model.nb_locked(p) {
                        path::NB_LOCKED_HINT.into()
                    } else {
                        SharedString::default()
                    },
                    pills: pills(&[
                        ("Blocks after Mint", "blocks", !date),
                        ("Date (UTC)", "date", date),
                    ]),
                    text: text.into(),
                    refusal: refusal.unwrap_or_default().into(),
                    hint: hint.unwrap_or_default().into(),
                    ..base
                });
            }
        }
    }
    v
}

/// The person picker of a refuge (S4-5), closed unless it is open here.
fn picker_of(model: &CreateModel, r: RefugeId) -> CrPicker {
    if model.picker_refuge() != Some(r) {
        return CrPicker::default();
    }
    use create::texts;
    let full = model.picker_holders().len() >= create::menu::checks::MAX_SEEDS;
    let chosen = model.picker_chosen();
    let people: Vec<CrPickPerson> = model
        .picker_people()
        .into_iter()
        .map(|id| {
            let name = model.person_title(id);
            let keys = model.picker_keys(id);
            CrPickPerson {
                id: id_i32(id.0),
                ticked: keys > 0,
                keys: id_i32(keys),
                more: model.picker_more(id),
                keys_label: texts::keys_on_this_path(&name).into(),
                fewer_spoken: texts::fewer_keys_for(&name).into(),
                more_spoken: texts::more_keys_for(&name).into(),
                note: model.picker_keys_note(id).unwrap_or_default().into(),
                tick_reason: if full && keys == 0 {
                    texts::ONE_PATH_TAKES_AT_MOST_16_KEYS
                } else {
                    ""
                }
                .into(),
                label: name.into(),
            }
        })
        .collect();
    let kinds: Vec<CrPickKind> = PathKind::ALL
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let why = model.picker_pill_reason(*k);
            CrPickKind {
                kind: id_i32(u32::try_from(i).unwrap_or(0)),
                label: k.label().into(),
                chosen: chosen == Some(*k),
                enabled: why.is_none(),
                reason: why.unwrap_or_default().into(),
                info: k.info().into(),
            }
        })
        .collect();
    CrPicker {
        open: true,
        limit_reason: texts::ONE_PATH_TAKES_AT_MOST_16_KEYS.into(),
        title: path::PICKER_TITLE.into(),
        people: ModelRc::new(VecModel::from(people)),
        hint: model.picker_hint().unwrap_or_default().into(),
        kinds: ModelRc::new(VecModel::from(kinds)),
        add_enabled: model.picker_add_enabled(),
        add_reason: model.picker_add_reason().unwrap_or_default().into(),
        reason_lines: strings_of(model.picker_reason_lines()),
    }
}

fn date_note(n: Option<create::heir_date::DateNote>) -> CrDateNote {
    n.map_or_else(CrDateNote::default, |n| {
        let [far, nearer] = n.text;
        CrDateNote {
            shown: true,
            far: far.into(),
            nearer: nearer.into(),
            take: n.take.into(),
            keep: n.keep.into(),
        }
    })
}

/// Step 3's bands for Build my own (S4-4).
fn bands(
    model: &CreateModel,
    lock: &dyn Fn(RefugeId) -> Option<String>,
    remove_lock: Option<&str>,
) -> Vec<CrBand> {
    let order = model.refuges();
    let editing = model.editor_open();
    Band::ALL
        .iter()
        .enumerate()
        .map(|(bi, band)| {
            let offers: Vec<CrOffer> = Offer::ALL
                .iter()
                .enumerate()
                .filter(|(_, o)| band.offers().contains(o))
                .map(|(i, o)| CrOffer {
                    index: id_i32(u32::try_from(i).unwrap_or(0)),
                    label: model.offer_label(*o).unwrap_or_default().into(),
                    enabled: model.offer_enabled(*o),
                })
                .collect();
            let refuges: Vec<CrRefuge> = model
                .band_refuges(*band)
                .into_iter()
                .map(|r| {
                    let paths: Vec<CrPathRow> = model
                        .paths(r)
                        .into_iter()
                        .enumerate()
                        .map(|(i, p)| CrPathRow {
                            id: id_i32(p.0),
                            row: model.path_row(p).into(),
                            catalog_label: model.catalog_field(p).map_or("", |x| x.0).into(),
                            catalog_value: model
                                .catalog_field(p)
                                .map_or_else(String::new, |x| x.1.to_string())
                                .into(),
                            edit_spoken: format!(
                                "Edit spending path {} of {}",
                                i + 1,
                                model.refuge_name(r)
                            )
                            .into(),
                            remove_spoken: format!(
                                "Remove spending path {} of {}",
                                i + 1,
                                model.refuge_name(r)
                            )
                            .into(),
                            editing: editing == Some(p),
                            date_note: date_note(model.path_date_note(p)),
                            parts: ModelRc::new(VecModel::from(
                                if editing == Some(p) && !model.refuge_is_preset(r) {
                                    editor_parts(model, p)
                                } else {
                                    Vec::new()
                                },
                            )),
                        })
                        .collect();
                    let needs = model.needs_tick(r);
                    let mut warnings = model.refuge_warnings(r);
                    let locked = model.locked_warning(r);
                    if locked.is_some() {
                        warnings.pop();
                    }

                    CrRefuge {
                        catalog_policy: model.refuge_is_preset(r),
                        id: id_i32(r.0),
                        index: id_i32(
                            u32::try_from(order.iter().position(|x| *x == r).map_or(0, |i| i + 1))
                                .unwrap_or(0),
                        ),
                        name: model.refuge_name(r).into(),
                        name_refusal: model.refuge_name_refusal(r).unwrap_or_default().into(),
                        paths: ModelRc::new(VecModel::from(paths)),
                        warnings: strings_of(warnings),
                        locked_label: if locked.is_some() {
                            refugium_view::create::texts::LW_21.into()
                        } else {
                            Default::default()
                        },
                        locked_warning: locked.unwrap_or_default().into(),
                        locked_ticked: model.locked_ticked(r),
                        needs_ticked: needs.as_ref().is_some_and(|t| t.ticked),
                        needs_label: needs.map(|t| t.label).unwrap_or_default().into(),
                        add_path_label: model.add_path_label(r).into(),
                        remove_spoken: model.remove_refuge_spoken(r).into(),
                        picker: picker_of(model, r),
                        lock: lock(r).unwrap_or_default().into(),
                        remove_lock: remove_lock.unwrap_or_default().into(),
                    }
                })
                .collect();
            CrBand {
                index: id_i32(u32::try_from(bi).unwrap_or(0)),
                title: band.title().into(),
                caption: band.caption().into(),
                offers: ModelRc::new(VecModel::from(offers)),
                refuges: ModelRc::new(VecModel::from(refuges)),
                add_enabled: model.add_refuge_enabled(),
            }
        })
        .collect()
}

/// Run `f` on the model when the inputs are editable, then redraw.
fn act(w: &slint::Weak<AppWindow>, c: &Shared, f: impl FnOnce(&mut CreateModel)) {
    if editable(c) {
        f(&mut c.borrow_mut().model);
    }
    redraw(w, c);
}

fn refuge_id(n: i32) -> RefugeId {
    RefugeId(u32::try_from(n).unwrap_or(u32::MAX))
}

fn path_id(n: i32) -> PathId {
    PathId(u32::try_from(n).unwrap_or(u32::MAX))
}

/// The bridge's step 3 callbacks for Build my own.
fn wire_plane(app: &AppWindow, ctl: &Shared) {
    let b = app.global::<CreateBridge>();
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_press_offer(move |i| {
        act(&w, &c, |m| {
            if let Some(o) = usize::try_from(i).ok().and_then(|i| Offer::ALL.get(i)) {
                m.offer_press(*o);
            }
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_add_refuge(move |i| {
        act(&w, &c, |m| {
            if let Some(band) = usize::try_from(i).ok().and_then(|i| Band::ALL.get(i)) {
                m.add_refuge(*band);
            }
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_refuge_name(move |id, t| act(&w, &c, |m| m.set_refuge_name(refuge_id(id), &t)));
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_open_picker(move |id| act(&w, &c, |m| m.open_picker(refuge_id(id))));
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_picker_tick(move |id, on| {
        act(&w, &c, |m| {
            if let Some(id) = row_id(id) {
                m.picker_tick(id, on);
            }
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_picker_keys(move |id, n| {
        act(&w, &c, |m| {
            if let (Some(id), Ok(n)) = (row_id(id), u32::try_from(n)) {
                m.picker_set_keys(id, n);
            }
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_picker_choose(move |k| {
        act(&w, &c, |m| {
            if let Some(k) = usize::try_from(k).ok().and_then(|k| PathKind::ALL.get(k)) {
                m.picker_choose(*k);
            }
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_picker_add(move || {
        act(&w, &c, |m| {
            m.picker_add();
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_picker_cancel(move || act(&w, &c, CreateModel::picker_cancel));
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_catalog_apply(move |id, value| {
        if !editable(&c) {
            return "The wallet is locked.".into();
        }
        {
            let ctl = c.borrow();
            let path = PathId(id as u32);
            let locked = ctl
                .model
                .refuges()
                .into_iter()
                .find(|r| ctl.model.paths(*r).contains(&path))
                .and_then(|r| ctl.save.refuge_lock(&ctl.model, r));
            if let Some(reason) = locked {
                return reason.into();
            }
        }
        let result = c
            .borrow_mut()
            .model
            .set_catalog_field(PathId(id as u32), &value);
        redraw(&w, &c);
        result.err().unwrap_or("").into()
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_open_path_editor(move |k, j| {
        act(&w, &c, |m| {
            let path = usize::try_from(k - 1)
                .ok()
                .and_then(|k| m.refuges().get(k).copied())
                .and_then(|r| {
                    m.paths(r)
                        .get(usize::try_from(j - 1).unwrap_or(usize::MAX))
                        .copied()
                });
            if let Some(p) = path {
                m.open_editor(p);
            }
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_seed_letter(move |k, l| {
        act(&w, &c, |m| {
            let seed = usize::try_from(k - 1)
                .ok()
                .and_then(|k| m.build_seeds().get(k).copied());
            if let (Some(s), Some(l)) = (seed, l.chars().next()) {
                m.set_seed_letter(s, l);
            }
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_brought_letter(move |k, l| {
        act(&w, &c, |m| {
            let seed = usize::try_from(k - 1)
                .ok()
                .and_then(|k| m.build_seeds().get(k).copied());
            if let Some(s) = seed {
                m.set_brought_letter(s, l.chars().next());
            }
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_seed_make(move |k, m| {
        act(&w, &c, |model| {
            let seed = usize::try_from(k - 1)
                .ok()
                .and_then(|k| model.build_seeds().get(k).copied());
            let make = usize::try_from(m)
                .ok()
                .and_then(|m| create::menu::seeds::Make::RADIOS.get(m).copied());
            if let (Some(s), Some(make)) = (seed, make) {
                model.set_seed_make(s, make);
            }
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_seed_passphrase(move |k, on| {
        act(&w, &c, |model| {
            let seed = usize::try_from(k - 1)
                .ok()
                .and_then(|k| model.build_seeds().get(k).copied());
            if let Some(s) = seed {
                model.set_seed_passphrase(s, on);
            }
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_words_qr(move |on| act(&w, &c, |model| model.set_words_qr(on)));
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_close_editor(move || act(&w, &c, CreateModel::close_editor));
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_remove_path(move |p| act(&w, &c, |m| m.remove_path(path_id(p))));
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_answer_start_date(move |take| {
        let d = c.borrow().node.with_ref(create::cards::dating);
        act(&w, &c, |m| m.answer_start_date(d, take));
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_answer_path_date(move |p, take| {
        act(&w, &c, |m| {
            m.answer_path_date(PathId(u32::try_from(p).unwrap_or(u32::MAX)), take)
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_needs_tick(move |r, on| {
        act(&w, &c, |m| m.set_needs_tick(refuge_id(r), on));
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_locked_tick(move |r, on| {
        act(&w, &c, |m| m.set_locked_tick(refuge_id(r), on));
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_remove_refuge(move |r| {
        act(&w, &c, |m| m.remove_refuge(refuge_id(r)));
        // Removing the refuge being edited returns to the overview (design section 4).
        if let Some(app) = w.upgrade() {
            crate::save_load::refuge_removed(&app, &c);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_path_keys(move |p, after, k| {
        act(&w, &c, |m| {
            let k = u32::try_from(k).unwrap_or(0);
            match after {
                0 => m.set_path_keys(path_id(p), k),
                1 => m.set_path_keys_after(path_id(p), k),
                _ => {}
            }
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_path_unit(move |p, u| {
        act(&w, &c, |m| match u {
            0 => m.set_path_unit(path_id(p), Unit::Blocks),
            1 => m.set_path_unit(path_id(p), Unit::Days),
            _ => {}
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_path_field(move |p, f, t| {
        act(&w, &c, |m| {
            let f = match f {
                0 => Field::DecayWait,
                1 => Field::Wait,
                2 => Field::NotBefore,
                _ => return,
            };
            m.set_field(path_id(p), f, &t);
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_path_wait_on(move |p, on| act(&w, &c, |m| m.set_wait_on(path_id(p), on)));
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_nb_on(move |p, on| act(&w, &c, |m| m.set_nb_on(path_id(p), on)));
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_nb_mode(move |p, mode| {
        act(&w, &c, |m| match mode {
            0 => m.set_nb_mode(path_id(p), NbMode::Blocks),
            1 => m.set_nb_mode(path_id(p), NbMode::Date),
            _ => {}
        });
    });
}

/// Build my own's step 2 rows (S4-3).
fn people_rows(model: &CreateModel) -> Vec<CrPerson> {
    model
        .people()
        .into_iter()
        .map(|id| {
            let ticked = model.person_roles(id);
            let roles: Vec<CrChoice> = Role::ALL
                .iter()
                .map(|r| CrChoice {
                    label: r.label().into(),
                    value: r.name().into(),
                    selected: ticked.contains(r),
                })
                .collect();
            let title = model.person_title(id);
            let card = model.person_heir_card(id);
            let modes: Vec<CrChoice> = model
                .person_heir_pills(id)
                .into_iter()
                .map(|p| CrChoice {
                    label: p.label.into(),
                    value: match p.card {
                        HeirCard::Sealed => "sealed".to_owned(),
                        HeirCard::Open => "open".to_owned(),
                        HeirCard::Executor(h) => format!("executor:{}", h.map_or(0, |h| h.0)),
                    }
                    .into(),
                    selected: p.card == card,
                })
                .collect();
            let mode_line = match card {
                HeirCard::Sealed => create::SEALED_LINE.to_owned(),
                HeirCard::Open => create::OPEN_LINE.to_owned(),
                HeirCard::Executor(Some(h)) if model.people().contains(&h) => fill(
                    create::EXECUTOR_LINE,
                    &[("<that row's title>", &model.person_title(h))],
                ),
                HeirCard::Executor(_) => String::new(),
            };
            CrPerson {
                remove_reason: model.remove_person_reason(id).unwrap_or_default().into(),
                id: i32::try_from(id.0).unwrap_or(i32::MAX),
                remove_spoken: fill(create::REMOVE_SPOKEN, &[("<row title>", &title)]).into(),
                title: title.into(),
                roles: ModelRc::new(VecModel::from(roles)),
                name: model.person_name(id).into(),
                notices: strings_of(model.person_notices(id)),
                is_heir: ticked.contains(&Role::Heir),
                modes: ModelRc::new(VecModel::from(modes)),
                mode_line: mode_line.into(),
            }
        })
        .collect()
}

/// `old`, synced to `new`'s rows with `inner` keeping each kept row's own
/// models, when it is a `VecModel`; else `new`.
fn keep_with<T: Clone + PartialEq + 'static>(
    old: &ModelRc<T>,
    new: &ModelRc<T>,
    inner: impl Fn(&T, T) -> T,
) -> ModelRc<T> {
    match old.as_any().downcast_ref::<VecModel<T>>() {
        Some(v) => {
            let want = new
                .iter()
                .enumerate()
                .map(|(i, w)| match v.row_data(i) {
                    Some(o) => inner(&o, w),
                    None => w,
                })
                .collect();
            sync(v, want);
            old.clone()
        }
        None => new.clone(),
    }
}

/// Step 3's bands, synced in place as `sync_people` does step 2's rows: a
/// refuge or path that keeps its id keeps its nested models, so the field
/// the holder types in stays the same element and keeps the focus.
fn sync_bands(m: &VecModel<CrBand>, want: Vec<CrBand>) {
    let path = |o: &CrPathRow, mut w: CrPathRow| {
        if o.id == w.id {
            w.parts = keep_with(&o.parts, &w.parts, |o, mut w| {
                if o.kind == w.kind && o.id == w.id {
                    w.pills = keep(&o.pills, &w.pills);
                }
                w
            });
        }
        w
    };
    let refuge = |o: &CrRefuge, mut w: CrRefuge| {
        if o.id == w.id {
            w.paths = keep_with(&o.paths, &w.paths, path);
            w.warnings = keep(&o.warnings, &w.warnings);
            w.picker.people = keep(&o.picker.people, &w.picker.people);
            w.picker.kinds = keep(&o.picker.kinds, &w.picker.kinds);
        }
        w
    };
    let want = want
        .into_iter()
        .enumerate()
        .map(|(i, mut w)| {
            if let Some(old) = m.row_data(i) {
                w.offers = keep(&old.offers, &w.offers);
                if let Some(v) = old.refuges.as_any().downcast_ref::<VecModel<CrRefuge>>() {
                    drop_moved(
                        v,
                        &w.refuges.iter().map(|r| r.id).collect::<Vec<_>>(),
                        |o| o.id,
                    );
                }
                w.refuges = keep_with(&old.refuges, &w.refuges, refuge);
            }
            w
        })
        .collect();
    sync(m, want);
}

/// Step 2's people rows, synced in place as `sync_rows` does the presets'.
fn sync_people(m: &VecModel<CrPerson>, want: Vec<CrPerson>) {
    drop_moved(m, &want.iter().map(|w| w.id).collect::<Vec<_>>(), |o| o.id);
    let want = want
        .into_iter()
        .enumerate()
        .map(|(i, mut w)| {
            if let Some(old) = m.row_data(i).filter(|o| o.id == w.id) {
                w.roles = keep(&old.roles, &w.roles);
                w.modes = keep(&old.modes, &w.modes);
                w.notices = keep(&old.notices, &w.notices);
            }
            w
        })
        .collect();
    sync(m, want);
}

fn rows(model: &CreateModel) -> Vec<CrRow> {
    model
        .participants()
        .into_iter()
        .map(|id| {
            let ticked = model.roles(id);
            let title = model.row_title(id);
            let boxes: Vec<CrRoleBox> = Role::ALL
                .iter()
                .map(|r| {
                    let why = model.role_disabled(*r);
                    CrRoleBox {
                        label: r.label().into(),
                        on: ticked.contains(r),
                        enabled: why.is_none(),
                        reason: why.unwrap_or_default().into(),
                    }
                })
                .collect();
            let mut notices = model.row_notices(id);
            // One set per ticked seat-holding role, in role order.
            let sets: Vec<CrSet> = ticked
                .iter()
                .copied()
                .filter(|r| *r != Role::Helper)
                .map(|role| {
                    let held = model.kit_letters(id, role);
                    let letters: Vec<CrLetter> = ('A'..='P')
                        .map(|l| {
                            let why = model.letter_disabled_reason(id, role, l);
                            CrLetter {
                                letter: l.to_string().into(),
                                on: held.contains(&l),
                                enabled: why.is_none(),
                                reason: why.unwrap_or_default().into(),
                            }
                        })
                        .collect();
                    let notes = notices
                        .sets
                        .iter_mut()
                        .find(|s| s.role == role)
                        .map(|n| (std::mem::take(&mut n.hints), std::mem::take(&mut n.notices)))
                        .unwrap_or_default();
                    CrSet {
                        role: Role::ALL
                            .iter()
                            .position(|r| *r == role)
                            .map_or(0, |i| id_i32(u32::try_from(i).unwrap_or(0))),
                        label: model.set_label(id, role).into(),
                        letters: ModelRc::new(VecModel::from(letters)),
                        hints: strings_of(notes.0),
                        notices: strings_of(notes.1),
                    }
                })
                .collect();
            let mode = model.heir_card(id);
            let others = model.executors_for(id);
            let mut modes = vec![
                CrChoice {
                    label: "Sealed".into(),
                    value: "sealed".into(),
                    selected: mode == HeirCard::Sealed,
                },
                CrChoice {
                    label: "Open".into(),
                    value: "open".into(),
                    selected: mode == HeirCard::Open,
                },
            ];
            for h in &others {
                modes.push(CrChoice {
                    label: format!("Executor: {}", model.row_title(*h)).into(),
                    value: format!("executor:{}", h.0).into(),
                    selected: mode == HeirCard::Executor(Some(*h)),
                });
            }
            // The chosen mode's line; none while the mode names a row that
            // is no Executor (D24-E33 (8)).
            let mode_line = match mode {
                HeirCard::Sealed => create::SEALED_LINE.to_owned(),
                HeirCard::Open => create::OPEN_LINE.to_owned(),
                HeirCard::Executor(Some(h)) if others.contains(&h) => fill(
                    create::EXECUTOR_LINE,
                    &[("<that row's title>", &model.row_title(h))],
                ),
                HeirCard::Executor(_) => String::new(),
            };
            CrRow {
                id: i32::try_from(id.0).unwrap_or(i32::MAX),
                remove_spoken: fill(create::REMOVE_SPOKEN, &[("<row title>", &title)]).into(),
                title: title.into(),
                boxes: ModelRc::new(VecModel::from(boxes)),
                name: model.name(id).into(),
                sets: ModelRc::new(VecModel::from(sets)),
                is_heir: ticked.contains(&Role::Heir),
                modes: ModelRc::new(VecModel::from(modes)),
                mode_line: mode_line.into(),
                card_notices: strings_of(notices.card),
            }
        })
        .collect()
}

fn seats(model: &CreateModel, node: &Node) -> Vec<CrSeat> {
    let _dating = create::cards::dating(node);
    let blocks = model.seat_blocks(node);
    (0..model.seat_count())
        .map(|s| {
            let k = model.key_field(s);
            let choices = model.seat_choices(s);
            let disabled: Vec<String> = choices
                .iter()
                .filter_map(|c| (!c.enabled).then(|| c.reason.clone()).flatten())
                .collect();
            let block = blocks.get(s);
            CrSeat {
                name: model.seat_name_of(s).into(),
                spends: block
                    .and_then(|b| b.spends.clone())
                    .unwrap_or_default()
                    .into(),
                choices: ModelRc::new(VecModel::from(
                    choices
                        .into_iter()
                        .map(|c| CrSeedChoice {
                            letter: c.letter.to_string().into(),
                            label: c.label.into(),
                            spoken: c.spoken.into(),
                            chosen: c.chosen,
                            enabled: c.enabled,
                            reason: c.reason.unwrap_or_default().into(),
                        })
                        .collect::<Vec<_>>(),
                )),
                seat_notice: model.seat_notice(s).unwrap_or_default().into(),
                disabled_reasons: strings_of(disabled),
                block_line: block.map_or(String::new(), |b| b.line.clone()).into(),
                path: block
                    .and_then(|b| b.path.clone())
                    .unwrap_or_default()
                    .into(),
                key_spoken: block.map_or(String::new(), |b| b.key_spoken.clone()).into(),
                key_label: create::KEY_RECORD_LABEL.into(),
                key: k.text().into(),
                key_refusal: k.refusal().unwrap_or_default().into(),
                key_cleared: k.cleared_text().unwrap_or_default().into(),
                see_details: block.is_some_and(|b| b.see_details),
                record: block
                    .and_then(|b| b.record.clone())
                    .unwrap_or_default()
                    .into(),
                record_spoken: block
                    .and_then(|b| b.record_spoken.clone())
                    .unwrap_or_default()
                    .into(),
                record_lead: block.and_then(|b| b.record_lead).unwrap_or_default().into(),
                record_remedy: block
                    .and_then(|b| b.record_remedy.clone())
                    .unwrap_or_default()
                    .into(),
                key_readonly: block.is_some_and(|b| b.key_readonly),
                key_hint: block.and_then(|b| b.key_hint).unwrap_or_default().into(),
            }
        })
        .collect()
}

/// Build my own's step 4 seed blocks (S4-7): a title, the pills A to P (the
/// letter alone, a taken one disabled with its refusal as its reason) and
/// the help. Empty for a preset.
fn seed_blocks(model: &CreateModel) -> Vec<CrSeedBlock> {
    if model.entry() != create::Entry::BuildMyOwn {
        return Vec::new();
    }
    let help = model.seed_letter_help();
    model
        .build_seeds()
        .into_iter()
        .map(|s| {
            let brought = model.brought_letter(s);
            let words = model.seed_words(s);
            CrSeedBlock {
                title: model.seed_title(s).into(),
                choices: ModelRc::new(VecModel::from(
                    create::menu::seeds::LETTERS
                        .into_iter()
                        .map(|l| {
                            let why = model.seed_letter_refusal(s, l);
                            CrSeedChoice {
                                letter: l.to_string().into(),
                                label: l.to_string().into(),
                                spoken: SharedString::new(),
                                chosen: model.seed_letter(s) == Some(l),
                                enabled: why.is_none(),
                                reason: why.unwrap_or_default().into(),
                            }
                        })
                        .collect::<Vec<_>>(),
                )),
                help: help.into(),
                words_title: words.as_ref().map_or("", |w| w.title.as_str()).into(),
                words_flip: words.as_ref().map_or("", |w| w.flip).into(),
                words: strings_of(words.map_or(Vec::new(), |w| w.lines)),
                makes: ModelRc::new(VecModel::from(
                    model
                        .seed_make_choices(s)
                        .into_iter()
                        .map(|c| CrSeedChoice {
                            letter: SharedString::new(),
                            label: c.label.into(),
                            spoken: SharedString::new(),
                            chosen: c.chosen,
                            enabled: true,
                            reason: SharedString::new(),
                        })
                        .collect::<Vec<_>>(),
                )),
                warning: model.seed_warning(s).unwrap_or_default().into(),
                show_pills: model.seed_pills_shown(s),
                letter_line: model.seed_letter_text(s).unwrap_or_default().into(),
                show_brought: brought.is_some(),
                brought_label: brought.as_ref().map_or("", |q| q.label).into(),
                brought_hint: brought.as_ref().map_or("", |q| q.hint).into(),
                brought: ModelRc::new(VecModel::from(
                    brought
                        .as_ref()
                        .map(|q| {
                            q.choices
                                .iter()
                                .map(|c| CrSeedChoice {
                                    letter: c.letter.map(String::from).unwrap_or_default().into(),
                                    label: c.label.clone().into(),
                                    spoken: SharedString::new(),
                                    chosen: c.chosen,
                                    enabled: c.refusal.is_none(),
                                    reason: c.refusal.clone().unwrap_or_default().into(),
                                })
                                .collect::<Vec<_>>()
                        })
                        .unwrap_or_default(),
                )),
                brought_warning: brought
                    .as_ref()
                    .and_then(|q| q.warning.clone())
                    .unwrap_or_default()
                    .into(),
                brought_record_warning: "".into(),
                letter_notice: model.seed_letter_notice(s).unwrap_or_default().into(),
                route: model.moh_route(),
                passphrase: model.seed_passphrase(s),
                passphrase_warning: model.seed_passphrase_warning(s).unwrap_or_default().into(),
                hint: model.seed_hint(s).unwrap_or_default().into(),
            }
        })
        .collect()
}

/// The seed blocks, synced in place so a pressed pill keeps the focus.
fn sync_seed_blocks(m: &VecModel<CrSeedBlock>, want: Vec<CrSeedBlock>) {
    let want = want
        .into_iter()
        .enumerate()
        .map(|(i, mut w)| {
            if let Some(old) = m.row_data(i) {
                w.choices = keep(&old.choices, &w.choices);
                // The "How it is made" pills too: a pressed make keeps the focus (walk1 M-1).
                w.makes = keep(&old.makes, &w.makes);
            }
            w
        })
        .collect();
    sync(m, want);
}

/// Step 2's seats, synced in place as the rows are: a seat keeps its seed
/// pills' model, so a pressed pill keeps the focus (walk1 M-1).
fn sync_seats(m: &VecModel<CrSeat>, want: Vec<CrSeat>) {
    let want = want
        .into_iter()
        .enumerate()
        .map(|(i, mut w)| {
            if let Some(old) = m.row_data(i) {
                w.choices = keep(&old.choices, &w.choices);
                w.disabled_reasons = keep(&old.disabled_reasons, &w.disabled_reasons);
            }
            w
        })
        .collect();
    sync(m, want);
}

/// Push the model's state into `CreateBridge`.
pub(crate) fn refresh(app: &AppWindow, c: &Shared) {
    let stopped = {
        let mut ctl = c.borrow_mut();
        ctl.follow_wallet();
        std::mem::take(&mut ctl.mint_stopped).then(|| (ctl.node.clone(), ctl.mint_line.clone()))
    };
    if let Some((node, line)) = stopped {
        worker::hide_call(app, &line);
        node.changed();
    }
    draw(app, c);
    save_load::after_refresh(app, c);
    maybe_start_finish(app, c);
    maybe_start_walk_address(app, c);
}

fn draw(app: &AppWindow, c: &Shared) {
    let mut guard = c.borrow_mut();
    let ctl = &mut *guard;
    // A session that crosses 00:00 UTC judges dates against the new day.
    ctl.model.set_now(ctl.clock.now());
    let watching = ctl
        .save
        .restore_handle()
        .is_some_and(|r| r.finish_watching());
    ctl.model.set_run_watching(watching);
    let holds = ctl.save.restore_handle().is_some_and(|r| r.finish_held());
    ctl.model.set_finish_holds(holds);
    let open = ctl
        .save
        .session
        .is_open()
        .then(|| ctl.save.session.file_name().to_owned());
    ctl.model
        .set_open_file_name(open.as_deref().unwrap_or_default());
    let b = app.global::<CreateBridge>();
    public_kit::close_stale(app, ctl);
    let m = &ctl.model;
    b.set_approve_note(
        if m.retained_offline_approval().is_some()
            && !m.offline_approval_changed()
            && ctl.save.session.is_open()
            && !ctl.save.session.file_name().is_empty()
            && !ctl.save.session.save_failed()
            && !ctl
                .save
                .session
                .is_due(&zeroize::Zeroizing::new(m.to_draft()))
        {
            create::approve_saved_note(ctl.save.session.file_name())
        } else {
            String::new()
        }
        .into(),
    );
    let drawn = &mut ctl.drawn;
    let sit = &ctl.sit;
    let save_state = &ctl.save;
    ctl.node.with_ref(|node: &Node| {
        sitting::draw(&b, m, node, sit);
        draw_walk(
            &b,
            m,
            &ctl.walk_ui,
            node.connected_to().is_some(),
            ctl.kit_notes_saved,
            ctl.walk_qr.as_ref(),
        );
        // Spec 3.3.1: the banner stays on the dashboard header; OP-SKIP also sets each seat's line.
        let d = app.global::<crate::ui::DashboardBridge>();
        d.set_import_banner(m.import_banner().unwrap_or_default().into());
        app.global::<crate::ui::BalanceBridge>()
            .set_import_banner(m.import_banner().unwrap_or_default().into());
        d.set_seat_line(m.import_seat_line().unwrap_or_default().into());
        phone::draw(&b, m);
        kits::draw(&b, m);
        kits::draw_k1(&b, ctl.k1_view.as_ref(), &ctl.k1_note);
        let rail_items = m.rail();
        // The rail's reason line: why the later steps are locked (T-CE-40), one for them all.
        b.set_steps_reason(
            rail_items
                .iter()
                .find_map(|r| r.reason.clone())
                .unwrap_or_default()
                .into(),
        );
        let overview_up = save_state.overview_up();
        let rail: Vec<CrRail> = rail_items
            .into_iter()
            .map(|r| CrRail {
                number: i32::from(r.number),
                numeral: r.numeral.into(),
                status: match r.status {
                    RailStatus::None => 0,
                    RailStatus::Done => 1,
                    RailStatus::Attention => 2,
                },
                title: r.title.into(),
                open: r.open && !overview_up,
                current: r.current && !overview_up,
                reason: r.reason.unwrap_or_default().into(),
            })
            .collect();
        b.set_rail(ModelRc::new(VecModel::from(rail)));
        b.set_step(i32::from(m.current_step()));
        let n = m.current_step();
        b.set_kicker(m.kicker(n).into());
        b.set_kicker_spoken(m.kicker_spoken(n).into());
        b.set_page_title(m.page_title(n).into());
        // Build my own's step 4 shows S5-1's text under its title.
        let s5 = m.step4_page().filter(|_| n == 4);
        b.set_page_intro(s5.as_ref().map_or(m.page_intro(n), |p| p.intro).into());
        // The action bar (§8.3, D24-E21).
        let bar = m.action_bar(node);
        let back = bar.back.as_ref();
        b.set_bar_back_label(back.map_or("", |x| x.label.as_str()).into());
        b.set_bar_back_to(back.and_then(|x| x.opens).map_or(0, i32::from));
        let primary = bar.primary.as_ref();
        b.set_bar_show_primary(primary.is_some());
        b.set_bar_primary_label(primary.map_or("", |x| x.label.as_str()).into());
        // The primary opens its step; Mint is 0 (C9-3 item 3: Save is the secondary).
        // T-EN-01 (the last step's, opens no step) is -1.
        b.set_bar_primary_to(primary.map_or(0, |x| match x.opens {
            Some(n) => i32::from(n),
            None if x.label == create::sitting::EXPORT_BUTTON => -2,
            None if x.label == create::OPEN_YOUR_REFUGIUM => -1,
            None => 0,
        }));
        b.set_bar_primary_enabled(primary.is_some_and(|x| {
            x.enabled && (x.label != create::sitting::EXPORT_BUTTON || !b.get_chooser_open())
        }));
        let save = bar.save_secondary.as_ref();
        b.set_bar_save_secondary(save.is_some());
        b.set_bar_save_label(save.map_or("", |x| x.label.as_str()).into());
        b.set_bar_save_enabled(save.is_some_and(|x| x.enabled));
        b.set_bar_mint_secondary(bar.mint_secondary.is_some());
        b.set_bar_mint_enabled(bar.mint_secondary.as_ref().is_some_and(|x| x.enabled));
        b.set_bar_mint_label(
            bar.mint_secondary
                .as_ref()
                .map_or("Mint", |x| x.label.as_str())
                .into(),
        );
        b.set_bar_reason(bar.reason.unwrap_or_default().into());
        b.set_advanced(m.level() == Level::Advanced);
        let inputs = m.inputs_gate(node);
        // The focus's lock (FH-22, FH-23): a locked step's inputs are off, with its reason.
        let (enabled, reason) = match save_state.step_access(m, m.current_step()) {
            StepAccess::Off => (false, inputs.reason),
            StepAccess::Locked(why) => (false, Some(why)),
            StepAccess::On | StepAccess::Refuges => (inputs.enabled, inputs.reason),
        };
        b.set_inputs_enabled(enabled);
        app.global::<RoundBridge>().set_covered(overview_up);
        b.set_inputs_reason(reason.unwrap_or_default().into());
        // Step 1's cards, dated from the session tip (R-9).
        let cards = m.step1_cards(create::cards::dating(node));
        // SH-1: "Add another preset" offers the presets not yet added (the Build my own card is
        // its own control).
        let extra: Vec<CrExtra> = cards
            .iter()
            .filter(|c| c.name != create::menu::BMO_CARD && !c.selected)
            .map(|c| CrExtra {
                label: c.title.as_str().into(),
                value: c.name.into(),
                selected: false,
                off: c.note.unwrap_or_default().into(),
            })
            .collect();
        let presets: Vec<CrPreset> = cards
            .into_iter()
            .map(|c| CrPreset {
                name: c.name.into(),
                title: c.title.into(),
                blurb: c.blurb.into(),
                lines: ModelRc::new(VecModel::from(
                    c.lines
                        .into_iter()
                        .map(|l| CrCardLine {
                            text: l.text.into(),
                            heir: l.heir,
                        })
                        .collect::<Vec<_>>(),
                )),
                heir_note: c.heir_note.unwrap_or_default().into(),
                spoken: c.spoken.into(),
                selected: c.selected,
                disabled: c.disabled.unwrap_or_default().into(),
                note: c.note.unwrap_or_default().into(),
            })
            .collect();
        b.set_manual_preset(false);
        b.set_primary_preset(SharedString::new());
        sync(&ctl.extra_choices, extra);
        b.set_start_list_title(m.start_list_title().into());
        let start_refuges: Vec<CrStartRefuge> = m
            .refuges()
            .into_iter()
            .map(|r| CrStartRefuge {
                id: id_i32(r.0),
                name: m.refuge_name(r).into(),
                remove_spoken: m.remove_refuge_spoken(r).into(),
                date_line: m
                    .start_date_line(r, create::cards::dating(node))
                    .unwrap_or_default()
                    .into(),
                note: m
                    .start_from_refusal(create::StartFrom::Copy(r))
                    .unwrap_or_default()
                    .into(),
                remove_lock: save_state
                    .refuge_lock(m, r)
                    .or_else(|| save_state.refuge_remove_reason(m).map(str::to_owned))
                    .unwrap_or_default()
                    .into(),
            })
            .collect();
        sync(&ctl.start_refuges, start_refuges);
        b.set_start_date_note(date_note(m.start_date_note(create::cards::dating(node))));
        b.set_presets(ModelRc::new(VecModel::from(presets)));
        b.set_step1_details(strings(&m.step1_details()));
        b.set_step1_details_open(m.details_open(&Disclosure::Step1));
        let slots: Vec<CrChoice> = m
            .offered_slot_tables()
            .into_iter()
            .map(|t| CrChoice {
                label: t.name().into(),
                value: t.name().into(),
                selected: m.slot_table_chosen(t),
            })
            .collect();
        b.set_slot_tables(ModelRc::new(VecModel::from(slots)));
        b.set_slot_note(m.slot_table_note().unwrap_or_default().into());
        sync_rows(&ctl.rows, rows(m));
        b.set_bmo(m.entry() == create::Entry::BuildMyOwn);
        b.set_a4_route(m.moh_route());
        b.set_words_qr(m.words_qr());
        sync_people(&ctl.people, people_rows(m));
        sync_bands(
            &ctl.bands,
            bands(
                m,
                &|r| save_state.refuge_lock(m, r),
                save_state.refuge_remove_reason(m),
            ),
        );
        b.set_plane_lock(
            if save_state.plane_locked() {
                "locked"
            } else {
                ""
            }
            .into(),
        );
        b.set_plane_notices(strings_of(m.plane_notices()));
        b.set_cap_reason(m.refuge_cap_reason().unwrap_or_default().into());
        sync_seats(&ctl.seats, seats(m, node));
        sync_seed_blocks(&ctl.seed_blocks, seed_blocks(m));
        let page = m.step4_page();
        b.set_s5_headings(strings_of(page.as_ref().map_or(Vec::new(), |p| {
            p.headings.iter().map(|h| (*h).to_owned()).collect()
        })));
        b.set_explanation(strings_of(page.map_or(Vec::new(), |p| {
            let e = p.explanation;
            let mut v: Vec<String> = e.paragraphs.iter().map(|x| (*x).to_owned()).collect();
            v.extend(e.refuges);
            v.push(e.closing.to_owned());
            v
        })));
        {
            use create::menu::seedpage::heading as h;
            b.set_h_letters(h::LETTERS.into());
            b.set_h_seeds(h::SEEDS.into());
            b.set_h_make(h::MAKE.into());
            b.set_h_root(h::ROOT.into());
            b.set_h_plates(h::PLATES.into());
            b.set_h_phone(h::PHONE.into());
            b.set_h_sitting(h::SITTING.into());
            b.set_h_keys(h::KEYS.into());
            let shown = b.get_s5_headings();
            let has = |x: &str| shown.iter().any(|y| y.as_str() == x);
            b.set_show_make(has(h::MAKE));
            b.set_show_root(has(h::ROOT));
            b.set_show_plates(has(h::PLATES));
            b.set_show_phone(has(h::PHONE));
            b.set_phone_question(m.phone_section().map_or("", |s| s.question).into());
            b.set_show_sitting(has(h::SITTING));
            let root = m.root_section();
            b.set_root_line(root.as_ref().map_or("", |r| r.line.as_str()).into());
            b.set_root_hint(root.as_ref().map_or("", |r| r.hint.as_str()).into());
            let plates = m.plates_section();
            b.set_plates_line(plates.as_ref().map_or("", |r| r.line.as_str()).into());
            b.set_plates_hint(plates.as_ref().map_or("", |r| r.hint.as_str()).into());
        }
        // Step 2: the cleared-keys notice and the glance card (D24-E23).
        b.set_cleared_notice(m.cleared_notice().unwrap_or_default().into());
        b.set_sibling(m.sibling_tick());
        b.set_other_cards_shown(m.other_cards_shown());

        // Step 3's path line.
        match m.path_line(node) {
            PathLine::Waiting(t) => {
                b.set_path_state(0);
                b.set_path_heading(SharedString::new());
                b.set_path_text(t.into());
                b.set_path_lead(strings::<&str>(&[]));
                b.set_path_warnings(warning_rows(&[]));
                draw_panel(&mut drawn.path, None, LegendContext::Create, |p| {
                    b.set_path_panel(p);
                });
            }
            // D24-E20: mr's line stays in `path-text` (no element draws it
            // outside the panel); the panel is under step 3's "Show
            // details", with Create's legend (D24-E29).
            PathLine::Paths {
                line,
                panel,
                warnings,
                ..
            } => {
                b.set_path_state(1);
                b.set_path_heading(SharedString::new());
                b.set_path_text(line.into());
                b.set_path_lead(strings::<&str>(&[]));
                b.set_path_warnings(warning_rows(&warnings));
                draw_panel(&mut drawn.path, Some(&panel), LegendContext::Create, |p| {
                    b.set_path_panel(p)
                });
            }
            PathLine::Other {
                heading,
                shown,
                warnings,
                ..
            } => {
                b.set_path_state(2);
                b.set_path_heading(heading.into());
                b.set_path_text(SharedString::new());
                b.set_path_lead(strings(shown.lead()));
                b.set_path_warnings(warning_rows(&warnings));
                draw_panel(
                    &mut drawn.path,
                    Some(shown.panel()),
                    LegendContext::Create,
                    |p| b.set_path_panel(p),
                );
            }
        }
        b.set_step3_details_open(m.details_open(&Disclosure::Step3));

        // Step 4.
        let gate = m.mint_gate(node);
        b.set_mint_enabled(gate.enabled);
        b.set_mint_reason(gate.reason.unwrap_or_default().into());
        let finish = m.finish_gate(node);
        b.set_finish_enabled(finish.enabled);
        b.set_finish_reason(finish.reason.unwrap_or_default().into());
        let ready = m.ready_note();
        b.set_ready_shown(ready.is_some());
        b.set_run_watching(watching);
        b.set_ready_title(ready.map_or("", |r| r.0).into());
        b.set_ready_line(ready.map_or("", |r| r.1).into());
        b.set_job_text(m.job_text().unwrap_or_default().into());
        let consents: Vec<CrConsent> = m
            .consent_offers(node)
            .into_iter()
            .map(|o| CrConsent {
                label: o.label.into(),
                ticked: o.ticked,
                enabled: o.gate.enabled,
                reason: o.gate.reason.unwrap_or_default().into(),
            })
            .collect();
        // The same boxes stay the same elements, so a box pressed by a key keeps the focus: a
        // fresh model dropped it to the window's start, behind the sitting guide.
        let shown = b.get_consents();
        let same = shown.row_count() == consents.len()
            && consents
                .iter()
                .enumerate()
                .all(|(i, c)| shown.row_data(i).is_some_and(|o| o.label == c.label));
        if same {
            for (i, c) in consents.into_iter().enumerate() {
                if shown.row_data(i).as_ref() != Some(&c) {
                    shown.set_row_data(i, c);
                }
            }
        } else {
            b.set_consents(ModelRc::new(VecModel::from(consents)));
        }
        b.set_guided_consent(m.guided_consent_text().unwrap_or_default().into());
        // "What Mint makes" (D24-E25): from the inputs only, at the session
        // tip; none while Minted.
        let summary = m.mint_summary(create::cards::dating(node));
        b.set_summary_shown(summary.is_some());
        let summary = summary.unwrap_or_default();
        b.set_summary_preset(summary.title.into());
        let lines: Vec<CrCardLine> = summary
            .lines
            .into_iter()
            .map(|l| CrCardLine {
                text: l.text.into(),
                heir: l.heir,
            })
            .collect();
        b.set_summary_lines(ModelRc::new(VecModel::from(lines)));
        let refuges: Vec<CrSummaryRefuge> = summary
            .refuges
            .into_iter()
            .map(|rf| CrSummaryRefuge {
                name: rf.name.into(),
                rows: strings_of(rf.rows),
            })
            .collect();
        b.set_summary_refuges(ModelRc::new(VecModel::from(refuges)));
        let rows: Vec<CrSummaryRow> = summary
            .rows
            .into_iter()
            .map(|r| CrSummaryRow {
                seat: r.seat.into(),
                seed: r.seed.into(),
                held_by: r.held_by.into(),
                key_record: r.key_record.into(),
                key_kind: match r.key_kind {
                    create::summary::KeyKind::Fingerprint => 0,
                    create::summary::KeyKind::Mk1Plate => 1,
                    create::summary::KeyKind::Entered => 2,
                    create::summary::KeyKind::NotYet => 3,
                },
            })
            .collect();
        b.set_summary_rows(ModelRc::new(VecModel::from(rows)));
        b.set_summary_heirs(strings(&summary.heirs));
        b.set_summary_kits(summary.kits.into());
        b.set_summary_copy(summary.copy_text.into());
        // A Mint's refusal or usage result (D24-E26): the plain lead and the reason
        // that names the step to correct.
        let shown = m.mint_shown();
        let mint_lead = shown.and_then(|s| create::refusal::lead_of(m, s));
        b.set_has_shown(shown.is_some());
        b.set_mint_lead(mint_lead.as_ref().map_or("", |l| l.text.as_str()).into());
        b.set_shown_lead(lead(shown));
        b.set_shown_warnings(warning_rows(&m.shown_warnings()));
        b.set_shown_reason(
            mint_lead
                .as_ref()
                .map(create::refusal::Lead::reason)
                .or_else(|| shown.and_then(Shown::continue_reason).map(str::to_owned))
                .unwrap_or_default()
                .into(),
        );
        draw_panel(
            &mut drawn.shown,
            shown.map(Shown::panel),
            LegendContext::Create,
            |p| b.set_shown_panel(p),
        );
        b.set_result_details_open(m.details_open(&Disclosure::Step4Result));
        let minted = m.minted();
        b.set_minted(minted.is_some());
        let save_gate = m.save_gate();
        b.set_save_label(m.save_label().into());
        b.set_save_enabled(save_gate.enabled);
        b.set_save_reason(save_gate.reason.unwrap_or_default().into());
        b.set_set_id(minted.map_or("", |v| v.set_id.as_str()).into());
        b.set_digest(minted.map_or("", |v| v.digest.as_str()).into());
        b.set_card(strings(minted.map_or(&[][..], |v| &v.strings)));
        b.set_card_text(block(minted.map_or(&[][..], |v| &v.strings)));
        // The Minted section (D24-E27).
        b.set_set_line(minted.map_or("", |v| v.set_line.as_str()).into());
        b.set_who_can_spend(block(minted.map_or(&[][..], |v| &v.who_can_spend)));
        b.set_todos(strings(&m.todo()));
        b.set_warnings(warning_rows(minted.map_or(&[][..], |v| &v.warnings)));
        b.set_saved_to(m.saved_to().unwrap_or_default().into());
        b.set_placeholder_legend(strings(minted.map_or(&[][..], |v| &v.placeholders)));
        b.set_minted_count(i32::try_from(m.mints_minted()).unwrap_or(i32::MAX));
        b.set_minted_details_open(m.details_open(&Disclosure::Minted));
        draw_panel(
            &mut drawn.minted,
            minted.map(|v| &v.panel),
            LegendContext::Minted,
            |p| b.set_minted_panel(p),
        );
        let refused = m.refused();
        let refused_lead = refused.and_then(|s| create::refusal::lead_of(m, s));
        b.set_has_refused(refused.is_some());
        b.set_refused_mint_lead(refused_lead.as_ref().map_or("", |l| l.text.as_str()).into());
        b.set_refused_lead(lead(refused));
        b.set_refused_warnings(warning_rows(&m.refused_warnings()));
        b.set_refused_reason(
            refused_lead
                .as_ref()
                .map(create::refusal::Lead::reason)
                .or_else(|| refused.and_then(Shown::continue_reason).map(str::to_owned))
                .unwrap_or_default()
                .into(),
        );
        draw_panel(
            &mut drawn.refused,
            refused.map(Shown::panel),
            LegendContext::Create,
            |p| b.set_refused_panel(p),
        );
        b.set_refused_details_open(m.details_open(&Disclosure::Refused));

        // Step 5.
        let s5 = m.step5();
        b.set_checklist(strings(s5.as_ref().map_or(&[][..], |s| &s.checklist)));
        // Every Plex Mono display of mr's text through `for_mono` (R-3).
        let mono = |v: &[String]| mr_panel::for_mono(&v.join("\n"));
        b.set_checklist_text(mono(s5.as_ref().map_or(&[][..], |s| &s.checklist)).into());
        b.set_plates_total(
            s5.as_ref()
                .and_then(|s| s.total.as_deref())
                .unwrap_or_default()
                .into(),
        );
        b.set_closing_line(
            s5.as_ref()
                .and_then(|s| s.closing_line)
                .unwrap_or_default()
                .into(),
        );
        let kit_gate = m.kit_save_gate();
        let kits: Vec<CrKit> = s5
            .as_ref()
            .map_or(&[][..], |s| &s.cards)
            .iter()
            .enumerate()
            .map(|(i, k)| CrKit {
                token: k.token.as_str().into(),
                title: k.title.as_str().into(),
                plates: k.plates.as_str().into(),
                role_line: k.role_line.as_str().into(),
                tiles: ModelRc::new(VecModel::from(
                    k.tiles
                        .iter()
                        .map(|t| {
                            let kind = match t.kind {
                                create::kits::TileKind::Card => 0,
                                create::kits::TileKind::Seed => 1,
                                create::kits::TileKind::Key => 2,
                            };
                            CrTile {
                                kind,
                                label: create::TILE_KINDS[kind as usize].into(),
                                mark: t.mark.as_str().into(),
                            }
                        })
                        .collect::<Vec<_>>(),
                )),
                sealed: k.sealed,
                no_card_line: k.no_card_line.as_deref().unwrap_or_default().into(),
                count_line: k.count_line.as_str().into(),
                notes: mono(&k.notes).into(),
                extra_placement: k
                    .notes
                    .iter()
                    .filter(|line| line.starts_with("extra mk1 plate for seat "))
                    .map(String::as_str)
                    .collect::<Vec<_>>()
                    .join("\n\n")
                    .into(),
                notes_open: m.details_open(&k.notes_disclosure()),
                plain: k.plain,
                spoken: k.spoken.as_str().into(),
                emergency_line: k.emergency_line.as_deref().unwrap_or_default().into(),
                can_save: m.kit_save_text(i).is_some(),
                save_label: m.kit_save_label(i).into(),
                save_enabled: kit_gate.enabled,
                save_reason: kit_gate.reason.clone().unwrap_or_default().into(),
                saved_to: m.kit_saved_to(i).unwrap_or_default().into(),
            })
            .collect();
        b.set_kit_cards(ModelRc::new(VecModel::from(kits)));
        let other = s5.as_ref().map_or(&[][..], |s| &s.other_lines);
        b.set_has_other_lines(!other.is_empty());
        b.set_other_lines_text(mono(other).into());
        b.set_checklist_open(m.details_open(&Disclosure::Checklist));
        b.set_other_lines_open(m.details_open(&Disclosure::OtherLines));
    });

    // The save dialog and the close question.
    b.set_save_open(ctl.save_open);
    b.set_save_ask_replace(ctl.ask_replace);
    b.set_save_question(
        create::replace_question(b.get_save_path().as_str())
            .as_str()
            .into(),
    );
    b.set_save_message(ctl.save_message.as_str().into());
    // The question is out of the way while its Save runs (its dialog, its jobs).
    b.set_close_asking(ctl.close_asking && !ctl.save.question_hidden());
    b.set_close_saved(ctl.close_saved);
    b.set_close_message(ctl.save.question_message().into());
}
