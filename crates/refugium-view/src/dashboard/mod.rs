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

pub mod edge;
pub mod fixtures;
pub mod format;
pub mod grid;
pub mod texts;

use format::{Dating, Tip};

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
            EpochStatus::Empty => refugium_words::dashboard::EMPTY_3,
            EpochStatus::Funded => refugium_words::dashboard::FUNDED,
            EpochStatus::RefreshSoon => refugium_words::dashboard::REFRESH_SOON,
            EpochStatus::MoveSoon => refugium_words::dashboard::MOVE_SOON,
            EpochStatus::Open => refugium_words::dashboard::OPEN_3,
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
    /// An open row's lock: any time (mr's `tip::height_when` words for it).
    OpenRow,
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
    /// The epoch's own absolute lock, funded or not (UI §7 D-3: the column's
    /// date; Brian 2026-12-04). An earlier relative-lock deadline of its coins
    /// is a path's `earliest` and shows on its own line, never here.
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

/// How a plate may be re-checked from the dashboard (UI §7 D-4). Plan A2
/// decides it from where the plate is kept: the view never derives it (review
/// GUI-M1-R2-B M7; "Nobody is asked to open a sealed bag").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Recheck {
    /// No re-check is offered (another kit's plate, a plate in a sealed bag).
    None,
    /// Typed here (the card and mk1 plates are public).
    TypedHere,
    /// Only in a sitting: an ms1 plate, by its letter.
    InSitting(char),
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
    /// The re-check offered, from A2.
    pub recheck: Recheck,
    /// Whether it is in a sealed bag (UI §9), from A2's kit records.
    pub sealed: bool,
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
            WayOut::ConsentNow => refugium_words::dashboard::CONSENT_NOW_ADVANCED,
            // Pending U0.
            WayOut::LongestLead => refugium_words::dashboard::USE_THE_LONGEST_LEAD,
            // Verbatim (§8.2).
            WayOut::MoveToNewSetup => texts::MOVE_TO_NEW_SETUP,
            // Pending U0.
            WayOut::ReenterConsentLines => refugium_words::dashboard::ENTER_THE_CONSENT_LINES_AGAIN,
        }
    }
}

/// Receive's state for a setup (UI §7 Receive, §8.1, §10.2, §12). From plan A2
/// through M0c's `hand_out`; stand-in until then: no address is ever handed
/// out here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReceiveData {
    /// Step 9 has passed and the member is registered: "Show on signer". Every
    /// line mr's hand-out prints is shown with the address (UI §7 Receive).
    Ready {
        /// mr's hand-out lines, verbatim.
        handout_lines: Vec<String>,
    },
    /// A setup opened from its plates (UI §12) has no "consents entered"
    /// mark: Receive asks for the creator kit notes' consent lines before the
    /// first hand-out (UI §7 Receive).
    ConsentLinesNeeded,
    /// The member is open (UI §10.2): handing out its address needs an
    /// explicit confirmation in Advanced, showing which keys can spend and
    /// when. `--open-slot` is never stored, so this is asked at each hand-out.
    OpenMemberConfirm {
        /// Which keys can spend and when, in mr's words.
        who_and_when: Vec<String>,
    },
    /// A short lock-up window was refused at the setup's lead; `current` at
    /// the longest lead mr allows found an address (UI §7 Receive).
    LongestLeadOffer {
        /// mr's refusal at the setup's lead, verbatim.
        mr_text: String,
        /// The longer lead, in days.
        lead_days: u32,
        /// mr's hand-out lines at that lead, verbatim.
        handout_lines: Vec<String>,
    },
    /// The setup is compromised: step (0) of the compromise flow stopped its
    /// Receive (UI §7).
    Stopped,
    /// The setup is retired: it keeps its plates and its watch, and leaves
    /// Receive (UI §8.2).
    Retired,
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

/// A setup's state (UI §7, §8.2). From plan A2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SetupState {
    /// Live: registered, receiving.
    Live,
    /// Retired: keeps its plates and watch, leaves Receive.
    Retired,
    /// A seat is filled by a lost or compromised hot child (UI §7).
    Compromised,
}

/// One setup. From plan A2.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupData {
    /// The setup's name (user-given).
    pub name: String,
    /// Its state.
    pub state: SetupState,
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
    /// UI §10.3: at the next start, a plate whose engraving was started and
    /// never marked "engraving completed", from the profile's stored record
    /// (A2's store; owner question 4 default: a D-2 item at profile open).
    UnfinishedPlate {
        /// The setup code of the draft.
        setup_code: String,
        /// The plate's label.
        plate: String,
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
    /// The last tip A1 saw, stored with the profile with its height and date
    /// (A2): without a usable node, every stored deadline height still shows
    /// its date from it, labelled "estimated, no node" (UI §4.2).
    pub stored_tip: Option<Tip>,
    /// Whether the profile is on a test chain, whose dates mr calls rough
    /// (`tip::TEST_CHAIN_NOTE`). From the profile (U1).
    pub test_chain: bool,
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

impl DashboardData {
    /// Where the dates come from: the node's tip, else the stored one.
    pub fn dating(&self) -> Dating {
        match (self.tip, self.stored_tip) {
            (Some(t), _) => Dating::Live(t),
            (None, Some(t)) => Dating::Stored(t),
            (None, None) => Dating::Unknown,
        }
    }
}

// --------------------------------------------------------------- wording --

/// D-2's text for one item (UI §7 D-2). The epoch Refresh item follows the
/// spec's example verbatim; Move and Open use its pattern (pending U0).
pub fn banner_text(a: &NextAction, unit: &str, dating: Dating) -> String {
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
                EpochActionKind::Refresh => {
                    refugium_words::dashboard::can_spend_in_from_refresh_these(
                        format::when(*height, dating),
                        who,
                        &amt,
                        &title,
                    )
                }
                EpochActionKind::Move => refugium_words::dashboard::can_spend_in_from_move_these(
                    format::when(*height, dating),
                    who,
                    &amt,
                    &title,
                ),
                EpochActionKind::OpenNow => {
                    refugium_words::dashboard::can_spend_in_now_move_these(who, &amt, &title)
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
        NextAction::UnfinishedPlate { setup_code, plate } => {
            crate::wizard::texts::plate_guidance(setup_code, plate)
        }
        NextAction::Waypoint {
            sats, new_setup, ..
        } => texts::waypoint_move(&format::amount_with_unit(*sats, unit), new_setup),
    }
}

/// A path in words with its own opening (UI §7 D-3).
pub fn path_line(p: &PathData, dating: Dating) -> String {
    match &p.opening {
        // Pending U0: the quorum path's opening.
        Opening::AnyTime => refugium_words::dashboard::any_time_2(&p.who),
        Opening::OpenRow => format!("{}: {}", p.who, format::open_row()),
        Opening::Absolute { height } => {
            refugium_words::dashboard::from_2(&p.who, format::when(*height, dating))
        }
        Opening::Relative { blocks, earliest } => {
            let wait = format::wait_text(*blocks);
            match earliest {
                Some(h) => refugium_words::dashboard::after_each_deposit_earliest(
                    &p.who,
                    format::when(*h, dating),
                    &wait,
                ),
                None => refugium_words::dashboard::after_each_deposit_5(&p.who, &wait),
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
    /// The column's date line (mr's "estimated between YYYY-MM-DD and YYYY-MM-DD"; empty without one).
    pub date: String,
    /// The column's height line ("block 1,260,000"; empty without one).
    pub height: String,
    /// Earlier spend paths of the epoch's coins, one line each (empty for none).
    pub earlier: Vec<String>,
    /// The warning an edge indicator names when this column is off screen: the earliest
    /// heir deadline of an epoch tagged Refresh soon, Move soon or Open; none otherwise.
    pub warn: Option<edge::Warn>,
    /// The bar's height as a fraction of the setup's largest epoch (visual).
    pub bar: f32,
    /// Each path in words.
    pub paths: Vec<String>,
    /// Whether "Plan the move" is offered for this epoch (an amber tag).
    pub plan_move: bool,
}

impl SetupView {
    /// The edge indicators of the epoch columns outside `first..=last` (the visible
    /// range, by column index): the left one and the right one.
    pub fn edges(&self, first: usize, last: usize) -> (Option<edge::Edge>, Option<edge::Edge>) {
        let cols: Vec<edge::Column> = self
            .epochs
            .iter()
            .map(|e| edge::Column {
                title: e.title.clone(),
                warn: e.warn.clone(),
            })
            .collect();
        edge::edges(&cols, first, last)
    }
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
    /// mr's lines shown with the address, or which keys can spend and when;
    /// verbatim from the library.
    pub lines: Vec<String>,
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
    /// mr's note beside dates on a test chain (UI §10.2: every guardrail with
    /// mr's text; `tip::TEST_CHAIN_NOTE`); empty on mainnet.
    pub dates_note: String,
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
                note: setup_note(s),
                // UI §5.1: ice is "funded"; the note says it in words.
                tone: if s.funded_members > 0 {
                    Tone::Ice
                } else {
                    Tone::Neutral
                },
            });
        }
        let (amount, u) = money(d.spending.sats);
        balances.push(BalanceCard {
            caption: texts::SPENDING_WALLET.to_owned(),
            amount,
            unit: u,
            note: texts::SPENDING_NOTE.to_owned(),
            // UI §5.1: amber is only for things the user must act on; the
            // excess above the ceiling is D-2's item.
            tone: Tone::Neutral,
        });
        if let Some(w) = d.waypoint {
            balances.push(BalanceCard {
                caption: texts::WAYPOINT_NOTE.to_owned(),
                amount: format::amount(w),
                unit: unit.to_owned(),
                note: String::new(),
                // D-2's waypoint item is the amber one.
                tone: Tone::Neutral,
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
            dates_note: if d.test_chain && d.dating().tip().is_some() {
                mr_codec::tip::TEST_CHAIN_NOTE.to_owned()
            } else {
                String::new()
            },
        }
    }
}

/// D-1's and the setup's note: its shape and funded members, and its state
/// when not live (pending U0).
fn setup_note(s: &SetupData) -> String {
    let note = texts::setup_note(&s.shape, s.funded_members);
    match s.state {
        SetupState::Live => note,
        SetupState::Retired => format!("{note} · {}", texts::RETIRED_TAG),
        SetupState::Compromised => format!("{note} · {}", texts::COMPROMISED_TAG),
    }
}

fn banner_item(a: &NextAction, d: &DashboardData) -> BannerItem {
    let mut text = banner_text(a, d.unit, d.dating());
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
        // Stand-in: "Move the excess" would take an address from Receive on a
        // setup that is not compromised; that needs plan A2 and M0c's hand-out,
        // which are not built, so the banner carries no action.
        NextAction::MoveExcess { excess } => {
            text = format!(
                "{} ({})",
                texts::MOVE_EXCESS,
                format::amount_with_unit(*excess, d.unit)
            );
            (String::new(), BannerAction::None, TagIcon::Arrow)
        }
        NextAction::Waypoint { .. } => (String::new(), BannerAction::None, TagIcon::Arrow),
        // TODO(plan A9): "mark it" and "it is spoiled" are A9's answers.
        NextAction::UnfinishedPlate { .. } => (String::new(), BannerAction::None, TagIcon::Warning),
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
            let (mut status, tone) = match &p.check {
                PlateCheck::Verified { on } => (texts::verified(on), Tone::Ice),
                PlateCheck::HeldBy { kit } => (texts::held_by(kit), Tone::Neutral),
                PlateCheck::RecheckDue { on } => (texts::verified(on), Tone::Amber),
            };
            if p.sealed {
                status = format!("{status} · {}", texts::IN_SEALED_BAG);
            }
            // A2's verdict, never derived here (review GUI-M1-R2-B M7).
            let action = match p.recheck {
                Recheck::None => String::new(),
                Recheck::TypedHere => texts::recheck_here(&p.name),
                Recheck::InSitting(l) => texts::check_in_sitting(l),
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

    let receive = receive_view(s.state, &s.receive);

    SetupView {
        name: s.name.clone(),
        note: setup_note(s),
        lead: texts::lead_line(s.lead_days),
        epochs,
        initial_epoch,
        plates,
        signers,
        signers_note,
        receive,
    }
}

/// A setup's Receive. The setup's state decides first: a compromised setup
/// has its Receive stopped and a retired one has left it, whatever `r` says,
/// so a stale hand-out can never show beside them (UI §7 step (0), §8.2;
/// review GUI-M1-R3 M2).
fn receive_view(state: SetupState, r: &ReceiveData) -> ReceiveView {
    let r = match state {
        SetupState::Compromised => &ReceiveData::Stopped,
        SetupState::Retired => &ReceiveData::Retired,
        SetupState::Live => r,
    };
    let view = |ready: bool, text: String, amber: bool| ReceiveView {
        ready,
        text,
        note: String::new(),
        lines: Vec::new(),
        actions: Vec::new(),
        amber,
    };
    match r {
        ReceiveData::Ready { handout_lines } => ReceiveView {
            lines: handout_lines.clone(),
            actions: vec![texts::SHOW_ON_SIGNER.to_owned()],
            ..view(true, String::new(), false)
        },
        ReceiveData::ConsentLinesNeeded => ReceiveView {
            actions: texts::CONSENT_LINES_ACTIONS
                .iter()
                .map(|s| (*s).to_owned())
                .collect(),
            ..view(false, texts::CONSENT_LINES_ASK.to_owned(), true)
        },
        ReceiveData::OpenMemberConfirm { who_and_when } => ReceiveView {
            lines: who_and_when.clone(),
            actions: vec![
                texts::CONFIRM_OPEN_MEMBER.to_owned(),
                texts::MOVE_TO_NEW_SETUP.to_owned(),
            ],
            ..view(false, texts::OPEN_MEMBER.to_owned(), true)
        },
        ReceiveData::LongestLeadOffer {
            mr_text,
            lead_days,
            handout_lines,
        } => ReceiveView {
            note: texts::longest_lead_offer(*lead_days),
            lines: handout_lines.clone(),
            actions: vec![
                texts::use_longest_lead(*lead_days),
                texts::MOVE_TO_NEW_SETUP.to_owned(),
            ],
            ..view(false, mr_text.clone(), true)
        },
        ReceiveData::Stopped => view(false, texts::SETUP_RECEIVE_STOPPED.to_owned(), true),
        ReceiveData::Retired => view(false, texts::SETUP_RETIRED.to_owned(), false),
        ReceiveData::HolderSitting { holder } => ReceiveView {
            note: texts::holder_way_out(holder),
            ..view(false, texts::receive_waits_for(holder), true)
        },
        ReceiveData::RegisterFirst => ReceiveView {
            actions: vec![texts::REGISTER_MEMBER.to_owned()],
            ..view(false, String::new(), true)
        },
        ReceiveData::Refused {
            mr_text, ways_out, ..
        } => ReceiveView {
            actions: ways_out.iter().map(|w| w.label().to_owned()).collect(),
            ..view(false, mr_text.clone(), true)
        },
    }
}

/// The lines for the paths whose coins can be spent before the epoch's own
/// lock (Brian 2026-12-04): "Heir 1 alone can spend from block 270,000, ..."
/// for each relative-lock path whose earliest coin opens before `opens`,
/// earliest first (equal heights keep the path order). Without an own lock
/// every relative path with coins counts. None for an epoch without coins.
fn earlier_deadlines(e: &EpochData, dating: Dating) -> Vec<String> {
    let mut found: Vec<(i64, &str)> = e
        .paths
        .iter()
        .filter_map(|p| match p.opening {
            Opening::Relative {
                earliest: Some(h), ..
            } if e.opens.is_none_or(|o| h < o) => Some((h, p.who.as_str())),
            _ => None,
        })
        .collect();
    found.sort_by_key(|(h, _)| *h);
    found
        .into_iter()
        .map(|(h, who)| texts::earlier_deadline(who, &format::when(h, dating)))
        .collect()
}

/// The warning an edge indicator carries for this epoch: for a column tagged Refresh soon,
/// Move soon or Open, the earliest heir deadline over its non-quorum paths (a relative
/// path's earliest coin, an absolute lock), who it is and how long is left. None for any
/// other tag, and with no node's tip (the tags are unknown then too).
fn epoch_warn(e: &EpochData, d: &DashboardData) -> Option<edge::Warn> {
    if !e.status.is_some_and(EpochStatus::is_amber) {
        return None;
    }
    let tip = d.dating().tip()?.height;
    let (h, who) = e
        .paths
        .iter()
        .filter_map(|p| match p.opening {
            Opening::Relative {
                earliest: Some(h), ..
            }
            | Opening::Absolute { height: h } => Some((h, p.who.as_str())),
            _ => None,
        })
        .min_by_key(|(h, _)| *h)?;
    let left = h - tip;
    Some(edge::Warn {
        left,
        text: texts::warned_deadline(who, left),
    })
}

fn epoch_view(e: &EpochData, largest: Sats, d: &DashboardData) -> EpochView {
    let amount = match e.sats {
        None => d.node_label.clone(),
        Some(0) => "—".to_owned(),
        Some(s) => format::amount_with_unit(s, d.unit),
    };
    let (date, height) = match e.opens {
        None => (String::new(), String::new()),
        // mr's `height_when` (review GUI-M1-R2-B M6); from the stored tip,
        // labelled "estimated, no node" (UI §4.2).
        Some(h) => (format::date_line(h, d.dating()), format::block(h)),
    };
    let earlier = earlier_deadlines(e, d.dating());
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
        refugium_words::dashboard::NO_COINS_2
    } else {
        &amount
    });
    if !height.is_empty() {
        a11y.push_str(refugium_words::dashboard::OPENS_2);
        a11y.push_str(&height);
        if !date.is_empty() {
            a11y.push_str(", ");
            a11y.push_str(&date);
        }
    }
    for line in &earlier {
        a11y.push_str(", ");
        a11y.push_str(line);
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
        earlier,
        warn: epoch_warn(e, d),
        bar,
        paths: e.paths.iter().map(|p| path_line(p, d.dating())).collect(),
        plan_move: e.status.is_some_and(EpochStatus::is_amber),
    }
}
