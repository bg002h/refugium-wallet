//! Dashboard view model (plan U2, UI §7). Owned by the dashboard work.
//!
//! Two layers:
//! - [`DashboardData`] is the data the dashboard renders, shaped after what plan
//!   A2 (setup model and dashboard data) and A4 (PSBTs, the pending-broadcast
//!   record) will deliver. Each field's rustdoc names the plan id that supplies
//!   it. Until the mr library API (plan M0) exists, it comes from
//!   [`fixtures`] (stand-in data): every rule-like value (an epoch's status
//!   tag, D-2's items and their order, a refusal's ways out, whether a send is
//!   offered) is a fixture value, never computed here.
//! - [`DashboardView`] is what the Slint screen shows: every string already
//!   worded (UI §5.4 through [`format`], texts through [`texts`]). The screen
//!   and `mr-gui`'s `dashboard.rs` hold no rule (plan lane U).

pub mod fixtures;
pub mod format;
pub mod texts;

use format::Tip;

/// An amount in satoshis.
pub type Sats = u64;

// ------------------------------------------------------------------ data --

/// An epoch's status tag (UI §7 "Epoch status tags"). Decided by plan A2 from
/// the coins, the tip and the lead; a fixture value until then.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EpochStatus {
    /// No coins.
    Empty,
    /// Coins, and no non-quorum path opens inside the lead.
    Funded,
    /// A coin's relative-lock path opens inside the lead.
    RefreshSoon,
    /// The epoch's absolute lock opens inside the lead.
    MoveSoon,
    /// A non-quorum path can spend some coins now.
    Open,
}

/// The icon a tag carries beside its colour (UI §5.1: colour never carries
/// meaning alone).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TagIcon {
    /// Empty: no icon (neutral outline).
    None,
    /// Funded: a check.
    Check,
    /// Refresh soon: a clock.
    Clock,
    /// Move soon: an arrow.
    Arrow,
    /// Open: a warning sign.
    Warning,
}

impl EpochStatus {
    /// The tag's text, verbatim from UI §7.
    pub fn label(self) -> &'static str {
        match self {
            EpochStatus::Empty => "Empty",
            EpochStatus::Funded => "Funded",
            EpochStatus::RefreshSoon => "Refresh soon",
            EpochStatus::MoveSoon => "Move soon",
            EpochStatus::Open => "Open",
        }
    }

    /// The tag's icon (UI §7: clock, arrow and warning for the amber tags).
    pub fn icon(self) -> TagIcon {
        match self {
            EpochStatus::Empty => TagIcon::None,
            EpochStatus::Funded => TagIcon::Check,
            EpochStatus::RefreshSoon => TagIcon::Clock,
            EpochStatus::MoveSoon => TagIcon::Arrow,
            EpochStatus::Open => TagIcon::Warning,
        }
    }

    /// Whether the tag is amber (the user needs to act).
    pub fn is_amber(self) -> bool {
        matches!(
            self,
            EpochStatus::RefreshSoon | EpochStatus::MoveSoon | EpochStatus::Open
        )
    }

    /// Whether the epoch's bar is hatched (UI §7: Refresh soon and Move soon;
    /// Open is a solid bar).
    pub fn hatched(self) -> bool {
        matches!(self, EpochStatus::RefreshSoon | EpochStatus::MoveSoon)
    }
}

/// When one spending path opens (UI §7 D-3). From plan A2 (mr's paths and the
/// library's openings, M0b).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opening {
    /// The quorum path: any time.
    AnyTime,
    /// An absolute lock: from this height.
    Absolute {
        /// The lock's height.
        height: i64,
    },
    /// A relative lock of `blocks` after each deposit; `earliest` is the
    /// earliest opening over the epoch's coins (none without coins).
    Relative {
        /// The relative wait, in blocks (`older`).
        blocks: u32,
        /// The earliest height any of the epoch's coins opens on this path.
        earliest: Option<i64>,
    },
}

/// One spending path of an epoch, in words (UI §7 D-3). From plan A2.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathData {
    /// Who spends, worded by mr ("Heir 2 alone", "Any 3 of 5").
    pub who: String,
    /// When it opens.
    pub opening: Opening,
}

/// One epoch column (UI §7 D-3). From plan A2.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpochData {
    /// mr's epoch number (0 is Origin).
    pub epoch: u64,
    /// The coins held; `None` without a usable node (UI §10.2: amounts are
    /// never invented).
    pub sats: Option<Sats>,
    /// The status tag; `None` while the coins are unknown (no usable node).
    pub status: Option<EpochStatus>,
    /// The earliest height any non-quorum path can spend any of its coins,
    /// absolute or relative (UI §7 D-3: the column's date).
    pub opens: Option<i64>,
    /// Every path, the quorum path first.
    pub paths: Vec<PathData>,
}

/// What kind of plate (UI §5.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlateKind {
    /// The `mr1` card (public; re-checked here by typing it).
    Mr1,
    /// An `ms1` seed plate (a secret; re-checked only in a sitting).
    Ms1,
    /// An `mk1` key plate (public; re-checked here by typing it).
    Mk1,
}

/// A plate's check state (UI §7 D-4). From plan A2 (records of step 7 and later
/// re-checks, A9/S6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlateCheck {
    /// The user holds it; verified on this date (step 7 or a re-check).
    Verified {
        /// The record's date, `YYYY-MM-DD`.
        on: String,
    },
    /// Held in another kit: verified at creation, neutral style.
    HeldBy {
        /// The kit's name.
        kit: String,
    },
    /// A re-check the user scheduled is due (amber).
    RecheckDue {
        /// The last verification, `YYYY-MM-DD`.
        on: String,
    },
}

/// One plate row of D-4. From plan A2.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlateData {
    /// The plate's name ("mr1 card", "ms1 plate A").
    pub name: String,
    /// Its kind.
    pub kind: PlateKind,
    /// For an ms1 plate, its seed letter.
    pub letter: Option<char>,
    /// Its state.
    pub check: PlateCheck,
}

/// One signer row of D-5: registrations as recorded by this app. From plan A2
/// (registration records, A3b).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignerData {
    /// The signer's name and role ("Coldcard (owner)").
    pub name: String,
    /// What is registered on it, worded by A2 ("Epochs I–IV registered").
    pub registered: String,
    /// Whether this row is part of a gap (UI §7 D-5).
    pub gap: bool,
}

/// D-5's state for a setup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignersData {
    /// Registrations recorded by this app.
    Recorded(Vec<SignerData>),
    /// A setup opened from its plates: unknown (UI §12).
    Unknown,
}

/// A hand-out refusal's kind (UI §7 Receive; mr1 §7a step (2)). From plan M0c's
/// `hand_out`, through A2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RefusalKind {
    /// Needs `--reorder-slot`.
    Reorder,
    /// A short lock-up window (row made without `--lockup-no-window`).
    ShortWindow,
    /// A missing `--lockup-slot`.
    MissingLockup,
    /// Any other refusal (for example a row that has ended).
    Other,
}

/// A way out of a refusal (UI §7 Receive). Which ones are offered is plan A2's
/// rule; a fixture lists them until then.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WayOut {
    /// Advanced "consent now" (for `--reorder-slot` or `--lockup-slot` only).
    ConsentNow,
    /// `current` at the longest lead mr allows (short-window refusals only).
    LongestLead,
    /// §8.2's "Move to a new setup".
    MoveToNewSetup,
    /// Re-enter the creator kit notes' consent lines.
    ReenterConsentLines,
}

impl WayOut {
    /// The way out's button text.
    pub fn label(self) -> &'static str {
        match self {
            // Pending U0 ("consent now" is the spec's; "(Advanced)" says where).
            WayOut::ConsentNow => "Consent now (Advanced)",
            // Pending U0.
            WayOut::LongestLead => "Use the longest lead",
            // Verbatim (§8.2).
            WayOut::MoveToNewSetup => texts::MOVE_TO_NEW_SETUP,
            // Pending U0.
            WayOut::ReenterConsentLines => "Enter the consent lines again",
        }
    }
}

/// Receive's state for a setup (UI §7 Receive, §8.1). From plan A2 through M0c's
/// `hand_out`; stand-in until then: no address is ever handed out here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReceiveData {
    /// Step 9 has passed and the member is registered: "Show on signer".
    Ready,
    /// A holder's sitting is outstanding (step 9 not passed).
    HolderSitting {
        /// The holder's name.
        holder: String,
    },
    /// The chosen member is not registered on a quorum of signers.
    RegisterFirst,
    /// mr refused the hand-out.
    Refused {
        /// The kind.
        kind: RefusalKind,
        /// mr's text, verbatim from the library (a fixture's stand-in text
        /// until M0c).
        mr_text: String,
        /// The ways out A2 offers, in order.
        ways_out: Vec<WayOut>,
    },
}

/// One setup. From plan A2.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupData {
    /// The setup's name (user-given).
    pub name: String,
    /// Its shape, worded by mr ("3 of 5, two heirs").
    pub shape: String,
    /// Members with coins.
    pub funded_members: u32,
    /// The setup's coins; `None` without a usable node.
    pub sats: Option<Sats>,
    /// Lead time in days (UI §7 "Lead time", *default* 180).
    pub lead_days: u32,
    /// The epoch horizon, Origin first.
    pub epochs: Vec<EpochData>,
    /// D-4.
    pub plates: Vec<PlateData>,
    /// D-5.
    pub signers: SignersData,
    /// Receive.
    pub receive: ReceiveData,
}

/// Which kind of epoch action D-2 shows (UI §7 D-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EpochActionKind {
    /// A Refresh soon coin.
    Refresh,
    /// A Move soon coin.
    Move,
    /// An Open coin.
    OpenNow,
}

/// One D-2 item (UI §7 D-2, §7 "Hot-balance ceiling", §7 waypoint, §8.1, §11).
/// A2 decides which exist and orders them, earliest first; a fixture until then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NextAction {
    /// The earliest Refresh soon, Move soon or Open coin among funded epochs.
    Epoch {
        /// The setup's index.
        setup: usize,
        /// Who can spend, worded by mr ("Heir 1").
        who: String,
        /// The coins at stake.
        sats: Sats,
        /// mr's epoch number.
        epoch: u64,
        /// From this height.
        height: i64,
        /// Which tag.
        kind: EpochActionKind,
    },
    /// A deposit whose deadline is not on the user's calendar yet (UI §11).
    DepositDeadline {
        /// The setup's index.
        setup: usize,
    },
    /// A signer gap (D-5).
    SignerGap {
        /// The setup's index.
        setup: usize,
        /// The setup's name.
        name: String,
    },
    /// A plate re-check the user scheduled.
    PlateRecheck {
        /// The setup's index.
        setup: usize,
        /// The plate's name.
        plate: String,
    },
    /// A holder's closing sitting is outstanding (UI §8.1).
    HolderSitting {
        /// The setup's index.
        setup: usize,
        /// The setup's name.
        name: String,
        /// The holder's name.
        holder: String,
    },
    /// The spending wallet is above the hot-balance ceiling.
    MoveExcess {
        /// The amount above the ceiling.
        excess: Sats,
    },
    /// Coins wait on a compromise flow's waypoint.
    Waypoint {
        /// The waypoint's coins.
        sats: Sats,
        /// The new setup's name.
        new_setup: String,
        /// The date the user set, `YYYY-MM-DD`.
        by: String,
    },
}

/// The spending wallet's Receive (UI §7, §8.1). From plan A2/A4.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpendingReceive {
    /// Open: a fresh BIP 86 index (stand-in: no address here).
    Open,
    /// Not before step 9's spending tick.
    NotYet,
    /// Stopped by the compromise flow's step (0).
    Stopped,
}

/// The pending-broadcast lookup (plan A4, addendum P-21).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lookup {
    /// The node has not answered yet.
    Waiting,
    /// The node has the transaction.
    Found,
    /// The node does not have it.
    NotFound,
}

/// The spending wallet (UI §7 D-1, "Send", "Receive for the spending wallet").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpendingData {
    /// Its coins; `None` without a usable node. From A2.
    pub sats: Option<Sats>,
    /// The hot-balance ceiling (*default* 0.01 BTC, set at step 9). From A2.
    pub ceiling: Sats,
    /// Receive's state. From A2.
    pub receive: SpendingReceive,
    /// Whether a send is offered now: never before a pending broadcast's
    /// lookup has answered (plan U2 Done-when). From A4.
    pub send_offered: bool,
    /// A pending-broadcast record found at start, and its lookup. From A4.
    pub pending_broadcast: Option<Lookup>,
}

/// Everything the dashboard renders for one profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DashboardData {
    /// The network's unit ("BTC", "sBTC"). From the profile (U1).
    pub unit: &'static str,
    /// The node's tip, for dates; `None` without a usable node. From A1.
    pub tip: Option<Tip>,
    /// The node's state, shown in place of amounts without a usable node
    /// (UI §10.2). From A1.
    pub node_label: String,
    /// Total coins; `None` without a usable node. From A2.
    pub total: Option<Sats>,
    /// The setups. From A2.
    pub setups: Vec<SetupData>,
    /// The spending wallet. From A2/A4.
    pub spending: SpendingData,
    /// A waypoint's coins, while the compromise flow watches one. From A2.
    pub waypoint: Option<Sats>,
    /// D-2's items, earliest first. From A2.
    pub actions: Vec<NextAction>,
    /// Whether this is stand-in data (always, until A2/A4).
    pub stand_in: bool,
}

// --------------------------------------------------------------- wording --

/// D-2's text for one item (UI §7 D-2). The epoch Refresh item follows the
/// spec's example verbatim; Move and Open use its pattern (pending U0).
pub fn banner_text(a: &NextAction, unit: &str, tip: Option<Tip>) -> String {
    match a {
        NextAction::Epoch {
            who,
            sats,
            epoch,
            height,
            kind,
            ..
        } => {
            let amt = format::amount_with_unit(*sats, unit);
            let title = format::epoch_title(*epoch);
            match kind {
                EpochActionKind::Refresh => format!(
                    "{who} can spend {amt} in {title} from {}: refresh these coins before then.",
                    format::when(*height, tip)
                ),
                EpochActionKind::Move => format!(
                    "{who} can spend {amt} in {title} from {}: move these coins before then.",
                    format::when(*height, tip)
                ),
                EpochActionKind::OpenNow => {
                    format!("{who} can spend {amt} in {title} now: move these coins.")
                }
            }
        }
        NextAction::DepositDeadline { .. } => texts::ADD_DEADLINE.to_owned(),
        NextAction::SignerGap { name, .. } => texts::signer_gap(name),
        NextAction::PlateRecheck { plate, .. } => texts::plate_recheck(plate),
        NextAction::HolderSitting { name, holder, .. } => {
            texts::holder_sitting_outstanding(holder, name)
        }
        NextAction::MoveExcess { .. } => texts::MOVE_EXCESS.to_owned(),
        NextAction::Waypoint {
            sats, new_setup, ..
        } => texts::waypoint_move(&format::amount_with_unit(*sats, unit), new_setup),
    }
}

/// A path in words with its own opening (UI §7 D-3).
pub fn path_line(p: &PathData, tip: Option<Tip>) -> String {
    match &p.opening {
        // Pending U0: the quorum path's opening.
        Opening::AnyTime => format!("{}: any time", p.who),
        Opening::Absolute { height } => format!("{}: from {}", p.who, format::when(*height, tip)),
        Opening::Relative { blocks, earliest } => {
            let wait = format::wait_text(*blocks);
            match earliest {
                Some(h) => format!(
                    "{}: {wait} after each deposit, earliest {}",
                    p.who,
                    format::when(*h, tip)
                ),
                None => format!("{}: {wait} after each deposit", p.who),
            }
        }
    }
}

// ------------------------------------------------------------------ view --

/// A tone the screen maps to theme tokens (no meaning by colour alone: every
/// amber tone has an icon or text beside it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tone {
    /// Neutral.
    Neutral,
    /// `ice`: funded, cold.
    Ice,
    /// `amber`: the user needs to act.
    Amber,
    /// `heir`.
    Heir,
}

/// What a D-2 item's button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BannerAction {
    /// No button.
    None,
    /// "Plan the move" for this setup (UI §7 "Move coins").
    PlanMove(usize),
    /// Stand-in: the flow is not built yet (the plan id is in the TODO).
    StandIn,
}

/// One D-2 line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BannerItem {
    /// The text.
    pub text: String,
    /// The button's label, empty for none.
    pub action_label: String,
    /// What the button does.
    pub action: BannerAction,
    /// The icon beside it.
    pub icon: TagIcon,
}

/// One D-1 card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalanceCard {
    /// The caption.
    pub caption: String,
    /// The amount, or the node state without a usable node.
    pub amount: String,
    /// The unit, empty when `amount` is a node state.
    pub unit: String,
    /// The note under it.
    pub note: String,
    /// Its tone (a dot beside the caption).
    pub tone: Tone,
}

/// One epoch column, worded.
#[derive(Clone, Debug, PartialEq)]
pub struct EpochView {
    /// "Origin", "Epoch III".
    pub title: String,
    /// The numeral ("III"; empty for Origin, drawn with the shield).
    pub numeral: String,
    /// The numeral's accessible name: "Epoch 3", "Origin epoch" (UI §5.4).
    pub name: String,
    /// Whether this is Origin.
    pub origin: bool,
    /// The column's accessible label: the epoch's accessible name first, then
    /// its tag, amount and date (UI §5.4, framework §3: a tag is spoken).
    pub a11y: String,
    /// The tag, if known.
    pub status: Option<EpochStatus>,
    /// The amount with its unit, "—" for none, or the node state.
    pub amount: String,
    /// The column's date line ("about Jan 2028"; empty without one).
    pub date: String,
    /// The column's height line ("block 1,260,000"; empty without one).
    pub height: String,
    /// The bar's height as a fraction of the setup's largest epoch (visual).
    pub bar: f32,
    /// Each path in words.
    pub paths: Vec<String>,
    /// Whether "Plan the move" is offered for this epoch (an amber tag).
    pub plan_move: bool,
}

/// One D-4 row, worded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlateView {
    /// The plate's name.
    pub name: String,
    /// "verified …" or "verified at creation, held by …".
    pub status: String,
    /// Its tone.
    pub tone: Tone,
    /// The re-check action's label, empty for none.
    pub action: String,
}

/// One D-5 row, worded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignerView {
    /// The signer.
    pub name: String,
    /// What is registered.
    pub status: String,
    /// Part of a gap (amber, with a warning icon).
    pub gap: bool,
}

/// What Receive shows, worded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiveView {
    /// Whether an address can be shown on the signer now.
    pub ready: bool,
    /// The state's text (a disabled reason or mr's refusal text).
    pub text: String,
    /// A further line (the holder's way out), empty for none.
    pub note: String,
    /// The buttons, in order.
    pub actions: Vec<String>,
    /// Whether the state needs the user to act (amber).
    pub amber: bool,
}

/// One setup, worded.
#[derive(Clone, Debug, PartialEq)]
pub struct SetupView {
    /// Its name.
    pub name: String,
    /// "3 of 5, two heirs · 3 funded members".
    pub note: String,
    /// "Lead time 180 days".
    pub lead: String,
    /// The horizon.
    pub epochs: Vec<EpochView>,
    /// The column selected when the setup is first shown: D-2's epoch if it
    /// has one, else the first funded column, else Origin.
    pub initial_epoch: usize,
    /// D-4.
    pub plates: Vec<PlateView>,
    /// D-5.
    pub signers: Vec<SignerView>,
    /// D-5's note ("unknown, re-check your signers"), empty for none.
    pub signers_note: String,
    /// Receive.
    pub receive: ReceiveView,
}

/// The spending wallet, worded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpendingView {
    /// Receive's state line.
    pub receive_text: String,
    /// Whether Receive is open.
    pub receive_open: bool,
    /// Whether "Send" is offered.
    pub send_offered: bool,
    /// The pending-broadcast lookup's line, empty for none.
    pub lookup_text: String,
}

/// The whole dashboard, worded for the screen.
#[derive(Clone, Debug, PartialEq)]
pub struct DashboardView {
    /// The kicker.
    pub kicker: String,
    /// The heading.
    pub heading: String,
    /// The next-start text after a send (UI §10.3), empty for none.
    pub next_start: String,
    /// D-2, earliest first; empty for no banner.
    pub banner: Vec<BannerItem>,
    /// D-1.
    pub balances: Vec<BalanceCard>,
    /// The setups.
    pub setups: Vec<SetupView>,
    /// The spending wallet.
    pub spending: SpendingView,
    /// Shown when there is no setup; empty otherwise.
    pub empty_text: String,
}

impl DashboardView {
    /// Word a profile's dashboard data.
    pub fn build(d: &DashboardData) -> Self {
        let unit = d.unit;
        let money = |s: Option<Sats>| match s {
            Some(s) => (format::amount(s), unit.to_owned()),
            None => (d.node_label.clone(), String::new()),
        };

        let mut balances = Vec::new();
        let (amount, u) = money(d.total);
        balances.push(BalanceCard {
            caption: texts::TOTAL.to_owned(),
            amount,
            unit: u,
            note: texts::total_note(d.setups.len()),
            tone: Tone::Neutral,
        });
        for s in &d.setups {
            let (amount, u) = money(s.sats);
            balances.push(BalanceCard {
                caption: s.name.clone(),
                amount,
                unit: u,
                note: texts::setup_note(&s.shape, s.funded_members),
                tone: Tone::Ice,
            });
        }
        let (amount, u) = money(d.spending.sats);
        balances.push(BalanceCard {
            caption: texts::SPENDING_WALLET.to_owned(),
            amount,
            unit: u,
            note: texts::SPENDING_NOTE.to_owned(),
            tone: Tone::Amber,
        });
        if let Some(w) = d.waypoint {
            balances.push(BalanceCard {
                caption: texts::WAYPOINT_NOTE.to_owned(),
                amount: format::amount(w),
                unit: unit.to_owned(),
                note: String::new(),
                tone: Tone::Amber,
            });
        }

        let banner = d
            .actions
            .iter()
            .map(|a| banner_item(a, d))
            .collect::<Vec<_>>();

        let setups = d
            .setups
            .iter()
            .enumerate()
            .map(|(i, s)| setup_view(i, s, d))
            .collect();

        let sp = &d.spending;
        let ceiling = format::amount_with_unit(sp.ceiling, unit);
        let balance = sp.sats.map_or_else(
            || d.node_label.clone(),
            |s| format::amount_with_unit(s, unit),
        );
        let spending = SpendingView {
            receive_text: match sp.receive {
                SpendingReceive::Open => texts::ceiling_line(&ceiling, &balance),
                SpendingReceive::NotYet => texts::SPENDING_RECEIVE_NOT_YET.to_owned(),
                SpendingReceive::Stopped => texts::SPENDING_RECEIVE_STOPPED.to_owned(),
            },
            receive_open: sp.receive == SpendingReceive::Open,
            send_offered: sp.send_offered,
            lookup_text: match sp.pending_broadcast {
                None => String::new(),
                Some(Lookup::Waiting) => texts::LOOKUP_WAITING.to_owned(),
                Some(Lookup::Found) => texts::LOOKUP_FOUND.to_owned(),
                Some(Lookup::NotFound) => texts::LOOKUP_NOT_FOUND.to_owned(),
            },
        };

        DashboardView {
            kicker: if d.stand_in {
                texts::STAND_IN_KICKER.to_owned()
            } else {
                "OVERVIEW".to_owned()
            },
            heading: texts::HEADING.to_owned(),
            next_start: if sp.pending_broadcast.is_some() {
                texts::NEXT_START_AFTER_SEND.to_owned()
            } else {
                String::new()
            },
            banner,
            balances,
            setups,
            spending,
            empty_text: if d.setups.is_empty() {
                texts::NO_SETUPS.to_owned()
            } else {
                String::new()
            },
        }
    }
}

fn banner_item(a: &NextAction, d: &DashboardData) -> BannerItem {
    let mut text = banner_text(a, d.unit, d.tip);
    let (action_label, action, icon) = match a {
        NextAction::Epoch { setup, kind, .. } => (
            texts::PLAN_THE_MOVE.to_owned(),
            BannerAction::PlanMove(*setup),
            match kind {
                EpochActionKind::Refresh => TagIcon::Clock,
                EpochActionKind::Move => TagIcon::Arrow,
                EpochActionKind::OpenNow => TagIcon::Warning,
            },
        ),
        // TODO(plan A11, U5): the .ics and the printable line.
        NextAction::DepositDeadline { .. } => (String::new(), BannerAction::None, TagIcon::Clock),
        NextAction::SignerGap { .. } => (String::new(), BannerAction::None, TagIcon::Warning),
        NextAction::PlateRecheck { .. } => (String::new(), BannerAction::None, TagIcon::Clock),
        NextAction::HolderSitting { .. } => (String::new(), BannerAction::None, TagIcon::Warning),
        // TODO(plan A2, M0c): "Move the excess" takes an address from Receive on
        // a setup that is not compromised; stand-in until then.
        NextAction::MoveExcess { excess } => {
            text = format!(
                "{} ({})",
                texts::MOVE_EXCESS,
                format::amount_with_unit(*excess, d.unit)
            );
            (String::new(), BannerAction::None, TagIcon::Arrow)
        }
        NextAction::Waypoint { .. } => (String::new(), BannerAction::None, TagIcon::Arrow),
    };
    BannerItem {
        text,
        action_label,
        action,
        icon,
    }
}

fn setup_view(index: usize, s: &SetupData, d: &DashboardData) -> SetupView {
    let largest = s.epochs.iter().filter_map(|e| e.sats).max().unwrap_or(0);
    let epochs: Vec<EpochView> = s.epochs.iter().map(|e| epoch_view(e, largest, d)).collect();

    // D-2's epoch for this setup, if any; else the first funded; else Origin.
    let banner_epoch = d.actions.iter().find_map(|a| match a {
        NextAction::Epoch { setup, epoch, .. } if *setup == index => Some(*epoch),
        _ => None,
    });
    let initial_epoch = banner_epoch
        .and_then(|n| s.epochs.iter().position(|e| e.epoch == n))
        .or_else(|| s.epochs.iter().position(|e| e.sats.is_some_and(|v| v > 0)))
        .unwrap_or(0);

    let plates = s
        .plates
        .iter()
        .map(|p| {
            let (status, tone) = match &p.check {
                PlateCheck::Verified { on } => (texts::verified(on), Tone::Ice),
                PlateCheck::HeldBy { kit } => (texts::held_by(kit), Tone::Neutral),
                PlateCheck::RecheckDue { on } => (texts::verified(on), Tone::Amber),
            };
            let action = match (&p.check, p.kind, p.letter) {
                (PlateCheck::HeldBy { .. }, _, _) => String::new(),
                (_, PlateKind::Ms1, Some(l)) => texts::check_in_sitting(l),
                (_, PlateKind::Ms1, None) => String::new(),
                (_, PlateKind::Mr1 | PlateKind::Mk1, _) => texts::recheck_here(&p.name),
            };
            PlateView {
                name: p.name.clone(),
                status,
                tone,
                action,
            }
        })
        .collect();

    let (signers, signers_note) = match &s.signers {
        SignersData::Recorded(v) => (
            v.iter()
                .map(|g| SignerView {
                    name: g.name.clone(),
                    status: g.registered.clone(),
                    gap: g.gap,
                })
                .collect(),
            String::new(),
        ),
        SignersData::Unknown => (Vec::new(), texts::SIGNERS_UNKNOWN.to_owned()),
    };

    let receive = match &s.receive {
        ReceiveData::Ready => ReceiveView {
            ready: true,
            text: String::new(),
            note: String::new(),
            actions: vec![texts::SHOW_ON_SIGNER.to_owned()],
            amber: false,
        },
        ReceiveData::HolderSitting { holder } => ReceiveView {
            ready: false,
            text: texts::receive_waits_for(holder),
            note: texts::holder_way_out(holder),
            actions: Vec::new(),
            amber: true,
        },
        ReceiveData::RegisterFirst => ReceiveView {
            ready: false,
            text: String::new(),
            note: String::new(),
            actions: vec![texts::REGISTER_MEMBER.to_owned()],
            amber: true,
        },
        ReceiveData::Refused {
            mr_text, ways_out, ..
        } => ReceiveView {
            ready: false,
            text: mr_text.clone(),
            note: String::new(),
            actions: ways_out.iter().map(|w| w.label().to_owned()).collect(),
            amber: true,
        },
    };

    SetupView {
        name: s.name.clone(),
        note: texts::setup_note(&s.shape, s.funded_members),
        lead: texts::lead_line(s.lead_days),
        epochs,
        initial_epoch,
        plates,
        signers,
        signers_note,
        receive,
    }
}

fn epoch_view(e: &EpochData, largest: Sats, d: &DashboardData) -> EpochView {
    let amount = match e.sats {
        None => d.node_label.clone(),
        Some(0) => "—".to_owned(),
        Some(s) => format::amount_with_unit(s, d.unit),
    };
    let (date, height) = match e.opens {
        None => (String::new(), String::new()),
        Some(h) => {
            let date = match d.tip {
                Some(t) if h > t.height => format::about_date(mr_codec::tip::height_time(h, t)),
                // Pending U0: mr's word for a height the tip has reached.
                Some(_) => "reached".to_owned(),
                None => String::new(),
            };
            (date, format::block(h))
        }
    };
    let bar = match (e.sats, largest) {
        (Some(s), l) if l > 0 => (s as f64 / l as f64) as f32,
        _ => 0.0,
    };
    let mut a11y = format::epoch_a11y(e.epoch);
    if let Some(st) = e.status {
        a11y.push_str(", ");
        a11y.push_str(st.label());
    }
    a11y.push_str(", ");
    a11y.push_str(if e.sats == Some(0) {
        "no coins"
    } else {
        &amount
    });
    if !height.is_empty() {
        a11y.push_str(", opens ");
        a11y.push_str(&height);
        if !date.is_empty() {
            a11y.push_str(", ");
            a11y.push_str(&date);
        }
    }
    EpochView {
        title: format::epoch_title(e.epoch),
        numeral: format::epoch_numeral(e.epoch),
        name: format::epoch_a11y(e.epoch),
        origin: e.epoch == 0,
        a11y,
        status: e.status,
        amount,
        date,
        height,
        bar,
        paths: e.paths.iter().map(|p| path_line(p, d.tip)).collect(),
        plan_move: e.status.is_some_and(EpochStatus::is_amber),
    }
}
