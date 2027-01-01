//! The grid's texts (GR-18): every holder-visible T-GR text lives here once, with its
//! placeholders, and the cell's reading lines, hover card, label rule lines and accessible names
//! are built from them. Plain text only. The parent's T-WS texts are quoted from
//! `wallet::texts`, never copied.

// Every item of this file stays in Core (the words test keeps its literals), so the module is empty.
#[allow(unused_imports)]
pub use refugium_words::grid::*;

use super::{Axis, Cell, CellWho, Grid, Path, Row, Tag};
use crate::balance::sbtc;
use crate::dashboard::format::{self, Dating, block, epoch_a11y, epoch_title, wait_text, when};
use crate::wallet::who::named;
use crate::wallet::{Floor, Lock, PartKind, texts as ws};

/// The texts of GR-18 (and the parent's T-DB-04 to T-DB-06 the grid places), with their
/// placeholders: `(id, text)`.
pub const TABLE: &[(&str, &str)] = &[
    ("T-GR-01", "Your refuges on one time line"),
    ("T-GR-02", "Starts at the oldest epoch still holding coins"),
    ("T-GR-03", "Show <N EARLIER> earlier epochs"),
    ("T-GR-27", "Show 1 earlier epoch"),
    ("T-GR-04", "Starts today: no epoch holds coins yet"),
    ("T-GR-05", "Hide earlier epochs"),
    ("T-GR-06", "Refuge"),
    ("T-GR-07", "Today"),
    ("T-GR-08", "<TIP>"),
    ("T-GR-09", "+<TICK> yr"),
    ("T-GR-10", "Total <TOTAL>"),
    ("T-GR-11", "Opens on a date, one epoch every <DELTA>"),
    ("T-GR-12", "No path waits for a time"),
    (
        "T-GR-13",
        "Refugium Wallet cannot tell when these wallets open. Open one to see mr's reply.",
    ),
    ("T-GR-14", "<R>, row <n> of <K>, <ROW TOTAL>"),
    ("T-GR-15", "opens <ABOUT WHEN>"),
    ("T-GR-16", "open to your heirs now"),
    ("T-GR-17", "<LEFT WAIT> left"),
    ("T-GR-18", "open now"),
    ("T-GR-19", "wait starts when confirmed"),
    ("T-GR-20", "no coins waiting"),
    ("T-GR-21", "Empty"),
    ("T-GR-22", "Open to heir"),
    ("T-GR-23", "Move soon"),
    ("T-GR-24", "Refresh soon"),
    ("T-GR-25", "Funded"),
    ("T-GR-26", "not known"),
    ("T-GR-30", "<GLOSS e>"),
    ("T-GR-31", "<AMOUNT> in this epoch of <R>"),
    ("T-GR-32", ", of which <UNCONFIRMED> is not confirmed yet"),
    (
        "T-GR-33",
        "This wallet holds no coins. Coins sent here open to your heirs at <EPOCH WHEN>.",
    ),
    (
        "T-GR-34",
        "This wallet holds no coins. Each deposit opens to your heirs <WAIT> after it confirms",
    ),
    ("T-GR-35", ", or at <EPOCH WHEN> if that comes first"),
    ("T-GR-36", "Move these coins forward before then."),
    ("T-GR-37", "Refresh the wait before then."),
    (
        "T-GR-38",
        "Its coins are not confirmed yet: each wait starts when its deposit confirms.",
    ),
    ("T-GR-39", "Your heirs can spend these coins now."),
    (
        "T-GR-40",
        "Coins sent here later are open to your heirs at once.",
    ),
    ("T-GR-41", "Refresh the wait to start their wait again."),
    (
        "T-GR-42",
        "Refugium Wallet cannot tell when this wallet opens. Its screen shows mr's reply.",
    ),
    (
        "T-GR-43",
        "<AMOUNT> of it is in variant wallets, which this version does not show. They count in every total.",
    ),
    (
        "T-GR-44",
        "Those coins open to your heirs first, so the ring, the mark and the tag follow them.",
    ),
    ("T-GR-45", "Click or press Enter to open this wallet."),
    ("T-GR-46", "Creation order"),
    ("T-GR-47", "Your order"),
    ("T-GR-48", "Soonest to open"),
    ("T-GR-49", "Largest balance"),
    ("T-GR-50", "Row order: <ORDER>. Change the order"),
    ("T-GR-51", "Order the refuges"),
    ("T-GR-52", "Move <R> up"),
    ("T-GR-53", "Move <R> down"),
    ("T-GR-54", "<R> is already the top row."),
    ("T-GR-55", "<R> is already the bottom row."),
    ("T-GR-56", "<R>, <EPOCH A11Y>: <TAG>, <AMOUNT>"),
    ("T-GR-57", "<R> moved to row <n> of <K>"),
    ("T-GR-58", "Rows in <ORDER>"),
    (
        "T-GR-60",
        "A refuge is a main wallet and its time-shifted copies, all derived from the same seed phrases, so one backup covers them all.",
    ),
    (
        "T-GR-61",
        "Each copy has its own keys and time locks: later dates each epoch, shorter or split waits for variants. The backup is your seed phrases plus your Refugium plate.",
    ),
    ("T-GR-62", "More"),
    ("T-GR-63", "Less"),
    ("T-GR-64", "From the Refugium glossary, refuge."),
    ("T-GR-65", "Turn definitions off in Settings"),
    (
        "T-GR-66",
        "Coins arrived in an epoch that is already open to your heirs",
    ),
    (
        "T-GR-67",
        "<AMOUNT> reached <W> in <HEIGHT>. Your heirs can spend these coins now. Open the wallet to move them forward.",
    ),
    (
        "T-GR-68",
        "<AMOUNT> is reaching <W> and is not confirmed yet. Once it confirms your heirs can spend it at once. Open the wallet to move it forward.",
    ),
    (
        "T-GR-69",
        "<AMOUNT> reached <COUNT> wallets that are already open to your heirs, first <W>. Your heirs can spend these coins now. Open each wallet to move them forward.",
    ),
    (
        "T-GR-117",
        "<AMOUNT> reached a variant wallet of <W>, which this version does not show. Your heirs can spend these coins now; on <W>'s screen, Move them into this wallet moves them into its Main wallet, where your heirs can still spend them.",
    ),
    (
        "T-GR-118",
        "<AMOUNT> is reaching a variant wallet of <W>, which this version does not show, and is not confirmed yet. Once it confirms your heirs can spend it at once; once it confirms, Move them into this wallet on <W>'s screen can move it.",
    ),
    (
        "T-GR-119",
        "<AMOUNT> reached variant wallets of <COUNT> open wallets, first <W>, which this version does not show. Your heirs can spend these coins now; on each wallet's screen, Move them into this wallet moves them into its Main wallet, where your heirs can still spend them.",
    ),
    ("T-GR-70", "Open <E>"),
    ("T-GR-71", "Dismiss"),
    ("T-GR-72", "All refuges"),
    ("T-GR-73", "<E>"),
    ("T-GR-74", "<OPEN AMOUNT> open to heir"),
    ("T-GR-75", "your heirs can spend now"),
    ("T-GR-76", "act before it opens"),
    ("T-GR-77", "resting"),
    ("T-GR-78", "no coins"),
    ("T-GR-79", "Date refuge: each wallet opens on its own date"),
    (
        "T-GR-80",
        "Wait refuge: the ring shows the time left until its first coins open, full when the wait starts, amber when nearly empty",
    ),
    (
        "T-GR-81",
        "A mark on the rail shows when a wallet's coins open to your heirs: an amber X where you need to act, an ice dot when funded, a dim dot when empty. A wait refuge's mark sits where its first coins open; a dashed dot shows where a deposit made now would open.",
    ),
    (
        "T-GR-82",
        "Bar height: the balance against the largest wallet",
    ),
    (
        "T-GR-83",
        "The bottom row adds up each epoch across your refuges",
    ),
    (
        "T-GR-84",
        "Drag a refuge by its name, or use its arrows, to put the rows in your own order",
    ),
    (
        "T-GR-85",
        "Right-click the refuge column, or use the order button, for Creation order, Your order, Soonest to open or Largest balance",
    ),
    (
        "T-GR-86",
        "The stack and the number show how many variant wallets hold coins in that epoch. Their coins count in every total, and the ring and the mark follow whichever coins open first. This version does not show variants yet; a future version will.",
    ),
    (
        "T-GR-87",
        "The refuge column stays; the epochs scroll sideways (Shift and the mouse wheel, Tab to a cell, or Left and Right on a cell).",
    ),
    (
        "T-GR-88",
        "Refugium Wallet cannot tell when these coins open. The wallet's screen shows mr's label.",
    ),
    ("T-GR-89", "more \u{2192}"),
    (
        "T-GR-90",
        "<R>: more epochs to the right, none holding coins",
    ),
    ("T-GR-91", "<R>: more epochs to the right, funded"),
    (
        "T-GR-92",
        "<R>: more epochs to the right, funded, deadline approaching",
    ),
    (
        "T-GR-93",
        "<R>: more epochs to the right, funded, past its deadline, your heirs can spend",
    ),
    (
        "T-GR-94",
        "Ticks are 52,560 blocks apart, about a year at 10 minutes a block. When they are close together only some carry a label. The epochs are spaced by the refuge with the shortest time between epochs.",
    ),
    ("T-GR-95", "opens <ABOUT WHEN> at the latest"),
    ("T-GR-96", "opens at <HEIGHT>"),
    (
        "T-GR-97",
        "Variant wallets holding coins in this epoch: <COUNT>",
    ),
    ("T-GR-99", "Opens on dates mr counts in time, not blocks."),
    ("T-GR-100", "opens <DATE>"),
    (
        "T-GR-101",
        "Every coin in this wallet opens to your heirs on <DATE>.",
    ),
    (
        "T-GR-102",
        "This wallet holds no coins. Coins sent here open to your heirs on <DATE>.",
    ),
    ("T-GR-104", "opened <DATE>"),
    ("T-GR-105", "opens <DATE> at the latest"),
    (
        "T-GR-106",
        "<E> itself opens to your heirs on <DATE>, if that comes first.",
    ),
    ("T-GR-107", ", or on <DATE> if that comes first"),
    (
        "T-GR-109",
        "Move them forward to put them back under a later date.",
    ),
    (
        "T-GR-110",
        "Each deposit opens to your heirs <WAIT> after it confirms. This wait counts time, not blocks, so no date is shown for each coin.",
    ),
    ("T-GR-111", "any time"),
    (
        "T-GR-112",
        "No path of this wallet waits for a time: these coins can be spent now.",
    ),
    ("T-GR-113", "opens <FLOOR> at the earliest"),
    ("T-GR-114", ", or on <FLOOR>, whichever comes later"),
    (
        "T-GR-115",
        "The oldest coins here open to your heirs at <OLDEST WHEN> or on <FLOOR>, whichever comes later.",
    ),
    (
        "T-GR-116",
        "This wallet holds no coins. A deposit confirmed in the next block opens to your heirs at <NEW WHEN>.",
    ),
    (
        "T-GR-98",
        "A future version of Refugium Wallet will show variants.",
    ),
    ("T-DB-04", "opens <EPOCH WHEN> at the latest"),
    ("T-DB-05", "Opens <WAIT> after each deposit, or on a date"),
    ("T-DB-06", "Opens <WAIT> after each deposit"),
];

/// The text of `id`, or empty when there is none.
pub fn t(id: &str) -> &'static str {
    TABLE
        .iter()
        .find(|(i, _)| *i == id)
        .map_or("", |(_, text)| text)
}

/// The text of `id` with each `(placeholder, value)` filled.
pub fn fill(id: &str, pairs: &[(&str, &str)]) -> String {
    let mut s = t(id).to_owned();
    for (p, v) in pairs {
        s = s.replace(p, v);
    }
    s
}

/// What a cell shows in words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CellText {
    /// The reading line, then the second reading line(s) when there are any.
    pub reading: Vec<String>,
    /// The hover card's lines, top to bottom (GR-8.4).
    pub hover: Vec<String>,
    /// The accessible name, T-GR-56.
    pub name: String,
}

/// The right-edge marker's four looks (GR-3.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkerLook {
    NotFunded,
    Funded,
    Approaching,
    Past,
}

/// A tag's word (T-GR-21 to T-GR-25).
pub fn tag_word(tag: Tag) -> &'static str {
    t(match tag {
        Tag::Empty => "T-GR-21",
        Tag::OpenToHeir => "T-GR-22",
        Tag::MoveSoon => "T-GR-23",
        Tag::RefreshSoon => "T-GR-24",
        Tag::Funded => "T-GR-25",
        Tag::OpenNow => return refugium_words::grid::GRID_OPEN_NOW,
    })
}

impl Grid {
    /// The words of cell (k, e): reading lines, hover card and accessible name.
    pub fn cell_text(&self, k: usize, e: u64, dating: Dating) -> Option<CellText> {
        let row = self.row(k)?;
        let c = row.cells.iter().find(|c| c.e == e)?;
        Some(CellText {
            reading: reading_lines(row, c, self.blocks, dating),
            hover: hover_lines(row, c, self.blocks, dating),
            name: cell_name(row, c),
        })
    }

    /// The warning an edge indicator carries for cell (k, e) while it is off screen (Brian
    /// 2026-12-04): a cell tagged Open to heir, Move soon or Refresh soon. Its deadline is the
    /// first coins' opening F (or a calendar cell's placement height), counted from the tip.
    pub fn cell_warn(&self, k: usize, e: u64) -> Option<crate::dashboard::edge::Warn> {
        let row = self.row(k)?;
        let c = row.cells.iter().find(|c| c.e == e)?;
        if !matches!(
            c.tag,
            Some(Tag::OpenToHeir | Tag::MoveSoon | Tag::RefreshSoon)
        ) {
            return None;
        }
        if let Some(at) = c.at_latest {
            // One heir's wait is not known, and may have ended: nothing is said of the time left.
            let left = i64::try_from(at.saturating_sub(self.blocks)).ok()?.max(1);
            let text =
                refugium_words::grid::may_be_able_to_spend_now(refugium_words::grid::YOUR_HEIRS);
            return Some(crate::dashboard::edge::Warn { left, text });
        }
        let tip = i64::try_from(self.blocks).ok()?;
        let who = match &c.who {
            Some(w) => named(refugium_words::grid::YOUR_HEIRS, &w.first),
            None => refugium_words::grid::YOUR_HEIRS.to_owned(),
        };
        let who = who.as_str();
        // A date ahead of a wait cell warns by the date, unless the coins open sooner; a calendar
        // floor opens nothing before the oldest coins' own wait has ended.
        let waits_to = match &c.first {
            Some(f) => i64::try_from(f.f).ok()?,
            None => i64::MAX,
        };
        if let Some(d) = c.soon_date.as_ref().filter(|d| d.hp <= waits_to) {
            let floor = c.oldest_open.and_then(|o| i64::try_from(o).ok());
            let left = (d.hp.max(floor.unwrap_or(d.hp)) - tip).max(1);
            let text = if floor.is_some_and(|o| o > d.hp) {
                crate::dashboard::texts::warned_deadline(who, left)
            } else {
                let who = match &c.who {
                    Some(w) if floor.is_some() => named(refugium_words::grid::YOUR_HEIRS, &w.wait),
                    Some(w) => named(refugium_words::grid::YOUR_HEIRS, &w.calendar),
                    None => who.to_owned(),
                };
                refugium_words::grid::can_spend_from(&d.date, who)
            };
            return Some(crate::dashboard::edge::Warn { left, text });
        }
        let (h, text) = match (&c.first, &c.calendar) {
            (Some(f), _) => {
                let h = i64::try_from(f.f).ok()?;
                let text = f
                    .timed
                    .map(|t| refugium_words::grid::can_spend_from(format::unix_date(t), who));
                (h, text)
            }
            (None, Some(cal)) => (
                cal.hp,
                Some(refugium_words::grid::can_spend_from(&cal.date, who)),
            ),
            (None, None) => return None,
        };
        let left = h - tip;
        let text = match text {
            Some(t) if left > 0 => t,
            _ => crate::dashboard::texts::warned_deadline(who, left),
        };
        Some(crate::dashboard::edge::Warn { left, text })
    }

    /// How an edge indicator names cell (k, e): "Epoch XII of Family vault".
    pub fn cell_edge_title(&self, k: usize, e: u64) -> String {
        let of = self.row(k).map_or("", |r| r.name.as_str());
        format!("{} of {of}", epoch_title(e))
    }

    /// The label card's rule line of refuge k (GR-4.3).
    pub fn rule_line(&self, k: usize) -> String {
        let Some(row) = self.row(k) else {
            return String::new();
        };
        if row.refused {
            return t("T-GR-13").to_owned();
        }
        match row.axis {
            Axis::NoLock => t("T-GR-12").to_owned(),
            Axis::TimeLock => t("T-GR-99").to_owned(),
            Axis::Blocks if row.wait_refuge => {
                let at = match row.d {
                    crate::balance::FirstEpoch::Epoch(x) => x,
                    _ => 0,
                };
                let cell = row.cells.iter().find(|c| c.e == at);
                if cell.is_some_and(|c| c.wait_has_date) {
                    return refugium_words::wallet::LW_71.to_owned();
                }
                let wait = cell
                    .and_then(|c| c.reading.as_ref())
                    .and_then(|r| r.wait_words.clone())
                    .unwrap_or_default();
                let dated = cell.is_some_and(|c| c.epoch_date.is_some());
                fill(
                    if dated { "T-DB-05" } else { "T-DB-06" },
                    &[("<WAIT>", &wait)],
                )
            }
            Axis::Blocks => match row.delta.and_then(|d| u32::try_from(d).ok()) {
                Some(d) => fill("T-GR-11", &[("<DELTA>", &wait_text(d))]),
                None => refugium_words::grid::OPENS_ON_A_DATE.to_owned(),
            },
        }
    }
}

fn cell_name(row: &Row, c: &Cell) -> String {
    let tag = c
        .tag
        .map(tag_word)
        .map(|w| format!("{w}, "))
        .unwrap_or_default();
    format!("{}, {}: {tag}{}", row.name, epoch_a11y(c.e), sbtc(c.amount))
}

/// The epoch is open to the cell's reading: an o(k) refusal does not make a calendar's date past.
fn reading_lines(row: &Row, c: &Cell, blocks: u64, dating: Dating) -> Vec<String> {
    let tip = i64::try_from(blocks).unwrap_or(i64::MAX);
    if let Some(cal) = &c.calendar {
        let past = !row.refused && c.calendar_reached;
        let id = if past { "T-GR-104" } else { "T-GR-100" };
        return vec![fill(id, &[("<DATE>", &cal.date)])];
    }
    if c.kind.is_none() {
        return vec![t("T-GR-26").to_owned()];
    }
    if c.no_opening {
        let id = if row.axis == Axis::NoLock {
            "T-GR-111"
        } else {
            "T-GR-26"
        };
        return vec![t(id).to_owned()];
    }
    let Some(r) = c.reading.as_ref() else {
        return vec![t("T-GR-26").to_owned()];
    };
    let open = c.calendar_reached;
    let about_line = |id: &str, h: i64| -> String {
        match format::about_when(h, dating) {
            Some(a) => fill(id, &[("<ABOUT WHEN>", &a)]),
            None => fill("T-GR-96", &[("<HEIGHT>", &block(h))]),
        }
    };
    let mut lines = vec![];
    if r.is_wait {
        lines.push(match (c.funded, c.first) {
            (false, _) => t("T-GR-20").to_owned(),
            (true, Some(f)) if f.l <= 0 => t("T-GR-18").to_owned(),
            (true, Some(f)) => {
                // A wait that counts time has days left, from the tip's median time.
                let time = f.timed.and_then(|t| i64::try_from(t).ok());
                let left = match time.zip(dating.tip()) {
                    Some((end, tip)) => format::days_left(end - tip.time),
                    None => wait_text(u32::try_from(f.l).unwrap_or(u32::MAX)),
                };
                fill("T-GR-17", &[("<LEFT WAIT>", &left)])
            }
            (true, None) if c.unconfirmed == c.amount => t("T-GR-19").to_owned(),
            (true, None) => t("T-GR-26").to_owned(),
        });
        if let Some(h) = r.epoch_date {
            lines.push(about_line("T-GR-95", h));
        }
        // The date of an heir who waits too opens nothing before that wait has ended.
        let alone = |d: &String| {
            r.parts.iter().any(|p| {
                p.kind == PartKind::Date
                    && p.locks
                        .iter()
                        .any(|l| matches!(l, Lock::FromDate(x) if x == d))
            })
        };
        let floor = match (&r.floor, c.floor_reached) {
            (Floor::Calendar(d), false) => Some(d),
            _ => None,
        };
        if let Some(d) = r.calendar_date.as_ref().filter(|d| Some(*d) != floor) {
            let id = match (open, alone(d)) {
                (true, _) => "T-GR-104",
                (false, true) => "T-GR-105",
                (false, false) => "T-GR-113",
            };
            lines.push(fill(id, &[("<DATE>", d), ("<FLOOR>", d)]));
        }
        if let Some(d) = floor {
            lines.push(fill("T-GR-113", &[("<FLOOR>", d)]));
        }
    } else {
        let d = if c.funded { c.first.map(|f| f.f) } else { None }
            .and_then(|f| i64::try_from(f).ok())
            .or(r.epoch_date);
        match d {
            Some(d) if d <= tip => lines.push(
                t(if c.locked_hover.is_some() {
                    "T-GR-18"
                } else {
                    "T-GR-16"
                })
                .to_owned(),
            ),
            Some(d) => lines.push(about_line("T-GR-15", d)),
            None => lines.push(t("T-GR-26").to_owned()),
        }
        if let (Some(_), Some(d)) = (r.epoch_date, &r.calendar_date) {
            let id = if open { "T-GR-104" } else { "T-GR-105" };
            lines.push(fill(id, &[("<DATE>", d)]));
        }
    }
    lines
}

fn hover_lines(row: &Row, c: &Cell, _blocks: u64, dating: Dating) -> Vec<String> {
    let mut v = vec![crate::texts::gloss(&epoch_title(c.e), c.e)];
    let mut amount = fill(
        "T-GR-31",
        &[("<AMOUNT>", &sbtc(c.amount)), ("<R>", &row.name)],
    );
    if c.unconfirmed > 0 {
        amount.push_str(&fill("T-GR-32", &[("<UNCONFIRMED>", &sbtc(c.unconfirmed))]));
    }
    v.push(amount);
    // Somebody else can spend now: who, before the wait and its dates.
    v.extend(c.who.iter().flat_map(|w| w.open.iter().cloned()));
    v.extend(state_lines(row, c, dating));
    if c.variant_count > 0 {
        v.push(fill(
            "T-GR-97",
            &[("<COUNT>", &c.variant_count.to_string())],
        ));
        v.push(fill("T-GR-43", &[("<AMOUNT>", &sbtc(c.variant_amount))]));
        if c.first.is_some_and(|f| f.slot > 0) {
            v.push(
                if c.locked_hover.is_some() {
                    refugium_words::wallet::LW_59
                } else {
                    t("T-GR-44")
                }
                .to_owned(),
            );
        }
        // Variant boards: VariantA (the marks), VariantsFableA, VariantsRuledV3, VariantHiddenRuled
        v.push(t("T-GR-98").to_owned());
    }
    v.push(t("T-GR-45").to_owned());
    v
}

fn state_lines(row: &Row, c: &Cell, dating: Dating) -> Vec<String> {
    if let Some(lines) = &c.locked_hover {
        return lines.clone();
    }
    let when_of = |h: i64| when(h, dating);
    // Somebody else can spend now: a sentence names who its wait or date is for.
    let of = |text: String, who: fn(&CellWho) -> &String| match &c.who {
        Some(w) => named(&text, who(w)),
        None => text,
    };
    let epoch = epoch_title(c.e);
    let move_line = |v: &mut Vec<String>| {
        if c.move_target {
            v.push(t("T-GR-109").to_owned());
        }
    };
    if let Some(cal) = &c.calendar {
        let date = [("<DATE>", cal.date.as_str())];
        return match c.tag {
            Some(Tag::OpenToHeir) => {
                let mut v = vec![t("T-GR-39").to_owned(), t("T-GR-40").to_owned()];
                move_line(&mut v);
                v
            }
            Some(Tag::MoveSoon) => vec![fill("T-GR-101", &date), t("T-GR-36").to_owned()],
            Some(Tag::Funded) => vec![fill("T-GR-101", &date)],
            Some(Tag::Empty) => vec![fill("T-GR-102", &date)],
            _ if c.funded => vec![fill("T-GR-101", &date)],
            _ => vec![fill("T-GR-102", &date)],
        };
    }
    let r = c.reading.as_ref();
    if c.no_opening {
        if !c.funded {
            return vec![ws::NO_COINS.to_owned()];
        }
        let wait = r.and_then(|r| r.wait_words.clone()).unwrap_or_default();
        let line = if row.axis == Axis::NoLock {
            t("T-GR-112").to_owned()
        } else if r.is_some_and(|r| r.seconds_wait) {
            let text = fill("T-GR-110", &[("<WAIT>", &wait)]);
            format!("{text} {}", refugium_words::grid::OPEN_THIS_WALLET_TO_SEE)
        } else {
            t("T-GR-88").to_owned()
        };
        return vec![of(line, |w| &w.wait)];
    }
    if c.kind.is_none() {
        return vec![t("T-GR-42").to_owned()];
    }
    let Some(r) = r else {
        return vec![t("T-GR-42").to_owned()];
    };
    let mut v = vec![];
    let itself = |d: &str| {
        let text = fill("T-GR-106", &[("<E>", &epoch), ("<DATE>", d)]);
        of(text, |w| &w.calendar)
    };
    if !c.funded {
        if r.is_wait {
            let wait = r.wait_words.clone().unwrap_or_default();
            if r.ordered {
                let new_when = c
                    .new_opening
                    .and_then(|h| i64::try_from(h).ok())
                    .map(when_of);
                match new_when {
                    Some(w) => v.push(of(fill("T-GR-116", &[("<NEW WHEN>", &w)]), |w| &w.next)),
                    None => v.push(ws::NO_COINS.to_owned()),
                }
            } else {
                let mut s = fill("T-GR-34", &[("<WAIT>", &wait)]);
                if let Floor::Calendar(d) = &r.floor {
                    s.push_str(&fill("T-GR-114", &[("<FLOOR>", d)]));
                } else {
                    if let Some(h) = r.epoch_date {
                        s.push_str(&fill("T-GR-35", &[("<EPOCH WHEN>", &when_of(h))]));
                    }
                    if let Some(d) = &r.calendar_date {
                        s.push_str(&fill("T-GR-107", &[("<DATE>", d)]));
                    }
                }
                let floored = matches!(&r.floor, Floor::Calendar(_));
                v.push(of(s, if floored { |w| &w.wait } else { |w| &w.later }));
                if let (true, Some(d)) = (floored, &r.calendar_date) {
                    v.push(itself(d));
                }
            }
        } else if let Some(h) = r.epoch_date {
            v.push(fill("T-GR-33", &[("<EPOCH WHEN>", &when_of(h))]));
        } else {
            v.push(ws::NO_COINS.to_owned());
        }
        return v;
    }
    if c.tag == Some(Tag::OpenToHeir) {
        let epoch_open =
            (c.date_reached && !c.floored) || c.first.is_some_and(|f| f.path == Path::Date);
        if epoch_open {
            v.push(t("T-GR-39").to_owned());
        } else {
            v.push(of(t("T-GR-39").to_owned(), |w| &w.first));
        }
        if epoch_open {
            v.push(t("T-GR-40").to_owned());
            move_line(&mut v);
        } else if c.move_target {
            v.push(t("T-GR-109").to_owned());
        } else {
            v.push(t("T-GR-41").to_owned());
        }
        return v;
    }
    let both = r.epoch_date.is_some() && r.calendar_date.is_some();
    match c.first {
        Some(f) if f.path == Path::Date => {
            let text = ws::card_date(&when_of(i64::try_from(f.f).unwrap_or(i64::MAX)));
            v.push(of(text, |w| &w.first));
            if let (true, Some(d)) = (both, &r.calendar_date) {
                v.push(itself(d));
            }
            if c.tag == Some(Tag::MoveSoon) {
                v.push(t("T-GR-36").to_owned());
            }
        }
        Some(f) => {
            let text = match f.timed {
                Some(t) => ws::card_wait_date(&format::unix_date(t)),
                None => ws::card_wait(&when_of(i64::try_from(f.f).unwrap_or(i64::MAX))),
            };
            v.push(of(text, |w| &w.first));
            if let (false, Some(h)) = (both, r.epoch_date) {
                v.push(fill("T-DB-04", &[("<EPOCH WHEN>", &when_of(h))]));
            } else if let Some(d) = &r.calendar_date {
                v.push(itself(d));
            }
            if c.soon_date.is_some() || (c.tag == Some(Tag::MoveSoon) && c.move_target) {
                v.push(t("T-GR-36").to_owned());
            } else if matches!(c.tag, Some(Tag::RefreshSoon | Tag::MoveSoon)) {
                v.push(t("T-GR-37").to_owned());
            }
        }
        None => match (c.oldest_open, &r.floor) {
            (Some(o), Floor::Calendar(d)) => {
                let text = fill(
                    "T-GR-115",
                    &[
                        (
                            "<OLDEST WHEN>",
                            &when_of(i64::try_from(o).unwrap_or(i64::MAX)),
                        ),
                        ("<FLOOR>", d),
                    ],
                );
                v.push(of(text, |w| &w.wait));
                if let Some(d) = &r.calendar_date {
                    v.push(itself(d));
                }
                if c.soon_date.is_some() {
                    v.push(t("T-GR-36").to_owned());
                }
            }
            // Its wait counts time and a calendar floor is ahead: the floor is on the reading.
            _ if r.seconds_wait && c.unconfirmed < c.amount => {
                let wait = r.wait_words.clone().unwrap_or_default();
                v.push(of(fill("T-GR-110", &[("<WAIT>", &wait)]), |w| &w.wait));
                if c.soon_date.is_some() {
                    v.push(t("T-GR-36").to_owned());
                }
            }
            _ => v.push(t("T-GR-38").to_owned()),
        },
    }
    v
}

/// T-GR-14.
pub fn label_name(row: &Row, n: usize, of: usize) -> String {
    fill(
        "T-GR-14",
        &[
            ("<R>", &row.name),
            ("<n>", &n.to_string()),
            ("<K>", &of.to_string()),
            ("<ROW TOTAL>", &sbtc(row.total)),
        ],
    )
}

/// T-GR-52.
pub fn move_up_name(refuge: &str) -> String {
    fill("T-GR-52", &[("<R>", refuge)])
}

/// T-GR-53.
pub fn move_down_name(refuge: &str) -> String {
    fill("T-GR-53", &[("<R>", refuge)])
}

/// T-GR-54.
pub fn top_row_reason(refuge: &str) -> String {
    fill("T-GR-54", &[("<R>", refuge)])
}

/// T-GR-55.
pub fn bottom_row_reason(refuge: &str) -> String {
    fill("T-GR-55", &[("<R>", refuge)])
}

/// T-GR-57.
pub fn moved_text(refuge: &str, n: usize, of: usize) -> String {
    fill(
        "T-GR-57",
        &[
            ("<R>", refuge),
            ("<n>", &n.to_string()),
            ("<K>", &of.to_string()),
        ],
    )
}

/// T-GR-58.
pub fn order_chosen(order: &str) -> String {
    fill("T-GR-58", &[("<ORDER>", order)])
}

/// T-GR-90 to T-GR-93.
pub fn marker_name(look: MarkerLook, refuge: &str) -> String {
    let id = match look {
        MarkerLook::NotFunded => "T-GR-90",
        MarkerLook::Funded => "T-GR-91",
        MarkerLook::Approaching => "T-GR-92",
        MarkerLook::Past => "T-GR-93",
    };
    fill(id, &[("<R>", refuge)])
}
