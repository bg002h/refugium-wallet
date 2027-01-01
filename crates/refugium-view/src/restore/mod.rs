//! Restore this round (plan lane D23, D23-4 and D23-5; UI spec §12.1): the
//! step rail, "What each field accepts", "Step 5, Check" with its state
//! table, and step 6's reading of the chain with the table "Step 6's run state" and
//! the session facts ([`watch`]). A pure model: the screens show what it
//! gives and forward the holder's edits; it reads no clock and has no timer
//! (the elapsed-time display takes the clock values it is given). Check
//! ([`check`]) runs on a thread the caller gives `mr_codec::par::STACK_BYTES`
//! of stack; step 6's run ([`run`]) on a worker thread. Each is a job of the
//! session's [`Node`] (§4.2.1 "One Core job at a time").
//!
//! What clears step 5's results (table "Step 6's run state"): an input change
//! of steps 2 to 4 (row E1), and, from the node's side, a Connect (row E25)
//! or a reply of row R1 to R4, R12 or R13 to any job (row E18), which
//! [`Node::results_epoch`] counts.
//!
//! This phase's STOPs (`design/agent-reports/gui-d23-4-stop-<n>.md`,
//! decided in `gui-d23-4-stops-decided.md`: 1 BOUND, 2 and 3 ratified by the
//! Brian 2026-10-21 ratification batch, 3(ii)'s no-card case switched to B,
//! FOLLOWUPS `gui-d23-4-provisional-stops`): 1 (the fixture of another wallet's
//! plate; no product code), 2 (`<n>` in "Line <n>" and "Entry <n>" counts
//! every line and entry shown, empty ones included) and 3 (a refused value
//! stays in its field as typed and is not sent; Check is disabled while one
//! is refused, with the first refusal's text, or no card line is given, with
//! "Check waits for the card: …", erratum D24-E11).

pub mod birth;
pub mod check;
pub mod config_dir;
pub mod device;
mod draft;
mod not_compared;
/// SPEC_no_trace 6.2: step 6's run on a node with a chain, and what it leaves in the model.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod nt_runs {
    include!("nt_runs.rs");
}
pub mod policy;
pub mod r2;
pub mod run;
mod scan;
pub use scan::MAX_SCAN_BYTES;
pub mod state;
pub mod texts;
pub(crate) mod ties;
mod watch;

use mr_codec::seatcheck::{self, SeatCheckArg};
use refugium_node::core::Core;
use refugium_node::job::JobKind;
use refugium_node::node::{Clock, Node, NodeState, Tip};
use refugium_node::reply::Reply;

pub use crate::create::{Gate, RailItem};
use crate::field_guard::{self, GuardedText};
use crate::mr_panel::{self, CallState, LegendContext, Shown};

pub use check::{
    CheckCall, CheckDone, NETWORK, RealApi, RestoreApi, mr_network, run_check, session_network,
};
pub use run::{Progress, RunCall, RunDone, run_watch, wallet_name};
pub use texts::*;
pub use watch::{Action, Amounts, Kept, Step6, Step6State, WatchStamp};

/// Which mr call a panel is from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    /// `api::verify`.
    Verify,
    /// `api::export`.
    Export,
}

/// One call's panel as step 5 shows it (§4.1.1 "Showing an `Outcome`").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallPanel {
    /// The call.
    pub call: Call,
    /// Its state, lead lines and panel.
    pub shown: Shown,
    /// The legend lines its panel names, Restore's (§12.1).
    pub legend: Vec<&'static str>,
    /// Its stdout lines, in order.
    pub stdout: Vec<String>,
}

/// Step 5's state (§12.1 "Step 5, Check").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step5State {
    /// No result: step 5 waits for Check (rows E1, E18, E25).
    WaitsForCheck,
    /// A Check runs (row E4): "mr is working. This can take a minute."
    Working,
    /// S5-1.
    Checked,
    /// S5-2 (amber).
    NotEveryTied,
    /// mr passed, but some of what was given, or the card itself, was compared
    /// with nothing (amber).
    NotEverythingCompared,
    /// S5-3.
    NothingToWatch,
    /// S5-4: §4.1.1's refusal or usage state, for export.
    ExportRefused(CallState),
    /// S5-5: §4.1.1's refusal or usage state, for verify; export not run.
    VerifyRefused(CallState),
}

impl Step5State {
    /// Whether the state is shown in amber: mr passed with a "but", whose line
    /// ([`VERIFY_PASSED_BUT`]) the screen repeats ([`Step5::lines`]).
    pub fn amber(self) -> bool {
        matches!(
            self,
            Step5State::NotEveryTied | Step5State::NotEverythingCompared
        )
    }

    /// Whether "Watch this setup" may follow it (row E5).
    pub fn watchable(self) -> bool {
        self == Step5State::Checked || self.amber()
    }
}

/// A Check that ended by row R10 or R14 (rows E24 and E34): its verify
/// panel, then the row's text; step 5 otherwise shows what it showed before
/// that Check was pressed (ruling PMD-7q).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Interrupted {
    /// This Check's verify panel.
    pub verify: CallPanel,
    /// Row R10's or R14's text.
    pub text: String,
}

/// What step 5 shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step5 {
    /// The state.
    pub state: Step5State,
    /// The text above the panels, for a state that has one of its own.
    pub text: Option<&'static str>,
    /// §4.1.1's lines before the panels of a refusal or usage state.
    pub lead: Vec<String>,
    /// This wallet's own line for each key plate that was made for another wallet
    /// ([`key_plate_of_another_wallet`]), though a plate names this one. Said before
    /// mr's lines.
    pub strays: Vec<String>,
    /// mr's lines an amber state repeats, verbatim, verify's last line last;
    /// before it every line of verify's that says a given value was not
    /// compared. Empty otherwise.
    pub lines: Vec<String>,
    /// In an amber state, this wallet's own line for the seats no key plate or
    /// key record was compared for ([`seats_not_compared`]).
    pub seats: Option<String>,
    /// "Set id": the first verify stdout line beginning `set id: `.
    pub set_id: Option<String>,
    /// "Card digest": the first verify stdout line beginning `card digest: `.
    pub card_digest: Option<String>,
    /// Each call's panel, verify's first.
    pub panels: Vec<CallPanel>,
    /// A Check ended by row R10 or R14 (rows E24, E34).
    pub interrupted: Option<Interrupted>,
}

/// A Check's result, as step 5 keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Results {
    inputs: check::Inputs,
    verify: check::Called,
    export: Option<check::Called>,
    /// The seats the card uses, with their seeds' letters, of a verify that passed.
    seats: Option<Vec<(u8, char)>>,
    /// What the key plates say of the wallet.
    ties: ties::PlateTies,
    /// The key plates that name only other wallets though a plate names this one, each by
    /// its entry's number at step 3.
    strays: Vec<usize>,
    /// The node's [`Node::results_epoch`] when they were taken.
    epoch: u64,
}

impl Results {
    /// The seats of the card mr compared no given key plate or key record for:
    /// a card that carries its keys passes without one. `None` when verify did
    /// not pass.
    fn seats_without_a_key(&self) -> Option<Vec<(u8, char)>> {
        let given = not_compared::seats_with_a_key(self.verify.stdout.iter().map(String::as_str));
        let mut seats = self.seats.clone()?;
        seats.retain(|(i, _)| !given.contains(i));
        Some(seats)
    }

    /// Whether nothing is to be said of what the key plates name.
    fn plates_are_right(&self) -> bool {
        self.ties == ties::PlateTies::Nothing && self.strays.is_empty()
    }

    /// Whether every seat of the card had its key plate or key record compared,
    /// and no given one was compared with nothing: a plate that names no wallet
    /// was not compared with this one, and one of another wallet is not right.
    fn every_key_compared(&self) -> bool {
        if !self.plates_are_right() {
            return false;
        }
        let Some(state) = self.verified_state() else {
            return false;
        };
        let lines = self.lines(state);
        self.seats_without_a_key().is_some_and(|s| s.is_empty())
            && !lines
                .split_last()
                .is_some_and(|(_, named)| not_compared::names_a_key(named))
    }

    /// mr can verify the supplied plates while still asking for a missing seat
    /// check, or pass with something compared with nothing. An ending this
    /// wallet does not know is never [`Step5State::Checked`], and neither is a
    /// pass with a seat whose key plate or key record was not compared.
    fn verified_state(&self) -> Option<Step5State> {
        if self.verify.code != 0 {
            return None;
        }
        let every_seat = self.seats_without_a_key()?.is_empty() && self.plates_are_right();
        match self.verify.stdout.last()?.as_str() {
            VERIFY_PASSED if every_seat => Some(Step5State::Checked),
            VERIFY_PASSED => Some(Step5State::NotEverythingCompared),
            line if only_filled(line) => Some(Step5State::NotEveryTied),
            line if line.starts_with(VERIFY_PASSED_BUT) => Some(Step5State::NotEverythingCompared),
            _ => None,
        }
    }

    /// [`Step5::seats`] of a Check that ended in `state`.
    fn seats_line(&self, state: Step5State) -> Option<String> {
        let seats = self.seats_without_a_key().filter(|_| state.amber())?;
        let named: Vec<String> = seats.iter().map(|(n, l)| seat_and_seed(n, l)).collect();
        let (last, first) = named.split_last()?;
        Some(if first.is_empty() {
            seat_not_compared(last)
        } else {
            seats_not_compared(&first.join(", "), last)
        })
    }

    /// [`Step5::strays`].
    fn stray_lines(&self) -> impl Iterator<Item = String> + '_ {
        self.strays.iter().map(|k| key_plate_of_another_wallet(*k))
    }

    /// Everything step 5 says in amber, in its order: that the key plates name
    /// no wallet, those of another wallet, the seats' line, then [`Self::lines`].
    /// What the screens after Watch repeat.
    fn amber_lines(&self, state: Step5State) -> Vec<String> {
        (self.ties == ties::PlateTies::NoWallet && state.amber())
            .then(|| KEY_PLATES_NAME_NO_WALLET.to_owned())
            .into_iter()
            .chain(self.stray_lines().filter(|_| state.amber()))
            .chain(self.seats_line(state))
            .chain(self.lines(state))
            .collect()
    }

    /// [`Step5::lines`] of a Check that ended in `state`: mr's, and its note on a
    /// wallet that the key plates name and that was not compared.
    fn lines(&self, state: Step5State) -> Vec<String> {
        let mut lines = self.mr_lines(state);
        if let ties::PlateTies::NotCompared(note) = &self.ties
            && state.amber()
            && !lines.contains(note)
        {
            lines.insert(0, note.clone());
        }
        lines
    }

    fn mr_lines(&self, state: Step5State) -> Vec<String> {
        match (state, self.verify.stdout.last()) {
            // mr's plain pass names nothing: the seats' line says what is missing.
            (_, Some(last)) if last == VERIFY_PASSED => Vec::new(),
            // So does mr's ending for seats with no plate, whose advice names
            // command-line flags: the seats' line stands for it. Where this
            // wallet has no seat to name, mr's line is shown.
            (_, Some(last))
                if no_plate_at_some_seat(last)
                    && self.seats_without_a_key().is_some_and(|s| !s.is_empty()) =>
            {
                Vec::new()
            }
            (s, Some(last)) if s.amber() => {
                let lines = self.verify.panel.lines().iter().map(|l| l.text.as_str());
                not_compared::with_last(lines, last)
            }
            _ => Vec::new(),
        }
    }
}

/// One plate or seat-check entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Entry {
    text: GuardedText,
}

/// The round's Restore, this session (nothing is stored).
#[derive(Debug, Default)]
pub struct RestoreModel {
    /// The wallet open here: another one for every item that is loaded or closed.
    wallet: refugium_node::identity::Identity,
    current: u8,
    card: GuardedText,
    digest: GuardedText,
    plates: Vec<Entry>,
    seat_checks: Vec<Entry>,
    /// Moves on every input change of steps 2 to 4 (row E1).
    generation: u64,
    results: Option<Results>,
    interrupted: Option<(check::Called, String, u64)>,
    checking: bool,
    /// Moves each time step 5's results are replaced (row E4's end).
    serial: u64,
    /// Step 6 and the session facts (`watch`).
    watch: watch::Watch,
    /// The kit notes of the finished setup that filled the inputs: where the
    /// title line gets a refuge's name. Dropped with any change of the card.
    kit_notes: Option<String>,
    /// Immutable reference at open. Scanner imports never become physical-check expectations.
    saved_reference: Option<std::sync::Arc<SavedPublicReference>>,
    /// Whether the card's later one-key paths are known to be heirs': a
    /// finished setup made from a preset (D24-E38). Dropped with the card.
    roles_known: bool,
    /// Walk-create F10: the held finish's born-in-sitting tip, with the card it was held with.
    held_born: Option<(refugium_node::node::Tip, Vec<String>)>,
    /// Create's finish (SP-4 item 3): the holder's own inputs, set aside while the fields above
    /// hold the finish's inputs read-only. Every save-load reader sees these, never the held ones.
    parked: Option<Box<Parked>>,
    /// Create's finish: why it watches nothing (a refused `record_plates`, T-EN-05,
    /// [`NOT_COMPARED_TEXT`]).
    finish_note: Option<String>,
    /// R2's discovery (MOH spec 5.1 R2).
    r2: r2::R2State,
    /// MOH code 1 as read at R3, whole.
    birth_line: Option<String>,
    /// The code 1 that the opened wallet's state brought: the same line in `birth_line` is
    /// nothing the holder gave in this sitting.
    state_birth_line: Option<String>,
    /// A code 1 read before this card came back with its state, when it was born earlier than
    /// the code 1 that state kept: it still says where payments can begin.
    earlier_birth_line: Option<String>,
    /// The card `birth_line` goes with: its whole strings, as [`plain`] writes them. `None`
    /// while no whole card has been beside that code 1.
    birth_card: Option<Vec<String>>,
    /// MOH R4's month (1 to 12, 0 for none) and year, as typed.
    month: (u8, String),
    /// MOH the wallet's `0x0012` state: read from a reopened file, or written at Watch.
    wallet_state: Option<state::WalletState>,
    /// MOH R5: the signing-device panel, while open.
    device: Option<device::DeviceWalk>,
    /// MOH R5's epoch, d(0), with the session tip and the card it was read at (spec 5.3 R5).
    device_epoch: Option<(refugium_node::node::Tip, Vec<String>, Option<u64>)>,
    /// MOH 5.3: this opening's one catch-up observation has been offered to a run.
    catch_up_done: bool,
    /// What went when another card was typed over its own.
    left: Option<Left>,
}

/// The state that belongs to a card another one was typed over: it comes back with that card, so a
/// slip of the hand never costs the wallet its birth, name and devices.
#[derive(Debug)]
struct Left {
    /// The card, as [`RestoreModel::card_values`] had it.
    card: Vec<String>,
    wallet_state: state::WalletState,
    birth_line: Option<String>,
    state_birth_line: Option<String>,
    earlier_birth_line: Option<String>,
    catch_up_done: bool,
    /// The name of its birth, empty when the state named none.
    name: String,
}

/// A card string as it is compared: without separators, in small letters.
fn plain(row: &str) -> String {
    mr_codec::codex32::strip_separators(row).to_ascii_lowercase()
}

/// Whether two lists of card strings are one card: the size of the letters, the separators and the
/// order of the parts say nothing.
fn same_card(a: &[String], b: &[String]) -> bool {
    let sorted = |card: &[String]| {
        let mut rows: Vec<String> = card.iter().map(|r| plain(r)).collect();
        rows.sort();
        rows
    };
    sorted(a) == sorted(b)
}

/// The whole card strings of the field, as [`plain`] writes them: not one still being typed.
fn whole_strings(card: &[String]) -> Vec<String> {
    card.iter()
        .filter(|r| mr_codec::codex32::unwrap(&mr_codec::codex32::strip_separators(r)).is_ok())
        .map(|r| plain(r))
        .collect()
}

/// Whether two whole card strings belong to one card: one string, or two of one set.
fn of_one_card(a: &str, b: &str) -> bool {
    let set = |s| {
        mr_codec::chunked::read_chunk(s)
            .ok()
            .map(|c| c.header.set_id)
    };
    a == b || set(a).is_some_and(|id| set(b) == Some(id))
}

/// The inputs of steps 2 to 4 the holder had when Create's finish took the fields over.
#[derive(Debug, Default)]
struct Parked {
    current: u8,
    kit_notes: Option<String>,
    roles_known: bool,
    card: GuardedText,
    digest: GuardedText,
    plates: Vec<Entry>,
    seat_checks: Vec<Entry>,
    birth_line: Option<String>,
    state_birth_line: Option<String>,
    earlier_birth_line: Option<String>,
    birth_card: Option<Vec<String>>,
    month: (u8, String),
    wallet_state: Option<state::WalletState>,
    catch_up_done: bool,
}

/// What Create's finish gives Restore (SP-4 item 3): the Minted card, its digest, its plates and
/// the Mint's seat checks, each as Restore's fields take them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldInputs {
    /// The card's strings.
    pub card: Vec<String>,
    /// The card's digest.
    pub digest: String,
    /// One value per plate, `@i=` kept.
    pub plates: Vec<String>,
    /// One value per seat check.
    pub seat_checks: Vec<String>,
    /// Walk-create F10: the approval's node tip when every seed was born in the sitting.
    pub born: Option<refugium_node::node::Tip>,
}

/// Immutable original public material of a saved finished wallet.
#[derive(Debug)]
pub struct SavedPublicReference {
    /// Original mint notes with recipient allocations.
    pub notes: String,
    /// Card and Restore entries recorded when the file was opened.
    pub inputs: HeldInputs,
}

fn call_panel(call: Call, c: &check::Called) -> CallPanel {
    let shown = Shown::new(c.code, c.panel.clone());
    let legend = c.panel.legend(LegendContext::Restore);
    CallPanel {
        call,
        shown,
        legend,
        stdout: c.stdout.clone(),
    }
}

fn first_with(lines: &[String], prefix: &str) -> Option<String> {
    lines
        .iter()
        .find_map(|l| l.strip_prefix(prefix))
        .map(str::to_owned)
}

/// Whether `v` begins `mk1` in either case.
fn begins_mk1(v: &str) -> bool {
    v.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("mk1"))
}

/// A leading `@`, a seat number and `=`: the text after the `=`.
fn after_seat_label(v: &str) -> Option<&str> {
    let rest = v.strip_prefix('@')?;
    let end = rest.find(|c: char| !c.is_ascii_digit())?;
    if end == 0 {
        return None;
    }
    rest[end..].strip_prefix('=')
}

enum PlateCheck {
    Empty,
    Plate(String),
    Refused(String),
}

/// §12.1 "What each field accepts" on plate entry `n` (1 first).
fn plate_check(n: usize, raw: &str) -> PlateCheck {
    let v = field_guard::value(raw);
    if v.is_empty() {
        return PlateCheck::Empty;
    }
    let body = after_seat_label(&v).unwrap_or(&v);
    if begins_mk1(body) {
        PlateCheck::Plate(v)
    } else if v.starts_with(mr_codec::seatkey::PREFIX) {
        let network = miniscript::bitcoin::NetworkKind::from(session_network().to_bitcoin());
        if mr_codec::seatkey::parse(&v)
            .is_ok_and(|lines| lines.iter().any(|line| line.xpub.network != network))
        {
            return PlateCheck::Refused(refugium_words::restore::key_entry(
                n,
                refugium_words::restore::DEVICE_KEY_MAIN_NETWORK,
            ));
        }
        match mr_codec::seatkey::as_record(&v, None, false, None) {
            Ok(record) => PlateCheck::Plate(record),
            // Only the card can distinguish an intentionally omitted fingerprint
            // from a cut line. Resolve it alongside the card on the mr worker.
            Err(mr_codec::seatkey::FAULT_CUT) => PlateCheck::Plate(v),
            Err(reason) => PlateCheck::Refused(refugium_words::restore::key_entry(n, reason)),
        }
    } else if device_shape(body) {
        match device_reason(body) {
            None => PlateCheck::Plate(joined_record(&v)),
            Some(why) => {
                PlateCheck::Refused(refugium_words::restore::device_key_refusal_entry(n, why))
            }
        }
    } else {
        PlateCheck::Refused(plate_refusal(n))
    }
}

/// A key record with the space after its `]` taken out: mr's parser reads the
/// record with it, `record_plates` does not.
pub(crate) fn joined_record(line: &str) -> String {
    line.split_once(']').map_or_else(
        || line.to_owned(),
        |(origin, key)| format!("{origin}]{}", key.trim_start()),
    )
}

/// Whether `body`, a value without its seat label, is meant as a key from a
/// signing device: it begins `[`, or it is an extended public key alone.
pub(crate) fn device_shape(body: &str) -> bool {
    body.starts_with('[')
        || ["xpub", "tpub"]
            .into_iter()
            .chain(crate::create::SLIP132)
            .any(|p| body.starts_with(p))
}

/// Why a key from a signing device does not read (RS-02's reason); `None` when
/// it reads. The first of these that holds is the reason.
pub(crate) fn device_reason(body: &str) -> Option<String> {
    use refugium_words::restore as words;
    let main = session_network() == mr_codec::api::Network::Main;
    // Another wallet's form, with or without brackets in front.
    let key = body
        .split_once(']')
        .map_or(body, |(_, key)| key.trim_start());
    if let Some(prefix) = crate::create::SLIP132.iter().find(|p| key.starts_with(**p)) {
        return Some(match (main, prefix.to_ascii_lowercase().as_str()) {
            // A test network's key in a wallet's own form.
            (true, "upub" | "vpub") => words::DEVICE_KEY_TEST_NETWORK.to_owned(),
            (true, _) => words::device_key_wallet_form_main(prefix),
            (false, _) => words::device_key_wallet_form(prefix),
        });
    }
    if !body.starts_with('[') {
        return Some(words::DEVICE_KEY_BARE.to_owned());
    }
    if body.ends_with(']') && key.is_empty() {
        return Some(words::DEVICE_KEY_MISSING.to_owned());
    }
    if key.starts_with("xpub") && !main {
        return Some(words::DEVICE_KEY_MAIN_NETWORK.to_owned());
    }
    if key.starts_with("tpub") && main {
        return Some(words::DEVICE_KEY_TEST_NETWORK.to_owned());
    }
    // The seat number only goes into the two beginnings cut off here.
    let refused = mr_codec::plates::parse_record(1, body).err()?.to_string();
    // Explain only refused records. Never join fragments or guess a key.
    if let Some((first, rest)) = key.split_once(char::is_whitespace)
        && first.starts_with(if main { "xpub" } else { "tpub" })
    {
        let rest = rest.trim_start();
        if device_shape(after_seat_label(rest).unwrap_or(rest)) {
            return Some(words::DEVICE_KEY_MULTIPLE.into());
        }
        // The key itself is whole: a name or a note stands behind it.
        if first.parse::<miniscript::bitcoin::bip32::Xpub>().is_ok() && !rest.is_empty() {
            return Some(words::DEVICE_KEY_TEXT_AFTER.into());
        }
        if !rest.is_empty()
            && rest
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c.is_whitespace())
        {
            return Some(words::DEVICE_KEY_SPACE.into());
        }
    }
    let refused = refused.strip_prefix("key 1: ").unwrap_or(&refused);
    let refused = refused
        .strip_prefix("not a `[fingerprint/path]xpub` record: ")
        .unwrap_or(refused);
    // not words: how four of mr's reasons begin. Each ends with advice for a
    // shell or for another person's path, so it has its own words.
    let own = [
        (
            // not words: mr's refusal line.
            "the record's xpub is at depth",
            words::DEVICE_KEY_OTHER_PATH,
        ),
        (
            // not words: mr's refusal line.
            "the record's path has no hardened step",
            words::DEVICE_KEY_NO_HARDENED_STEP,
        ),
        (
            // not words: mr's refusal line.
            "the brackets begin with an origin path",
            words::DEVICE_KEY_NO_FINGERPRINT,
        ),
        (
            "the path begins with `m/`",
            words::DEVICE_KEY_PATH_BEGINS_WITH_M,
        ),
    ];
    Some(
        own.iter()
            .find(|(begins, _)| refused.starts_with(begins))
            .map_or(refused, |(_, why)| why)
            .to_owned(),
    )
}

enum SeatCheckCheck {
    Empty,
    Value(SeatCheckArg),
    Refused(&'static str),
}

/// §12.1 "What each field accepts" on a seat-check entry: an entry holding
/// "`--seat-check " once (a kit-note line pasted whole) is cut to the text
/// after it, up to the next backtick or to the end of the entry; more than
/// once, or "=sc:" (either case) more than once, is refused; then surrounding
/// backticks and a leading `--seat-check `
/// stripped, then `seatcheck::parse`.
fn seat_check_check(raw: &str) -> SeatCheckCheck {
    const MARK: &str = "`--seat-check ";
    let v = field_guard::value(raw);
    if v.is_empty() {
        return SeatCheckCheck::Empty;
    }
    if v.matches(MARK).count() > 1 || v.to_ascii_lowercase().matches("=sc:").count() > 1 {
        return SeatCheckCheck::Refused(SEAT_CHECK_MANY);
    }
    if let Some((_, after)) = v.split_once(MARK) {
        let value = after.split('`').next().unwrap_or(after);
        return match seatcheck::parse(value) {
            Ok(a) => SeatCheckCheck::Value(a),
            Err(t) => SeatCheckCheck::Refused(t),
        };
    }
    let unquoted = v.trim_matches('`');
    let bare = unquoted.strip_prefix("--seat-check ").unwrap_or(unquoted);
    let extra = crate::create::finish::extra_plate_check(bare);
    match seatcheck::parse(extra.as_deref().unwrap_or(bare)) {
        Ok(a) => SeatCheckCheck::Value(a),
        Err(t) => SeatCheckCheck::Refused(t),
    }
}

impl RestoreModel {
    /// Public source for the open setup while its card and digest still match.
    pub fn saved_public_reference(&self) -> Option<&std::sync::Arc<SavedPublicReference>> {
        self.saved_reference.as_ref().filter(|r| {
            !self.held()
                && self.card_values() == r.inputs.card
                && self.digest_value().as_deref().unwrap_or_default() == r.inputs.digest
        })
    }

    /// Which wallet is open here: a new one with every item that is loaded or closed.
    pub fn wallet(&self) -> &refugium_node::identity::Identity {
        &self.wallet
    }

    /// A new Restore: step 1, no input, no result.
    pub fn new() -> Self {
        RestoreModel {
            current: 1,
            ..RestoreModel::default()
        }
    }

    // ---- the steps --------------------------------------------------------------

    /// Restore is opened: at step 1 (Node), skipped when the node is Synced
    /// (§12.1's step table).
    pub fn open(&mut self, node: &Node) {
        // A new opening searches again (MOH R2).
        self.r2 = r2::R2State::default();
        self.current = if node.state() == &NodeState::Synced {
            2
        } else {
            1
        };
    }

    /// MOH code 1 as read at R3, whole.
    pub fn birth_code(&self) -> Option<&str> {
        self.birth_line.as_deref()
    }

    /// The step shown.
    pub fn current_step(&self) -> u8 {
        self.current
    }

    /// Whether step `n` can be opened: every step can be revisited (§12.1).
    pub fn step_open(&self, n: u8) -> bool {
        (1..=6).contains(&n)
    }

    /// The flow's own Back (rows E2 and E3): the step before this one.
    pub fn back(&mut self) -> bool {
        self.current > 1 && self.open_step(self.current - 1)
    }

    /// Open step `n`, when it can be opened (row E2 or E3).
    pub fn open_step(&mut self, n: u8) -> bool {
        if self.step_open(n) {
            self.current = n;
            true
        } else {
            false
        }
    }

    /// The rail: steps 1 to 6.
    pub fn rail(&self) -> Vec<RailItem> {
        (1u8..=6)
            .map(|n| RailItem {
                number: n,
                numeral: n.to_string(),
                status: crate::create::RailStatus::None,
                title: STEP_TITLES[usize::from(n - 1)],
                open: self.step_open(n),
                current: self.current == n,
                reason: None,
            })
            .collect()
    }

    /// Input checkmarks describe the current verified inputs. Editing an input
    /// or invalidating the node session clears the verification result.
    pub fn rail_status(&self, node: &Node, n: u8) -> crate::create::RailStatus {
        use crate::create::RailStatus;
        let verified = self.results(node).and_then(Results::verified_state);
        let done = match n {
            1 => self.current_step() >= 2 && node.state() == &NodeState::Synced,
            2 => verified.is_some(),
            3 => self.results(node).is_some_and(Results::every_key_compared),
            4 => verified == Some(Step5State::Checked) && !self.seat_check_values().is_empty(),
            // No mark for a part: a pass that left a key plate out is not done.
            5 => {
                self.step5(node).state.watchable()
                    && self.results(node).is_some_and(Results::every_key_compared)
            }
            6 => self.amounts(node) == Amounts::Watching,
            _ => false,
        };
        if done {
            RailStatus::Done
        } else {
            RailStatus::None
        }
    }

    /// Whether step `n`'s Continue is enabled: step 4's is disabled while a
    /// seat check is refused (§12.1 "What each field accepts"); the others
    /// always are.
    pub fn continue_enabled(&self, n: u8) -> bool {
        match n {
            4 => (0..self.seat_checks.len()).all(|i| self.seat_check_refusal(i).is_none()),
            1..=3 => true,
            _ => false,
        }
    }

    /// Whether steps 2 to 4's fields may be edited: not while a job runs,
    /// with that job's line (§4.2.1 "One Core job at a time"; row E2).
    pub fn inputs_gate(&self, node: &Node) -> Gate {
        match node.job_line() {
            Some(line) => Gate::off(line),
            None if self.parked.is_some() => Gate::off(T_EN_04.to_owned()),
            None => Gate::on(),
        }
    }

    // ---- Create's finish ----------------------------------------------------------

    /// Create's finish gives Restore `h`: the fields of steps 2 to 4 hold it read-only
    /// ([`Self::inputs_gate`]) and the holder's own inputs wait, unseen by every save-load
    /// reader, until [`Self::release_held`] or a new input replaces them. Step 5 and 6's results
    /// go (row E1).
    pub fn hold(&mut self, h: HeldInputs) {
        if self.parked.is_none() {
            self.parked = Some(Box::new(Parked {
                current: self.current,
                kit_notes: self.kit_notes.take(),
                roles_known: self.roles_known,
                card: std::mem::take(&mut self.card),
                digest: std::mem::take(&mut self.digest),
                plates: std::mem::take(&mut self.plates),
                seat_checks: std::mem::take(&mut self.seat_checks),
                birth_line: self.birth_line.take(),
                state_birth_line: self.state_birth_line.take(),
                earlier_birth_line: self.earlier_birth_line.take(),
                birth_card: self.birth_card.take(),
                month: std::mem::take(&mut self.month),
                wallet_state: self.wallet_state.take(),
                catch_up_done: std::mem::take(&mut self.catch_up_done),
            }));
        }
        let text = |v: &str| {
            let mut g = GuardedText::default();
            g.edit(v);
            g
        };
        self.held_born = h.born.map(|t| (t, h.card.clone()));
        self.card = text(&h.card.join("\n"));
        self.digest = text(&h.digest);
        self.plates = h.plates.iter().map(|p| Entry { text: text(p) }).collect();
        self.seat_checks = h
            .seat_checks
            .iter()
            .map(|s| Entry { text: text(s) })
            .collect();
        self.kit_notes = None;
        self.roles_known = false;
        self.finish_note = None;
        self.raise_generation();
        self.results = None;
        self.interrupted = None;
        self.current = 5;
    }

    /// Whether the fields hold what Create's finish gave.
    pub fn held(&self) -> bool {
        self.parked.is_some()
    }

    /// The holder's own inputs come back, and the finish's note goes; the results go when the
    /// finish's inputs did.
    pub fn release_held(&mut self) {
        self.finish_note = None;
        self.held_born = None;
        if let Some(p) = self.parked.take() {
            self.card = p.card;
            self.digest = p.digest;
            self.plates = p.plates;
            self.seat_checks = p.seat_checks;
            self.birth_line = p.birth_line;
            self.state_birth_line = p.state_birth_line;
            self.earlier_birth_line = p.earlier_birth_line;
            self.birth_card = p.birth_card;
            self.month = p.month;
            self.wallet_state = p.wallet_state;
            self.catch_up_done = p.catch_up_done;
            self.current = p.current;
            self.kit_notes = p.kit_notes;
            self.roles_known = p.roles_known;
            self.raise_generation();
            self.results = None;
            self.interrupted = None;
        }
    }

    /// Create's finish watches nothing, with `note` as its reason (a refused `record_plates`,
    /// T-EN-05, [`NOT_COMPARED_TEXT`]).
    pub fn set_finish_note(&mut self, note: Option<String>) {
        self.finish_note = note;
    }

    /// Why Create's finish watches nothing, when it does not.
    pub fn finish_note(&self) -> Option<&str> {
        self.finish_note.as_deref()
    }

    fn changed(&mut self, before: &Option<check::Inputs>, refusals_before: bool) {
        let after = self.inputs();
        let refusals_after = self.first_refusal().is_some();
        if *before != after || refusals_before != refusals_after {
            // Row E1: steps 5 and 6's results cleared.
            self.raise_generation();
            self.results = None;
            self.interrupted = None;
        }
    }

    fn edit_with(&mut self, f: impl FnOnce(&mut RestoreModel) -> bool) -> bool {
        // Create's finish holds the fields read-only (T-EN-04).
        if self.parked.is_some() {
            return false;
        }
        let before = self.inputs();
        let refusals = self.first_refusal().is_some();
        let refused = f(self);
        self.changed(&before, refusals);
        refused
    }

    // ---- step 2 -------------------------------------------------------------------

    /// The holder edited Card strings. Returns whether the seed rule refused
    /// it (§4.6.1: the field is then empty).
    pub fn edit_card(&mut self, raw: &str) -> bool {
        self.kit_notes = None;
        self.roles_known = false;
        let before = self.card_values();
        let refused = self.edit_with(|m| m.card.edit(raw));
        let after = self.card_values();
        if !same_card(&after, &before) {
            if self.bring_back(None) {
                // The state is the card's in the field again.
            } else if let Some(state) = self.wallet_state.take() {
                // The state (birth, name, scan start, devices) is the card's before the edit.
                // Code 1 read before a first card is kept: no state is held then.
                let birth_line = self.birth_line.take();
                let state_birth_line = self.state_birth_line.take();
                let earlier_birth_line = self.earlier_birth_line.take();
                self.birth_card = None;
                let catch_up_done = std::mem::take(&mut self.catch_up_done);
                self.device = None;
                // What was left first is the opened wallet's: a state made for a card typed since
                // does not take its place.
                self.left.get_or_insert_with(|| Left {
                    card: before,
                    name: state
                        .birth
                        .as_ref()
                        .map(|b| b.name.clone())
                        .unwrap_or_default(),
                    wallet_state: state,
                    birth_line,
                    state_birth_line,
                    earlier_birth_line,
                    catch_up_done,
                });
            }
        }
        self.keep_code_1_with_its_card();
        refused
    }

    /// A code 1 stays with the card it was read with: it goes when the field is emptied or holds a
    /// whole card that has none of that card's strings. A string still being typed changes
    /// nothing. Called after each change of the card field or of the code 1.
    fn keep_code_1_with_its_card(&mut self) {
        let whole = whole_strings(&self.card_values());
        if let Some(card) = &self.birth_card
            && (self.card.text().trim().is_empty()
                || !whole.is_empty() && !whole.iter().any(|s| card.contains(s)))
        {
            self.birth_line = None;
            self.earlier_birth_line = None;
            self.birth_card = None;
        }
        if self.birth_line.is_some()
            && let Some(first) = whole.first()
        {
            // Only further strings of the same card join it: another card's string set beside
            // them does not.
            let card = self.birth_card.get_or_insert_with(|| vec![first.clone()]);
            for s in whole {
                if !card.contains(&s) && of_one_card(&card[0], &s) {
                    card.push(s);
                }
            }
        }
    }

    /// Give the card in the field its state back, when it is the one the state left with, whether it
    /// was typed or scanned. `birth` is a code 1 read with it, for a state that had none.
    fn bring_back(&mut self, birth: Option<String>) -> bool {
        let card = self.card_values();
        let Some(left) = self.left.take_if(|l| same_card(&l.card, &card)) else {
            return false;
        };
        self.wallet_state = Some(left.wallet_state);
        self.earlier_birth_line = birth
            .clone()
            .filter(|b| {
                left.birth_line
                    .as_ref()
                    .is_some_and(|own| state::born_before(b, own))
            })
            .or(left.earlier_birth_line);
        self.birth_line = left.birth_line.or(birth);
        self.state_birth_line = left.state_birth_line;
        // The code 1 is now this card's, whichever of the two it is.
        self.birth_card = None;
        self.catch_up_done = left.catch_up_done;
        self.device = None;
        true
    }

    /// The name of the wallet whose state went when another card was typed over its own (empty
    /// when the state named none); `None` once that card is typed again or another wallet is
    /// opened.
    pub fn left_name(&self) -> Option<&str> {
        self.left.as_ref().map(|l| l.name.as_str())
    }

    /// Card strings as the field holds it.
    pub fn card_field(&self) -> &GuardedText {
        &self.card
    }

    fn card_lines(&self) -> Vec<(usize, String)> {
        field_guard::line_values(self.card.text())
            .into_iter()
            .enumerate()
            .filter(|(_, v)| !v.is_empty())
            .map(|(i, v)| (i + 1, v))
            .collect()
    }

    fn card_line_ok(v: &str) -> bool {
        v.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("mr1"))
    }

    /// `card`: one value per line that begins `mr1`; a blank line is dropped
    /// and a refused line is not kept.
    pub fn card_values(&self) -> Vec<String> {
        self.card_lines()
            .into_iter()
            .filter(|(_, v)| Self::card_line_ok(v))
            .map(|(_, v)| v)
            .collect()
    }

    /// "Line <n> is not a card string …" for each line that does not begin
    /// `mr1` (STOP 2: `<n>` counts every line of the field).
    pub fn card_refusals(&self) -> Vec<String> {
        self.card_lines()
            .into_iter()
            .filter(|(_, v)| !Self::card_line_ok(v))
            .map(|(n, _)| card_line_refusal(n))
            .collect()
    }

    /// The holder edited Card digest. Returns whether the seed rule refused it.
    pub fn edit_digest(&mut self, raw: &str) -> bool {
        self.edit_with(|m| m.digest.edit(raw))
    }

    /// Card digest as the field holds it.
    pub fn digest_field(&self) -> &GuardedText {
        &self.digest
    }

    fn digest_digits(&self) -> String {
        field_guard::value(self.digest.text()).replace(' ', "")
    }

    /// `digest`: the 16 digits with no spaces, as typed in either case
    /// (`api::verify` lower-cases it); `None` when empty or refused.
    pub fn digest_value(&self) -> Option<String> {
        let d = self.digest_digits();
        (d.len() == 16 && d.bytes().all(|b| b.is_ascii_hexdigit())).then_some(d)
    }

    /// The digest's refusal text, when it is given and not 16 hex digits.
    pub fn digest_refusal(&self) -> Option<&'static str> {
        (!self.digest_digits().is_empty() && self.digest_value().is_none())
            .then_some(DIGEST_REFUSAL)
    }

    // ---- step 3 -------------------------------------------------------------------

    /// The plate entries, as their fields hold them.
    pub fn plates(&self) -> Vec<&GuardedText> {
        self.plates.iter().map(|e| &e.text).collect()
    }

    /// "Add another": the index of a new empty plate entry, or `usize::MAX` while held.
    pub fn add_plate(&mut self) -> usize {
        if self.held() {
            return usize::MAX;
        }
        self.plates.push(Entry::default());
        self.plates.len() - 1
    }

    /// The holder edited plate entry `i`. Returns whether the seed rule
    /// refused it.
    pub fn edit_plate(&mut self, i: usize, raw: &str) -> bool {
        if i >= self.plates.len() {
            return false;
        }
        self.edit_with(|m| m.plates[i].text.edit(raw))
    }

    /// Plate entry `i`'s refusal (STOP 2: entry `i + 1`, every entry counted).
    pub fn plate_refusal(&self, i: usize) -> Option<String> {
        match plate_check(i + 1, self.plates.get(i)?.text.text()) {
            PlateCheck::Refused(t) => Some(t),
            PlateCheck::Empty | PlateCheck::Plate(_) => None,
        }
    }

    /// `keys.keys`: one value per accepted entry, as typed; a key record without
    /// the space after its `]`.
    pub fn plate_values(&self) -> Vec<String> {
        self.plates
            .iter()
            .enumerate()
            .filter_map(|(i, e)| match plate_check(i + 1, e.text.text()) {
                PlateCheck::Plate(v) => Some(v),
                PlateCheck::Empty | PlateCheck::Refused(_) => None,
            })
            .collect()
    }

    // ---- step 4 -------------------------------------------------------------------

    /// The seat-check entries, as their fields hold them.
    pub fn seat_checks(&self) -> Vec<&GuardedText> {
        self.seat_checks.iter().map(|e| &e.text).collect()
    }

    /// "Add another": the index of a new empty seat-check entry, or `usize::MAX` while held.
    pub fn add_seat_check(&mut self) -> usize {
        if self.held() {
            return usize::MAX;
        }
        self.seat_checks.push(Entry::default());
        self.seat_checks.len() - 1
    }

    /// The holder edited seat-check entry `i`. Returns whether the seed rule
    /// refused it.
    pub fn edit_seat_check(&mut self, i: usize, raw: &str) -> bool {
        if i >= self.seat_checks.len() {
            return false;
        }
        self.edit_with(|m| m.seat_checks[i].text.edit(raw))
    }

    /// Seat-check entry `i`'s refusal: `seatcheck::parse`'s text, verbatim.
    pub fn seat_check_refusal(&self, i: usize) -> Option<String> {
        match seat_check_check(self.seat_checks.get(i)?.text.text()) {
            SeatCheckCheck::Refused(t) => Some(t.to_owned()),
            SeatCheckCheck::Empty | SeatCheckCheck::Value(_) => None,
        }
    }

    /// `seat_checks.seat_check`: one parsed value per accepted entry.
    pub fn seat_check_values(&self) -> Vec<SeatCheckArg> {
        self.seat_checks
            .iter()
            .filter_map(|e| match seat_check_check(e.text.text()) {
                SeatCheckCheck::Value(v) => Some(v),
                SeatCheckCheck::Empty | SeatCheckCheck::Refused(_) => None,
            })
            .collect()
    }

    // ---- the request --------------------------------------------------------------

    /// The first refusal of steps 2 to 4, in their order (STOP 3's reason).
    pub fn first_refusal(&self) -> Option<String> {
        if let Some(r) = self.card_refusals().into_iter().next() {
            return Some(r);
        }
        if let Some(r) = self.digest_refusal() {
            return Some(r.to_owned());
        }
        if let Some(r) = (0..self.plates.len()).find_map(|i| self.plate_refusal(i)) {
            return Some(r);
        }
        (0..self.seat_checks.len()).find_map(|i| self.seat_check_refusal(i))
    }

    /// Steps 2 to 4's request values, when they fill a request: at least one
    /// card line and no refused value (§4.1.1 "A request the GUI cannot fill
    /// that way is not sent"; STOP 3).
    fn inputs(&self) -> Option<check::Inputs> {
        let card = self.card_values();
        if card.is_empty() || self.first_refusal().is_some() {
            return None;
        }
        Some(check::Inputs {
            card,
            digest: self.digest_value(),
            keys: self.plate_values(),
            seat_checks: self.seat_check_values(),
        })
    }

    /// The request `api::verify` gets, when the inputs fill one.
    pub fn verify_request(&self) -> Option<mr_codec::api::VerifyRequest> {
        self.inputs().map(|i| i.verify_request())
    }

    /// The request `api::export` gets at `tip`, when the inputs fill one.
    pub fn export_request(&self, tip: Tip) -> Option<mr_codec::api::ExportRequest> {
        self.inputs().map(|i| i.export_request(tip))
    }

    // ---- step 5 -------------------------------------------------------------------

    /// Check's gate: while a job runs, that job's line; otherwise disabled
    /// with "Check waits for a synced node (Node: <state>)." while the node is
    /// not Synced; otherwise disabled while the inputs fill no request
    /// (STOP 3, with the first refusal's text, or with no card line
    /// "Check waits for the card: …", erratum D24-E11).
    pub fn check_gate(&self, node: &Node) -> Gate {
        if let Some(line) = node.job_line() {
            return Gate::off(line);
        }
        if node.state() != &NodeState::Synced {
            return Gate::off(check_waits(node.state().name()));
        }
        if self.inputs().is_none() {
            return match self.first_refusal() {
                Some(r) => Gate::off(r),
                None => Gate::off(CHECK_WAITS_CARD),
            };
        }
        Gate::on()
    }

    /// Start a Check job (row E4): it holds the job lock until
    /// [`Self::finish_check`].
    pub fn begin_check(&mut self, node: &mut Node) -> Result<CheckCall, Gate> {
        let gate = self.check_gate(node);
        if !gate.enabled {
            return Err(gate);
        }
        let Some(inputs) = self.inputs() else {
            return Err(gate);
        };
        let ticket = node
            .begin_job(JobKind::Check)
            .map_err(|_| self.check_gate(node))?;
        self.checking = true;
        Ok(CheckCall {
            ticket,
            inputs,
            generation: self.generation,
        })
    }

    /// A Check job ended: the node takes its end (row N6 and the session
    /// tip), and step 5 its result (rows E4, E18, E24, E34).
    pub fn finish_check(&mut self, node: &mut Node, done: CheckDone) {
        let reply = done.end.reply.clone();
        node.finish_job(done.ticket, done.end);
        self.checking = false;
        if done.generation != self.generation {
            // The inputs changed while it ran: no result (a defence; the
            // inputs are disabled while a job runs).
            return;
        }
        match reply {
            // Row E18: no result; the node's results epoch has moved.
            Some(Reply::NotReachable { .. }) => {
                self.results = None;
                self.interrupted = None;
            }
            // Rows E24 and E34: verify's panel, then the row's text; step 5
            // keeps its state and results from before this Check.
            Some(r) => {
                self.interrupted = Some((
                    done.verify,
                    r.text().unwrap_or_default(),
                    node.results_epoch(),
                ));
            }
            None => {
                self.interrupted = None;
                self.serial += 1;
                // The values checked are the entries that are not empty (`plate_values`).
                let entries: Vec<usize> = (1..=self.plates.len())
                    .filter(|n| {
                        let text = self.plates[n - 1].text.text();
                        matches!(plate_check(*n, text), PlateCheck::Plate(_))
                    })
                    .collect();
                let page = |k: &usize| entries.get(k - 1).copied().unwrap_or(*k);
                self.results = Some(Results {
                    inputs: done.inputs,
                    verify: done.verify,
                    export: done.export,
                    seats: done.seats,
                    strays: done.ties.strays.iter().map(page).collect(),
                    ties: done.ties.said,
                    epoch: node.results_epoch(),
                });
            }
        }
    }

    /// Press Check and run its job on this thread (which the caller gives
    /// `STACK_BYTES` of stack).
    pub fn check(
        &mut self,
        node: &mut Node,
        core: &mut dyn Core,
        clock: &dyn Clock,
        api: &dyn RestoreApi,
    ) -> Result<(), Gate> {
        let call = self.begin_check(node)?;
        let done = run_check(call, core, clock, api);
        self.finish_check(node, done);
        Ok(())
    }

    fn results(&self, node: &Node) -> Option<&Results> {
        self.results
            .as_ref()
            .filter(|r| r.epoch == node.results_epoch())
    }

    fn state_of(r: &Results) -> Step5State {
        if r.verify.code != 0 {
            return Step5State::VerifyRefused(CallState::of_code(r.verify.code));
        }
        // mr's verify refuses these itself; nothing goes on without it.
        if r.ties == ties::PlateTies::Wrong {
            return Step5State::VerifyRefused(CallState::Refused);
        }
        let Some(tied) = r.verified_state() else {
            return Step5State::VerifyRefused(CallState::Usage);
        };
        match &r.export {
            None => Step5State::WaitsForCheck,
            Some(e) if e.code != 0 => Step5State::ExportRefused(CallState::of_code(e.code)),
            Some(e) if e.descriptors.is_empty() => Step5State::NothingToWatch,
            Some(_) => tied,
        }
    }

    /// The export was refused and the Check had no key plate to give it.
    fn needs_plates(r: &Results) -> bool {
        r.inputs.keys.is_empty() && matches!(Self::state_of(r), Step5State::ExportRefused(_))
    }

    /// What step 5 shows.
    pub fn step5(&self, node: &Node) -> Step5 {
        let interrupted = self
            .interrupted
            .as_ref()
            .filter(|(_, _, epoch)| *epoch == node.results_epoch())
            .map(|(v, text, _)| Interrupted {
                verify: call_panel(Call::Verify, v),
                text: text.clone(),
            });
        let mut s = Step5 {
            state: Step5State::WaitsForCheck,
            text: None,
            lead: Vec::new(),
            strays: Vec::new(),
            lines: Vec::new(),
            seats: None,
            set_id: None,
            card_digest: None,
            panels: Vec::new(),
            interrupted: if self.checking { None } else { interrupted },
        };
        if self.checking {
            s.state = Step5State::Working;
            s.text = Some(mr_panel::WORKING);
            return s;
        }
        let Some(r) = self.results(node) else {
            return s;
        };
        s.state = Self::state_of(r);
        if !matches!(s.state, Step5State::VerifyRefused(_)) {
            s.strays = r.stray_lines().collect();
        }
        s.lines = r.lines(s.state);
        s.seats = r.seats_line(s.state);
        s.set_id = first_with(&r.verify.stdout, SET_ID_PREFIX);
        s.card_digest = first_with(&r.verify.stdout, CARD_DIGEST_PREFIX);
        s.panels.push(call_panel(Call::Verify, &r.verify));
        // With no key plate mr's export refuses and names command-line flags: say what to
        // type instead (rw-walkd-open-in-restore-no-plates).
        if Self::needs_plates(r) {
            s.lead = vec![refugium_words::restore::EXPORT_WAITS_KEYS.to_owned()];
            return s;
        }
        if let Some(e) = &r.export {
            s.panels.push(call_panel(Call::Export, e));
        }
        let no_wallet = r.ties == ties::PlateTies::NoWallet;
        s.text = match s.state {
            Step5State::NotEveryTied if no_wallet => Some(match s.lines.split_last() {
                _ if s.seats.is_some() => NO_WALLET_NOT_TIED_SEATS_TEXT,
                Some((_, named)) if !named.is_empty() => NO_WALLET_NOT_TIED_NOT_COMPARED_TEXT,
                _ => NO_WALLET_NOT_TIED_TEXT,
            }),
            Step5State::NotEverythingCompared if no_wallet => Some(if s.lines.is_empty() {
                KEY_PLATES_NAME_NO_WALLET
            } else {
                NO_WALLET_NOT_COMPARED_TEXT
            }),
            Step5State::Checked => Some(CHECKED_TEXT),
            Step5State::NotEveryTied => Some(match s.lines.split_last() {
                _ if s.seats.is_some() || !s.strays.is_empty() => NOT_TIED_SEATS_TEXT,
                Some((_, named)) if not_compared::names_a_key(named) => NOT_TIED_NOT_EVERY_KEY_TEXT,
                Some((_, named)) if !named.is_empty() => NOT_TIED_NOT_COMPARED_TEXT,
                _ => NOT_TIED_TEXT,
            }),
            Step5State::NotEverythingCompared if s.lines.is_empty() || !s.strays.is_empty() => {
                Some(NOT_EVERY_KEY_TEXT)
            }
            Step5State::NotEverythingCompared => Some(NOT_COMPARED_TEXT),
            Step5State::NothingToWatch => Some(NOTHING_TEXT),
            _ => None,
        };
        let failing = match s.state {
            Step5State::VerifyRefused(_) => s.panels.first(),
            Step5State::ExportRefused(_) => s.panels.get(1),
            _ => None,
        };
        if let Some(p) = failing {
            // A code-0 verify held as usage (above) shows the usage text.
            s.lead = match s.state {
                Step5State::VerifyRefused(CallState::Usage)
                | Step5State::ExportRefused(CallState::Usage) => {
                    vec![mr_panel::USAGE_TEXT.to_owned()]
                }
                _ => p.shown.lead().to_vec(),
            };
        }
        if r.ties == ties::PlateTies::Wrong {
            s.lead.insert(0, KEY_PLATES_NOT_OF_ONE.to_owned());
        }
        s
    }

    /// "Watch this setup" (step 5's Continue and step 6's button, row E5):
    /// while a job runs, that job's line; enabled on Checked and the two amber
    /// states ([`Step5State::amber`]) while the node is Synced, unless the session
    /// watches another setup (row E29, the one-setup text); after a refusal,
    /// disabled with §4.1.1's reason.
    pub fn watch_gate(&self, node: &Node) -> Gate {
        let s = self.step5(node);
        if let Some(line) = node.job_line() {
            return Gate::off(line);
        }
        // Create's finish watches its held inputs only on Checked (SP-4 item 3, D1b Q2).
        if self.parked.is_some() && s.state.amber() {
            return Gate {
                enabled: false,
                reason: None,
            };
        }
        if s.state.watchable() && node.state() == &NodeState::Synced {
            return match (self.watch.session_setup(), s.set_id.as_deref()) {
                (_, None) => Gate {
                    enabled: false,
                    reason: None,
                },
                (Some(setup), Some(id)) if setup != id => {
                    Gate::off(one_setup_text(&setup.chars().take(8).collect::<String>()))
                }
                // The node is Synced here, so its median time decides, not the clock.
                _ => self.month_refusal(node, 0).map_or_else(Gate::on, Gate::off),
            };
        }
        match s.state {
            // No mr text is shown to correct; step 5 says to type the key plates.
            Step5State::ExportRefused(_) if self.results(node).is_some_and(Self::needs_plates) => {
                Gate {
                    enabled: false,
                    reason: None,
                }
            }
            Step5State::VerifyRefused(CallState::Refused)
            | Step5State::ExportRefused(CallState::Refused) => Gate::off(mr_panel::REFUSED_REASON),
            _ => Gate {
                enabled: false,
                reason: None,
            },
        }
    }
}

#[test]
fn release_restores_the_original_step_notes_and_roles_after_two_holds() {
    let mut model = RestoreModel::new();
    model.current = 3;
    model.kit_notes = Some("previous kit".to_owned());
    model.roles_known = true;
    for label in ["first", "replacement"] {
        model.hold(HeldInputs {
            card: vec![label.to_owned()],
            digest: String::new(),
            plates: vec![],
            seat_checks: vec![],
            born: None,
        });
        let counts = (model.plates.len(), model.seat_checks.len());
        assert_eq!(model.add_plate(), usize::MAX);
        assert_eq!(model.add_seat_check(), usize::MAX);
        assert_eq!((model.plates.len(), model.seat_checks.len()), counts);
        assert!(model.kit_notes.is_none());
        assert!(!model.roles_known);
        model.current = 6;
    }
    model.release_held();
    assert_eq!(model.current_step(), 3);
    assert_eq!(model.kit_notes.as_deref(), Some("previous kit"));
    assert!(model.roles_known);
}

#[test]
fn a_draft_saved_while_a_finish_holds_keeps_the_holders_step() {
    let step = |m: &RestoreModel| {
        m.to_draft()
            .iter()
            .find(|r| r.kind == crate::saveload::format::KIND_STEP)
            .map(|r| r.data.clone())
    };
    let mut model = RestoreModel::new();
    model.current = 3;
    model.hold(HeldInputs {
        card: vec!["created".to_owned()],
        digest: String::new(),
        plates: vec![],
        seat_checks: vec![],
        born: None,
    });
    assert_eq!(model.current_step(), 5);
    assert_eq!(step(&model), Some(vec![3]));
}
