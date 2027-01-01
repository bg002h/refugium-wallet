//! The dashboard's grid body (design/SPEC_grid.md): cells, states, texts, layout, orders and
//! banners as pure functions of the latest read (GR-21 item 11). No clock, no file, no node: the
//! read, the tip and the epoch answers come in as arguments.

#![allow(missing_docs)] // the fields are named by GR-2 and listed in the doc of their type

pub mod banner;
pub mod layout;
mod locked;
pub mod order;
pub mod settings;
pub mod texts;

use crate::balance::FirstEpoch;
use crate::epoch::{EpochValues, Kind};
use crate::wallet::label::date_can_come_first;
use crate::wallet::{Lock, PartKind, Passed, Reading, read_label};

/// One counted output of a wallet of the grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridCoin {
    /// Median time of the block before confirmation, if read.
    pub before: Option<u64>,
    /// Its amount in satoshis.
    pub sats: u64,
    /// Its confirmations (0 = unconfirmed).
    pub confirmations: u64,
    /// Its transaction id (hex).
    pub txid: String,
    /// Its output index.
    pub vout: u32,
    /// The time of the block that holds it (Unix seconds), when Core gave it.
    pub time: Option<u64>,
}

/// One receive member (e, s) of shape k, with its label and counted outputs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridWallet {
    /// Receive descriptor of this member.
    pub descriptor: String,
    /// The refuge's shape number.
    pub k: usize,
    /// The epoch.
    pub e: u64,
    /// The slot (0 is wallet (k, e), above 0 a hidden variant).
    pub s: usize,
    /// The member's receive label.
    pub label: String,
    /// Its counted outputs.
    pub coins: Vec<GridCoin>,
}

/// The latest read with amounts, as the grid takes it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridRead {
    /// `<R>` by shape number k.
    pub refuges: Vec<String>,
    /// Every receive member of every shape, in the export's order.
    pub wallets: Vec<GridWallet>,
    /// The tip, d(k) and o(k) of the read (SP-7).
    pub epochs: EpochValues,
    /// The set id as mr prints it: the settings file's key (GR-21 item 6); empty keeps nothing.
    pub set_id: String,
    /// Every coin the node counts is in `wallets`: Core's total agrees with the members' total
    /// and every funded member has a place. `false` for a default read.
    pub complete: bool,
    /// Whether the card's roles are known (the plain line's words).
    pub roles_known: bool,
}

/// The opening path of a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Path {
    /// F comes from an epoch date (also on a tie).
    Date,
    /// F comes from a wait.
    Wait,
}

/// A cell's tag (GR-5.4): one at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag {
    Empty,
    OpenToHeir,
    MoveSoon,
    RefreshSoon,
    Funded,
    OpenNow,
}

impl Tag {
    /// A state to act on. The one source of a cell's warning colour: its tag, balance bar,
    /// timeline mark and wait ring all follow it (B1).
    pub fn warns(self) -> bool {
        matches!(self, Tag::OpenToHeir | Tag::MoveSoon | Tag::RefreshSoon)
    }
}

/// The first coins of a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct First {
    /// F, the smallest opening height.
    pub f: u64,
    /// L = F - blocks.
    pub l: i64,
    /// The slot of a wallet that holds a first coin.
    pub slot: usize,
    /// The opening path.
    pub path: Path,
    /// When the coin opens (Unix seconds), when that wait counts time: `f` then only places it,
    /// at 600 seconds a block.
    pub timed: Option<u64>,
}

/// A calendar cell's date and placement height (GR-2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Calendar {
    /// `<DATE>` as mr printed it.
    pub date: String,
    /// Hp, the placement height.
    pub hp: i64,
}

/// What a refuge's epoch axis is (GR-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    /// Epoch dates are block heights (or the refuge has none).
    Blocks,
    /// Wallet (k, 0) has a time-lock epoch date.
    TimeLock,
    /// Every part of wallet (k, 0)'s label ends ` any time`.
    NoLock,
}

/// One cell (k, e).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    /// Locked wallet state, with no move or heir suggestion.
    pub locked_hover: Option<Vec<String>>,
    /// Locked, and every path with a wait has a block or a date too: the wait alone opens nothing.
    pub wait_has_date: bool,
    pub k: usize,
    pub e: u64,
    /// Every counted output of every wallet of the cell, in satoshis.
    pub amount: u64,
    /// Of which with 0 confirmations.
    pub unconfirmed: u64,
    /// The sum of the variant wallets' (slot above 0) counted outputs.
    pub variant_amount: u64,
    /// The variant wallets holding coins.
    pub variant_count: usize,
    pub funded: bool,
    /// The cell's first coins; none for an empty cell, a calendar cell or no opening.
    pub first: Option<First>,
    /// The SP-2 kind; none when d(k) or o(k) is refused.
    pub kind: Option<Kind>,
    /// The epoch date H of wallet (k, e).
    pub epoch_date: Option<i64>,
    pub calendar: Option<Calendar>,
    /// A cell with no opening (GR-5.4).
    pub no_opening: bool,
    /// The opening known of a cell where one heir's wait could not be counted (then `first` is
    /// none): the coins open there at the latest.
    pub at_latest: Option<u64>,
    pub tag: Option<Tag>,
    /// The opening height of a coin confirmed in the next block (`<NEW WHEN>`, GR-2), by wallet (k, e).
    pub new_opening: Option<u64>,
    /// Wallet (k, e)'s label reading (slot 0), for the cell's texts.
    pub reading: Option<Reading>,
    /// The oldest confirmed coin's wait-only opening (h + N) when the first coins have none
    /// because a calendar floor is ahead (T-GR-115's `<OLDEST WHEN>`).
    pub oldest_open: Option<u64>,
    /// N of the first coins: the smallest N among the wallets that hold them (GR-6, ruling Q2).
    pub first_n: Option<u64>,
    /// Some heir of a wallet of the cell holding coins waits beside a block or date (SP-2): epoch e being open does not open its coins
    /// (GR-5.4, rw#155 class B s1 I-2).
    pub floored: bool,
    /// Move forward has a target (GR-5.4): d(k) is an epoch and the read lists wallet (k, t).
    pub move_target: bool,
    /// The epoch is open and its calendar date (its calendar floor, when it has no such date) is
    /// reached: only then does a text say the date is past.
    pub calendar_reached: bool,
    /// The epoch is open and its calendar floor is reached.
    pub floor_reached: bool,
    /// The epoch is open and a date its label names is reached (or it names none): the kind alone
    /// never says the epoch opened (rw-open-kind-claims-anchor-only).
    pub date_reached: bool,
    /// Who the cell's sentences name, when somebody else can spend its wait wallet now.
    pub who: Option<CellWho>,
    /// The calendar date (or calendar floor) of a funded wait cell when it is still ahead and
    /// epoch e is inside the lead, or open by its height alone. The date can open the coins
    /// before `first`, which counts heights only, so the cell says Move soon.
    pub soon_date: Option<Calendar>,
}

/// The names in the sentences of a wait cell that somebody else can spend from now
/// ([`crate::wallet::others`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellWho {
    /// One line per path open now: "Heir 1: any time".
    pub open: Vec<String>,
    /// Who the first coins open to.
    pub first: String,
    /// Who a coin confirmed in the next block opens to first.
    pub next: String,
    /// Who the wait is for.
    pub wait: String,
    /// Who the epoch's calendar date is for.
    pub calendar: String,
    /// Everyone who has to wait.
    pub later: String,
}

/// The wait ring of a wait cell (GR-6).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    /// The filled arc as a fraction of a turn, from 12 o'clock clockwise; none draws no arc.
    pub arc: Option<f64>,
    /// `amber-500` when the cell's tag warns, else `ice-300`.
    pub amber: bool,
}

impl Cell {
    /// The stopwatch's ring; none for a date cell (it draws a calendar page, no ring).
    pub fn ring(&self) -> Option<Ring> {
        let wait = self.reading.as_ref().is_some_and(|r| r.is_wait);
        if !wait {
            return None;
        }
        let amber = self.warns();
        let none = Some(Ring { arc: None, amber });
        if self.kind.is_none() || !self.funded || self.no_opening || self.soon_date.is_some() {
            return none;
        }
        match self.first {
            Some(f) if f.l <= 0 => none,
            Some(f) => Some(Ring {
                arc: self
                    .first_n
                    .filter(|n| *n > 0)
                    .map(|n| (f.l as f64 / n as f64).clamp(0.0, 1.0)),
                amber,
            }),
            None if self.unconfirmed == self.amount => Some(Ring {
                arc: Some(1.0),
                amber,
            }),
            None => none,
        }
    }

    /// The cell's state is one to act on ([`Tag::warns`]).
    pub fn warns(&self) -> bool {
        self.tag.is_some_and(Tag::warns)
    }
}

impl Cell {
    /// Due: L at most 0 (GR-2).
    pub fn due(&self) -> bool {
        self.first.is_some_and(is_due)
    }

    /// Soon: 0 < L < S (GR-2).
    pub fn soon(&self) -> bool {
        self.first.is_some_and(is_soon)
    }
}

/// Due: L at most 0 (GR-2); the one predicate of `Cell::due` and `tag_of`.
fn is_due(f: First) -> bool {
    f.l <= 0
}

/// Soon: 0 < L < S (GR-2); the one predicate of `Cell::soon` and `tag_of`.
fn is_soon(f: First) -> bool {
    f.l > 0 && f.l < lead_blocks()
}

/// S = `Lead::from_days(180).blocks`, mr's own conversion of the 180-day lead (GR-21 item 1).
pub fn lead_blocks() -> i64 {
    mr_codec::eval::Lead::from_days(crate::epoch::LEAD_DAYS).blocks
}

/// One refuge's row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub k: usize,
    pub name: String,
    pub axis: Axis,
    /// Every cell, in epoch order.
    pub cells: Vec<Cell>,
    /// The sum of the row's cell amounts over every epoch (`<ROW TOTAL>`).
    pub total: u64,
    /// d(k) and o(k) of the read.
    pub d: FirstEpoch,
    pub o: FirstEpoch,
    /// d(k) or o(k) is refused (T-GR-13).
    pub refused: bool,
    /// A wait refuge: wallet (k, d(k)), or (k, 0) without d(k), is a wait wallet (GR-4.3).
    pub wait_refuge: bool,
    /// The refuge's first delta H(e+1) - H(e) in blocks (a time lock's counted at 600 s a block).
    pub delta: Option<i64>,
}

/// The grid model of one read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grid {
    pub rows: Vec<Row>,
    pub blocks: u64,
    pub mediantime: u64,
}

impl Grid {
    /// The cell (k, e), when the read has a member for it.
    pub fn cell(&self, k: usize, e: u64) -> Option<&Cell> {
        self.rows
            .iter()
            .find(|r| r.k == k)?
            .cells
            .iter()
            .find(|c| c.e == e)
    }

    /// Refuge k's row.
    pub fn row(&self, k: usize) -> Option<&Row> {
        self.rows.iter().find(|r| r.k == k)
    }

    /// Build the model of `read`.
    pub fn build(read: &GridRead) -> Grid {
        let blocks = read.epochs.blocks;
        let mut rows = vec![];
        let count = read
            .wallets
            .iter()
            .map(|w| w.k + 1)
            .max()
            .unwrap_or(0)
            .max(read.refuges.len());
        for k in 0..count {
            let mut epochs: Vec<u64> = read
                .wallets
                .iter()
                .filter(|w| w.k == k)
                .map(|w| w.e)
                .collect();
            epochs.sort_unstable();
            epochs.dedup();
            let d_k = read.epochs.d.get(k).cloned().unwrap_or(FirstEpoch::None);
            let cells: Vec<Cell> = epochs
                .iter()
                .map(|e| {
                    let mut c = build_cell(read, k, *e);
                    // Move forward has a target (GR-5.4): d(k) is an epoch and the read lists wallet (k, t).
                    c.move_target = crate::balance::listed_move(
                        *e,
                        &d_k,
                        read.epochs.limit.get(k).copied().flatten(),
                        |t| {
                            read.wallets
                                .iter()
                                .any(|w| w.k == k && w.e == t && w.s == 0)
                        },
                    );
                    c
                })
                .collect();
            let total = cells.iter().fold(0u64, |t, c| t.saturating_add(c.amount));
            let axis = axis_of(read, k);
            let d = d_k;
            let o = read.epochs.o.get(k).cloned().unwrap_or(FirstEpoch::None);
            let refused =
                matches!(d, FirstEpoch::Refused(_)) || matches!(o, FirstEpoch::Refused(_));
            let is_wait_at = |e: u64| {
                read.wallets
                    .iter()
                    .find(|w| w.k == k && w.e == e && w.s == 0)
                    .and_then(reading_of)
                    .is_some_and(|r| r.is_wait)
            };
            let wait_refuge = match d {
                FirstEpoch::Epoch(x) => is_wait_at(x),
                _ => is_wait_at(0),
            };
            rows.push(Row {
                k,
                name: read.refuges.get(k).cloned().unwrap_or_default(),
                axis,
                delta: delta_of(read, k, axis, &epochs),
                cells,
                total,
                d,
                o,
                refused,
                wait_refuge,
            });
        }
        Grid {
            rows,
            blocks,
            mediantime: read.epochs.mediantime,
        }
    }
}

// ---------------------------------------------------------------- reading --

fn reading_of(w: &GridWallet) -> Option<Reading> {
    read_label(&w.label)
}

fn has_from_height(r: &Reading) -> bool {
    r.parts
        .iter()
        .any(|p| p.locks.iter().any(|l| matches!(l, Lock::FromHeight(_))))
}

/// A time-lock epoch date (GR-2): a wallet that is not a wait wallet whose label has a part
/// `from <YYYY-MM-DD>` and no `from height` part; the earliest of several.
pub fn time_lock_date(r: &Reading) -> Option<String> {
    if r.is_wait || has_from_height(r) {
        return None;
    }
    r.calendar_date.clone()
}

/// Midnight UTC of `YYYY-MM-DD` in unix seconds (Hinnant's days-from-civil).
pub fn date_unix(date: &str) -> Option<i64> {
    let y: i64 = date.get(0..4)?.parse().ok()?;
    let m: i64 = date.get(5..7)?.parse().ok()?;
    let d: i64 = date.get(8..10)?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    days.checked_mul(86_400)
}

/// The first delta of refuge k (GR-18 `<DELTA>`, GR-3.4): H(e+1) - H(e) over the first pair of
/// consecutive slot-0 wallets that both have an epoch date and a delta above 0; a time-lock
/// axis counts (T(e+1) - T(e)) / 600 blocks.
fn delta_of(read: &GridRead, k: usize, axis: Axis, epochs: &[u64]) -> Option<i64> {
    let at = |e: u64| -> Option<i64> {
        let r = read
            .wallets
            .iter()
            .find(|w| w.k == k && w.e == e && w.s == 0)
            .and_then(reading_of)?;
        match axis {
            Axis::TimeLock => Some(date_unix(&time_lock_date(&r)?)? / 600),
            _ => r.epoch_date,
        }
    };
    epochs.iter().find_map(|e| {
        let (a, b) = (at(*e)?, at(e + 1)?);
        (b > a).then_some(b - a)
    })
}

fn axis_of(read: &GridRead, k: usize) -> Axis {
    let Some(w) = read
        .wallets
        .iter()
        .find(|w| w.k == k && w.e == 0 && w.s == 0)
    else {
        return Axis::Blocks;
    };
    let Some(r) = reading_of(w) else {
        return Axis::Blocks;
    };
    if time_lock_date(&r).is_some() {
        Axis::TimeLock
    } else if !r.parts.is_empty()
        && r.parts
            .iter()
            .all(|p| p.locks.iter().all(|l| matches!(l, Lock::AnyTime)))
    {
        Axis::NoLock
    } else {
        Axis::Blocks
    }
}

/// When a part opens: the height it is placed at, and the time when a wait that counts time
/// decides it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Opening {
    f: u64,
    timed: Option<u64>,
}

/// A coin's openings under its wallet's label.
#[derive(Clone, Debug, Default)]
struct Openings {
    /// The first of the date path (parts with a `from` lock and no wait).
    date: Option<Opening>,
    /// The first of the wait path (parts with a wait).
    wait: Option<Opening>,
    /// Each part that has an opening, by its place in the label.
    parts: Vec<(usize, u64)>,
    /// A part waits for a time counted from the coin's block, and that block's time is not known.
    uncounted: bool,
}

/// The tip a read is counted at.
#[derive(Clone, Copy, Debug)]
struct Now {
    blocks: u64,
    mediantime: u64,
}

/// The openings of a coin confirmed at height and time `coin` (`None`: unconfirmed) under `r`
/// (GR-2). A part opens at the latest of its locks; a part with a date lock counts only once that
/// date is `passed`, and a part of nothing but passed dates opens at the tip. A wait that counts
/// time (BIP 68) runs from the time of the coin's block to the tip's median time; what is left of
/// it is placed at 600 seconds a block.
fn openings(
    r: &Reading,
    coin: Option<(u64, Option<u64>)>,
    now: Now,
    passed: Passed<'_>,
) -> Openings {
    let blocks = now.blocks;
    let mut found = Openings::default();
    // The parts whose date is still ahead and whose own wait ends after it.
    let mut waits_longer = vec![];
    for (i, p) in r.parts.iter().enumerate() {
        if p.kind == PartKind::Open {
            continue;
        }
        let mut at = 0u64;
        let mut timed = None;
        let mut only_date = true;
        let mut ok = true;
        let mut ahead: Option<&str> = None;
        for l in &p.locks {
            match l {
                Lock::Wait { n, seconds: false } => {
                    only_date = false;
                    match coin {
                        Some((h, _)) => {
                            let f = h.saturating_add(*n);
                            if f > at {
                                (at, timed) = (f, None);
                            }
                        }
                        None => ok = false,
                    }
                }
                Lock::Wait { n, seconds: true } => {
                    only_date = false;
                    match coin {
                        Some((_, Some(time))) => {
                            let end = time.saturating_add(*n);
                            let left = end.saturating_sub(now.mediantime).div_ceil(600);
                            let f = blocks.saturating_add(left);
                            if f > at {
                                (at, timed) = (f, Some(end));
                            }
                        }
                        Some((_, None)) => {
                            ok = false;
                            found.uncounted = true;
                        }
                        None => ok = false,
                    }
                }
                Lock::FromHeight(x) => {
                    only_date = false;
                    match u64::try_from(*x) {
                        Ok(x) if x > at => (at, timed) = (x, None),
                        Ok(_) => {}
                        Err(_) => ok = false,
                    }
                }
                Lock::FromDate(d) => {
                    // Each heir can have a date of their own, so every date is judged by itself.
                    if !passed.date(d) {
                        ahead = ahead.max(Some(d));
                    }
                }
                Lock::FromNever => ok = false,
                Lock::AnyTime => {}
            }
        }
        if !ok {
            continue;
        }
        if let Some(d) = ahead {
            if p.kind == PartKind::Floored && passed.passed_by(d, at) {
                waits_longer.push((i, Opening { f: at, timed }));
            }
            continue;
        }
        if only_date {
            at = blocks;
        }
        found.parts.push((i, at));
        let slot = if p.kind == PartKind::Date {
            &mut found.date
        } else {
            &mut found.wait
        };
        if slot.is_none_or(|s| at < s.f) {
            *slot = Some(Opening { f: at, timed });
        }
    }
    // While every part waits for a date there is no one height ([`Reading::coin_open_height_reached`]).
    if found.date.is_some() || found.wait.is_some() {
        for (i, o) in waits_longer {
            found.parts.push((i, o.f));
            if found.wait.is_none_or(|s| o.f < s.f) {
                found.wait = Some(o);
            }
        }
    }
    found
}

/// The dates of `w`'s label `r` that are passed at the read. mr's time deadline (`open`) is the main
/// wallet's; a variant can have a date of its own, judged by its day.
fn passed_of<'a>(w: &GridWallet, r: &'a Reading, now: Now, open: bool, known: bool) -> Passed<'a> {
    let passed = if w.s == 0 {
        r.passed(open, now.mediantime)
    } else if known {
        Passed::by_day(now.mediantime)
    } else {
        Passed::default()
    };
    passed.at_tip(now.blocks, now.mediantime)
}

fn build_cell(read: &GridRead, k: usize, e: u64) -> Cell {
    let blocks = read.epochs.blocks;
    let wallets: Vec<&GridWallet> = read
        .wallets
        .iter()
        .filter(|w| w.k == k && w.e == e)
        .collect();
    let slot0 = wallets.iter().find(|w| w.s == 0);
    let mut r0 = slot0.and_then(|w| reading_of(w));
    // With o(k) refused the cell shows no tag and no open claim, as with d(k) refused (GR-5.4, Brian 2026-11-20).
    let o_refused = matches!(read.epochs.o.get(k), Some(FirstEpoch::Refused(_)));
    let kind = if o_refused {
        None
    } else {
        read.epochs.kind(k, e)
    };
    // A date counts once the epoch is open and its time deadline is passed (SP-2 Unordered locks).
    let open = kind == Some(Kind::Open) && read.epochs.date_passed(k, e);
    let sum = |f: &dyn Fn(&GridWallet, &GridCoin) -> bool| {
        wallets
            .iter()
            .flat_map(|w| w.coins.iter().map(move |c| (*w, c)))
            .filter(|(w, c)| f(w, c))
            .fold(0u64, |t, (_, c)| t.saturating_add(c.sats))
    };
    let amount = sum(&|_, _| true);
    let unconfirmed = sum(&|_, c| c.confirmations == 0);
    let variant_amount = sum(&|w, _| w.s > 0);
    let variant_count = wallets
        .iter()
        .filter(|w| w.s > 0 && w.coins.iter().any(|c| c.sats > 0))
        .count();
    let funded = amount > 0;
    let placed = |date: String| {
        let hp = i64::try_from(blocks)
            .ok()?
            .checked_add((date_unix(&date)? - i64::try_from(read.epochs.mediantime).ok()?) / 600)?;
        Some(Calendar { date, hp })
    };
    let calendar = r0.as_ref().and_then(time_lock_date).and_then(placed);
    // The first coins: the smallest opening over every coin of every wallet of the cell.
    let mut first: Option<First> = None;
    let mut first_who: Option<String> = None;
    let mut uncounted = false;
    // The earliest date still ahead that opens a coin before the opening it is given here: that of an
    // heir who waits for the date too, and whose own wait ends sooner.
    let mut sooner: Option<String> = None;
    let now = Now {
        blocks,
        mediantime: read.epochs.mediantime,
    };
    let mut cands: Vec<(u64, Option<u64>)> = vec![];
    if calendar.is_none() {
        for w in wallets.iter().filter(|w| !w.coins.is_empty()) {
            let Some(r) = reading_of(w) else { continue };
            let passed = passed_of(w, &r, now, open, kind.is_some());
            for c in &w.coins {
                let h = (c.confirmations > 0).then(|| (blocks + 1).saturating_sub(c.confirmations));
                let found = openings(&r, h.map(|h| (h, c.time)), now, passed);
                uncounted |= found.uncounted;
                let (date, wait) = (found.date, found.wait);
                // An unconfirmed coin's wait path opens no sooner than its confirmation in the next
                // block plus N, a height not yet known: the date counts only if it is no later than
                // that bound, else the coin has no opening yet (W-E5).
                if h.is_none() {
                    let next = Some((blocks + 1, Some(now.mediantime)));
                    let bound = openings(&r, next, now, passed).wait;
                    if let (None, Some(b)) = (wait, bound)
                        && date.is_none_or(|d| d.f > b.f)
                    {
                        continue;
                    }
                }
                let (Opening { f, timed }, path) = match (date, wait) {
                    (Some(d), Some(x)) if d.f <= x.f => (d, Path::Date),
                    (Some(_), Some(x)) => (x, Path::Wait),
                    (Some(d), None) => (d, Path::Date),
                    (None, Some(x)) => (x, Path::Wait),
                    (None, None) => continue,
                };
                if let Some(h) = h.filter(|_| f > blocks) {
                    let every = Passed::by_day(i64::MAX.unsigned_abs());
                    let by_date = openings(&r, Some((h, c.time)), now, every).parts;
                    let ahead = by_date
                        .iter()
                        .filter(|(_, at)| *at < f)
                        .filter_map(|(i, _)| r.parts.get(*i))
                        .filter(|p| p.kind == PartKind::Floored)
                        .flat_map(|p| &p.locks)
                        .filter_map(|l| match l {
                            Lock::FromDate(d)
                                if !passed.date(d)
                                    && date_can_come_first(d, f, (blocks, now.mediantime)) =>
                            {
                                Some(d.clone())
                            }
                            _ => None,
                        });
                    sooner = sooner.into_iter().chain(ahead).min();
                }
                cands.push((f, r.wait_blocks));
                let better = match first {
                    None => true,
                    Some(cur) => {
                        f < cur.f || (f == cur.f && path == Path::Date && cur.path == Path::Wait)
                    }
                };
                if better {
                    first_who = crate::wallet::others(&w.label, read.roles_known).map(|o| {
                        if r.seconds_wait {
                            let at = |(_, at): &&(usize, u64)| *at == f;
                            let parts = found.parts.iter().filter(at).map(|(i, _)| *i);
                            o.at_parts(&parts.collect::<Vec<_>>())
                        } else {
                            o.first(h.unwrap_or(blocks + 1), passed)
                        }
                    });
                    first = Some(First {
                        f,
                        l: i64::try_from(f).unwrap_or(i64::MAX)
                            - i64::try_from(blocks).unwrap_or(0),
                        slot: w.s,
                        path,
                        timed,
                    });
                }
            }
        }
    }
    // It stands in the cell as the epoch's own date does.
    let mut sooner_named = false;
    if let (Some(r), Some(d)) = (r0.as_mut(), sooner)
        && r.is_wait
        && r.calendar_date.as_ref().is_none_or(|own| d < *own)
    {
        r.calendar_date = Some(d);
        sooner_named = true;
    }
    // N of the first coins: the smallest N among the wallets that hold first coins (ruling Q2).
    let first_n = first.and_then(|fc| {
        cands
            .iter()
            .filter(|(f, _)| *f == fc.f)
            .filter_map(|(_, n)| *n)
            .min()
    });
    let new_opening = if calendar.is_some() {
        None
    } else {
        r0.as_ref().and_then(|r| {
            // A deposit made now; a wallet whose every wait counts time has no height to show.
            let blocks_too = r.parts.iter().any(|p| {
                let height = |l: &Lock| !matches!(l, Lock::Wait { seconds: true, .. });
                p.kind != PartKind::Open && p.locks.iter().all(height)
            });
            let time = blocks_too.then_some(now.mediantime);
            let passed = r
                .passed(open, now.mediantime)
                .at_tip(blocks, now.mediantime);
            let o = openings(r, Some((blocks + 1, time)), now, passed);
            match (o.date, o.wait) {
                (Some(d), Some(w)) => Some(d.f.min(w.f)),
                (d, w) => d.or(w).map(|o| o.f),
            }
        })
    };
    let oldest_open = (first.is_none() && funded)
        .then(|| {
            let r = r0.as_ref()?;
            let n = r.wait_blocks?;
            let c = slot0?
                .coins
                .iter()
                .map(|c| c.confirmations)
                .max()
                .filter(|c| *c > 0)?;
            matches!(r.floor, crate::wallet::Floor::Calendar(_))
                .then(|| (blocks + 1).saturating_sub(c).saturating_add(n))
        })
        .flatten();
    let epoch_date = r0.as_ref().and_then(|r| r.epoch_date);
    let considered: Vec<&GridWallet> = if funded {
        wallets
            .iter()
            .copied()
            .filter(|w| !w.coins.is_empty())
            .collect()
    } else {
        slot0.map(|w| vec![*w]).unwrap_or_default()
    };
    let no_opening = calendar.is_none()
        && first.is_none()
        && considered.iter().all(|w| {
            reading_of(w).is_none_or(|r| {
                r.epoch_date.is_none() && r.wait_blocks.is_none() && !(funded && r.is_wait)
            })
        });
    let path = if calendar.is_some() {
        Some(Path::Date)
    } else {
        first.map(|f| f.path)
    };
    let floored = considered.iter().any(|w| {
        reading_of(w).is_some_and(|r| r.parts.iter().any(|p| p.kind == PartKind::Floored))
    });
    // The epoch's calendar date and its calendar floor, each judged by itself: they can belong to
    // different heirs.
    let date = r0.as_ref().and_then(|r| r.calendar_date.as_deref());
    let floor = r0.as_ref().and_then(|r| match &r.floor {
        crate::wallet::Floor::Calendar(d) => Some(d.as_str()),
        _ => None,
    });
    let passed = |d: &&str| {
        r0.as_ref()
            .is_some_and(|r| r.passed(open, now.mediantime).date(d))
    };
    let has_date = date.is_some() || floor.is_some();
    let floor_reached = floor.as_ref().is_some_and(passed);
    let calendar_reached = date.as_ref().map_or(floor_reached, passed);
    let height_reached = epoch_date.is_some_and(|h| u64::try_from(h).is_ok_and(|h| h <= blocks));
    let date_reached = kind == Some(Kind::Open)
        && (height_reached || calendar_reached || (epoch_date.is_none() && !has_date));
    let tag = tag_of(
        kind.map(|kind| (kind, date_reached)),
        funded,
        calendar.is_some(),
        no_opening,
        first,
        path,
        floored,
    );
    // A date still ahead of a wait cell, with epoch e inside the lead or open by its height
    // alone: it can open the coins whatever their wait has left (architect rw169 Q1).
    let soon_date = r0
        .as_ref()
        .filter(|r| {
            r.is_wait
                && (matches!(tag, Some(Tag::Funded | Tag::RefreshSoon))
                    || (tag == Some(Tag::MoveSoon) && first.is_some_and(|f| f.timed.is_some())))
        })
        .filter(|_| matches!(kind, Some(Kind::InsideLead | Kind::Open)))
        .and_then(|_| {
            let ahead = [floor, date].into_iter().flatten().filter(|d| !passed(d));
            ahead.min().map(str::to_owned)
        })
        .and_then(placed)
        // The epoch's kind is not counted from this heir's date, so the lead is counted here.
        .filter(|d| !sooner_named || d.hp.saturating_sub_unsigned(blocks) <= lead_blocks());
    let tag = if soon_date.is_some() {
        Some(Tag::MoveSoon)
    } else {
        tag
    };
    // A coin whose wait counts time, with no time known for its block: that heir may be able to
    // spend it already, so the cell names no opening and never reads Funded. What is known to open
    // inside the lead keeps its warning, and places the row.
    let uncounted = uncounted && tag.is_some() && tag != Some(Tag::OpenToHeir);
    let at_latest = first.filter(|_| uncounted).map(|f| f.f);
    let (first, first_n, no_opening, tag) = if uncounted {
        (None, None, true, tag.filter(|t| *t != Tag::Funded))
    } else {
        (first, first_n, no_opening, tag)
    };
    let who = slot0
        .and_then(|w| crate::wallet::others(&w.label, read.roles_known))
        .map(|o| CellWho {
            open: o.open_lines(),
            first: first_who.unwrap_or_default(),
            next: r0.as_ref().map_or_else(String::new, |r| {
                let passed = r.passed(open, now.mediantime);
                o.first(blocks + 1, passed.at_tip(blocks, now.mediantime))
            }),
            wait: o.wait(),
            calendar: r0
                .as_ref()
                .and_then(|r| r.calendar_date.as_deref())
                .map_or_else(String::new, |d| o.calendar(d)),
            later: o.later(),
        });
    let mut cell = Cell {
        locked_hover: None,
        wait_has_date: false,
        k,
        e,
        amount,
        unconfirmed,
        variant_amount,
        variant_count,
        funded,
        first,
        kind,
        epoch_date,
        calendar,
        no_opening,
        at_latest,
        tag,
        new_opening,
        reading: r0,
        oldest_open,
        first_n,
        floored,
        move_target: false,
        calendar_reached,
        floor_reached,
        date_reached,
        who,
        soon_date,
    };
    locked::apply(
        &mut cell,
        &wallets,
        crate::dashboard::format::Tip {
            height: blocks as i64,
            time: read.epochs.mediantime as i64,
        },
    );
    cell
}

/// The tag of a cell (GR-5.4): the first coins' state, one at most. `epoch` is the kind with
/// whether a date of its label is reached.
fn tag_of(
    epoch: Option<(Kind, bool)>,
    funded: bool,
    calendar: bool,
    no_opening: bool,
    first: Option<First>,
    path: Option<Path>,
    floored: bool,
) -> Option<Tag> {
    let (kind, date_reached) = epoch?;
    if no_opening {
        return None;
    }
    if !funded {
        return Some(Tag::Empty);
    }
    let due = first.is_some_and(is_due);
    let soon = first.is_some_and(is_soon);
    Some(if (date_reached && !floored) || due {
        Tag::OpenToHeir
    } else if path == Some(Path::Date)
        // An open epoch whose date is still ahead (an anchor-only axis) still asks for a move.
        && (kind == Kind::InsideLead
            || (kind == Kind::Open && !floored)
            || (soon && (kind == Kind::Open || first.is_some_and(|f| f.slot > 0))))
    {
        // An heir's block inside the lead warns whatever the epoch's kind: a variant's can be earlier
        // than slot 0's, which d(k) is counted from, and another heir's date can have opened the epoch.
        Tag::MoveSoon
    } else if soon && first.is_some_and(|f| f.path == Path::Wait && f.timed.is_some()) {
        // A wait that counts time ends on a date, and is warned as one.
        Tag::MoveSoon
    } else if !calendar && path == Some(Path::Wait) && soon {
        Tag::RefreshSoon
    } else {
        Tag::Funded
    })
}
