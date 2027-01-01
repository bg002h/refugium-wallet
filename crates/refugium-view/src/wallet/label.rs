//! Reading a wallet's receive label (SP-2, B1). mr prints one part per spending path, the parts
//! joined by `; ` and one path's locks by ` and `. A part is read by what it contains and is
//! never split at ` and ` outside parentheses. Pure; the rows are `scpp_label_*` and friends.

#![allow(missing_docs)] // the variants and fields are named by SP-2 / SP-8 and listed in the doc of their type
use mr_codec::api::WatchDescriptor;

use crate::balance::{plain, title};
use crate::dashboard::format::wait_text;

/// One lock of a part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lock {
    /// `any time`.
    AnyTime,
    /// `each UTXO's confirmation + <n> block(s)` or `second(s)`; the range after the word is not read.
    Wait { n: u64, seconds: bool },
    /// `from height H (...)`.
    FromHeight(i64),
    /// `from YYYY-MM-DD`.
    FromDate(String),
    /// `from after the year 9999`: a `from` lock with no date.
    FromNever,
}

/// What a part is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartKind {
    /// No wait and no `from` lock.
    Open,
    /// A wait, no `from` lock.
    Wait,
    /// A `from` lock, no wait: a date part.
    Date,
    /// Both: a floored wait.
    Floored,
}

/// One part of the label (one spending path).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    /// The part's text.
    pub text: String,
    /// Its locks.
    pub locks: Vec<Lock>,
    /// What it is.
    pub kind: PartKind,
}

/// Where a part's locks begin: after the space that ends its keys.
fn keys_end(text: &str) -> Option<usize> {
    text.match_indices(' ').map(|(i, _)| i).find(|&i| {
        let r = &text[i + 1..];
        r == "any time" || r.starts_with("from ") || r.starts_with("each UTXO's confirmation + ")
    })
}

impl Part {
    /// Its keys as mr wrote them ("@0, @1").
    pub(crate) fn keys(&self) -> &str {
        keys_end(&self.text).map_or(&self.text, |i| &self.text[..i])
    }

    /// Its locks as mr wrote them ("from height 1,260,000 (reached)").
    pub(crate) fn when(&self) -> &str {
        keys_end(&self.text).map_or("", |i| &self.text[i + 1..])
    }

    /// Whether several keys can each use it alone ("1 of @0, @1, @2").
    pub(crate) fn one_key_of_several(&self) -> bool {
        self.keys().starts_with("1 of ")
    }

    /// Whether people who need nobody else's key can each use it: "1 of @0, @1", "one of @0 or
    /// @1 + @2", a group mr does not list, or no key at all. One quorum of two or more ("2 of @0,
    /// @1, @2") is not: that is the holders together.
    fn several_can_use_it(&self) -> bool {
        self.one_key_of_several()
            || self.keys().starts_with("one of ")
            || self.keys().starts_with("a quorum over ")
            || self.keys() == "no key"
    }
}

/// The floor of a wait wallet (every part with a wait also has a `from` lock).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Floor {
    #[default]
    None,
    /// A height floor (ordered).
    Height(i64),
    /// A calendar floor (YYYY-MM-DD).
    Calendar(String),
}

/// A label read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pub parts: Vec<Part>,
    /// A wait wallet: some part has a relative lock.
    pub is_wait: bool,
    /// N: the smallest block count; only when every relative lock counts blocks.
    pub wait_blocks: Option<u64>,
    /// `<WAIT>`.
    pub wait_words: Option<String>,
    /// Some relative lock counts seconds.
    pub seconds_wait: bool,
    /// The epoch date H: the smallest `from height` of the date parts.
    pub epoch_date: Option<i64>,
    /// The earliest calendar date among the date parts.
    pub calendar_date: Option<String>,
    /// The floor.
    pub floor: Floor,
    /// A coin's opening is one height (no date in play) and some `from height` lock is in it.
    pub ordered: bool,
}

/// Item 1 of SP-8: the subtitle's kind part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Subtitle {
    /// T-WS-01.
    WaitDated,
    /// T-WS-02.
    Wait,
    /// T-WS-03.
    Date,
    /// Nothing.
    Neither,
    /// T-WS-31.
    Floor,
}

/// The dates of a wallet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dates {
    None,
    Epoch(i64),
    Calendar(String),
    Both(i64, String),
}

/// Item 4: the card family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Card {
    Wait,
    Date,
}

/// Item 5: the deposits lead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lead {
    /// A date wallet: no deposits section.
    NoSection,
    /// T-WS-11 (with T-WS-12 or T-WS-25 when dated).
    Plain,
    /// T-WS-34.
    Ordered,
    /// T-WS-33.
    CalendarFloor,
}

/// The one case of each of SP-8 items 1, 4 and 5 (and the dates the notes of item 2 read).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Classes {
    pub subtitle: Subtitle,
    pub dates: Dates,
    pub card: Card,
    pub lead: Lead,
}

/// SP-2: the receive descriptor of wallet (k, e): label begins `member (e, 0) `, last `; ` part
/// `shape k (id ...)`, not a change chain.
pub fn wallet_descriptor(descs: &[WatchDescriptor], k: usize, e: u64) -> Option<&WatchDescriptor> {
    descs.iter().find(|w| {
        !w.change
            && title::member_of(&w.label) == Some((e, 0))
            && title::shape_of(&w.label) == Some(k)
    })
}

/// The change descriptor of wallet (k, c): the one right after wallet (k, c)'s receive descriptor.
pub(crate) fn change_descriptor(
    descs: &[WatchDescriptor],
    k: usize,
    c: u64,
) -> Option<&WatchDescriptor> {
    let r = wallet_descriptor(descs, k, c)?;
    let at = descs.iter().position(|w| std::ptr::eq(w, r))?;
    descs.get(at + 1).filter(|w| w.change)
}

/// A number with comma separators.
fn number(t: &str) -> Option<u64> {
    let digits: String = t.chars().filter(|c| *c != ',').collect();
    (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
        .then(|| digits.parse().ok())?
}

/// `YYYY-MM-DD`.
fn is_date(d: &str) -> bool {
    let b = d.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && d.bytes().filter(u8::is_ascii_digit).count() == 8
}

fn lock_of(w: &str) -> Option<Lock> {
    if w == "any time" {
        return Some(Lock::AnyTime);
    }
    if let Some(rest) = w.strip_prefix("each UTXO's confirmation + ") {
        let (n, word) = rest.split_once(' ').unwrap_or((rest, ""));
        let word = word.split(' ').next().unwrap_or("");
        let seconds = match word {
            "block" | "blocks" => false,
            "second" | "seconds" => true,
            _ => return None,
        };
        return Some(Lock::Wait {
            n: number(n)?,
            seconds,
        });
    }
    let rest = w.strip_prefix("from ")?;
    if let Some(h) = rest.strip_prefix("height ") {
        let h = h.split(" (").next().unwrap_or(h);
        return Some(Lock::FromHeight(i64::try_from(number(h)?).ok()?));
    }
    if rest == "after the year 9999" {
        return Some(Lock::FromNever);
    }
    is_date(rest).then(|| Lock::FromDate(rest.to_owned()))
}

fn part_of(text: &str) -> Option<Part> {
    let cut = keys_end(text)?;
    let locks: Option<Vec<Lock>> = plain::locks(&text[cut + 1..])
        .into_iter()
        .map(lock_of)
        .collect();
    let locks = locks?;
    let wait = locks.iter().any(|l| matches!(l, Lock::Wait { .. }));
    let from = locks
        .iter()
        .any(|l| matches!(l, Lock::FromHeight(_) | Lock::FromDate(_) | Lock::FromNever));
    let kind = match (wait, from) {
        (false, false) => PartKind::Open,
        (true, false) => PartKind::Wait,
        (false, true) => PartKind::Date,
        (true, true) => PartKind::Floored,
    };
    Some(Part {
        text: text.to_owned(),
        locks,
        kind,
    })
}

/// A part's latest `from height`, if it has one.
fn latest_height(p: &Part) -> Option<i64> {
    p.locks
        .iter()
        .filter_map(|l| match l {
            Lock::FromHeight(h) => Some(*h),
            _ => None,
        })
        .max()
}

/// A part's latest calendar date, if it has one.
fn latest_date(p: &Part) -> Option<&str> {
    p.locks
        .iter()
        .filter_map(|l| match l {
            Lock::FromDate(d) => Some(d.as_str()),
            _ => None,
        })
        .max()
}

fn words_of(n: u64, seconds: bool) -> String {
    if seconds {
        mr_codec::hot::days_text(i128::from(n))
    } else {
        wait_text(u32::try_from(n).unwrap_or(u32::MAX))
    }
}

/// Read a receive label; `None` when it is not a form this reading knows.
pub fn read_label(label: &str) -> Option<Reading> {
    let all: Vec<&str> = label.split("; ").collect();
    let (head, rest) = all.split_first()?;
    let (shape, paths) = rest.split_last()?;
    if !head.starts_with("member (") || !head.contains(": chain ") || !shape.starts_with("shape ") {
        return None;
    }
    // mr writes `row: <row>` into every variant's label; it is not a path part.
    let paths: Vec<&str> = paths
        .iter()
        .copied()
        .filter(|p| !p.starts_with("row: "))
        .collect();
    if paths.is_empty() {
        return None;
    }
    let parts: Vec<Part> = paths
        .iter()
        .map(|p| part_of(p))
        .collect::<Option<Vec<_>>>()?;
    let waits: Vec<(u64, bool)> = parts
        .iter()
        .flat_map(|p| p.locks.iter())
        .filter_map(|l| match l {
            Lock::Wait { n, seconds } => Some((*n, *seconds)),
            _ => None,
        })
        .collect();
    let is_wait = !waits.is_empty();
    let seconds_wait = waits.iter().any(|(_, s)| *s);
    let smallest = |secs: bool| {
        waits
            .iter()
            .filter(|(_, s)| *s == secs)
            .map(|(n, _)| *n)
            .min()
    };
    let wait_blocks = if seconds_wait { None } else { smallest(false) };
    let wait_words = match (smallest(false), smallest(true)) {
        (None, None) => None,
        (Some(b), None) => Some(words_of(b, false)),
        (None, Some(s)) => Some(words_of(s, true)),
        (Some(b), Some(s)) => {
            // Each distinct wait's text, in label order of first appearance.
            let first_block = waits.iter().position(|(_, sec)| !*sec);
            let first_secs = waits.iter().position(|(_, sec)| *sec);
            let (bw, sw) = (words_of(b, false), words_of(s, true));
            Some(if first_block <= first_secs {
                format!("{bw} or {sw}")
            } else {
                format!("{sw} or {bw}")
            })
        }
    };
    let date_parts = parts.iter().filter(|p| p.kind == PartKind::Date);
    let epoch_date = date_parts.clone().filter_map(latest_height).min();
    let calendar_date = date_parts.filter_map(latest_date).min().map(str::to_owned);
    let wait_parts: Vec<&Part> = parts
        .iter()
        .filter(|p| matches!(p.kind, PartKind::Wait | PartKind::Floored))
        .collect();
    let floored = !wait_parts.is_empty() && wait_parts.iter().all(|p| p.kind == PartKind::Floored);
    // A date holds the coins only when every heir who can ever spend waits for one: beside another
    // heir's height it holds nothing back.
    let every_date = wait_parts
        .iter()
        .filter(|p| !p.locks.contains(&Lock::FromNever))
        .all(|p| latest_date(p).is_some());
    let floor = if !floored {
        Floor::None
    } else if let Some(d) = wait_parts
        .iter()
        .filter(|_| every_date)
        .filter_map(|p| latest_date(p))
        .min()
    {
        Floor::Calendar(d.to_owned())
    } else if let Some(h) = wait_parts.iter().filter_map(|p| latest_height(p)).min() {
        Floor::Height(h)
    } else {
        Floor::None
    };
    let any_from_height = parts.iter().any(|p| latest_height(p).is_some());
    let any_from_date = parts.iter().any(|p| latest_date(p).is_some());
    let ordered = is_wait && !seconds_wait && any_from_height && !any_from_date;
    Some(Reading {
        parts,
        is_wait,
        wait_blocks,
        wait_words,
        seconds_wait,
        epoch_date,
        calendar_date,
        floor,
        ordered,
    })
}

/// The one case of each item of the wallet screen a reading falls in.
pub fn classes(r: &Reading) -> Classes {
    let dates = match (r.epoch_date, &r.calendar_date) {
        (None, None) => Dates::None,
        (Some(h), None) => Dates::Epoch(h),
        (None, Some(d)) => Dates::Calendar(d.clone()),
        (Some(h), Some(d)) => Dates::Both(h, d.clone()),
    };
    let subtitle = match (r.is_wait, &r.floor, &dates) {
        (true, Floor::Height(_) | Floor::Calendar(_), _) => Subtitle::Floor,
        (true, Floor::None, Dates::None) => Subtitle::Wait,
        (true, Floor::None, _) => Subtitle::WaitDated,
        (false, _, Dates::None) => Subtitle::Neither,
        (false, _, _) => Subtitle::Date,
    };
    let lead = match (r.is_wait, &r.floor) {
        (false, _) => Lead::NoSection,
        (true, Floor::Calendar(_)) => Lead::CalendarFloor,
        (true, _) if r.ordered => Lead::Ordered,
        (true, _) => Lead::Plain,
    };
    Classes {
        subtitle,
        dates,
        card: if r.is_wait { Card::Wait } else { Card::Date },
        lead,
    }
}

/// `<DAYS TO DATE>` for a height date H above `blocks` (R2: the equal case is not built).
pub fn days_to_date(h: i64, blocks: u64) -> Option<String> {
    let blocks = i64::try_from(blocks).ok()?;
    let d = u32::try_from(h.checked_sub(blocks)?)
        .ok()
        .filter(|d| *d >= 1)?;
    Some(wait_text(d))
}

/// The wallet's open height at `blocks` given the confirmations of its oldest counted output
/// (`None`: no confirmed output, a coin confirmed in the next block).
pub fn wallet_open_height(
    r: &Reading,
    blocks: u64,
    oldest_confirmations: Option<u64>,
) -> Option<u64> {
    let h = match oldest_confirmations {
        Some(c) => blocks.saturating_sub(c).saturating_add(1),
        None => blocks.saturating_add(1),
    };
    r.coin_open_height(h)
}

/// Whether the date `d` can come before block `open`, seen from the tip `(blocks, mediantime)`: a date
/// more than twice as far off as the block, at 600 seconds a block, is no news beside it.
pub(crate) fn date_can_come_first(d: &str, open: u64, (blocks, mediantime): (u64, u64)) -> bool {
    let left = i64::try_from(open.saturating_sub(blocks).saturating_mul(1_200)).unwrap_or(i64::MAX);
    let tip = i64::try_from(mediantime).unwrap_or(i64::MAX);
    crate::dashboard::grid::date_unix(d).is_some_and(|at| at.saturating_sub(tip) <= left)
}

/// Which `from <YYYY-MM-DD>` dates of a label are passed at a read. Every date is judged by itself:
/// a refuge can give each heir a date of their own. The default passes none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Passed<'a> {
    /// The date mr's own time deadline of the epoch says is passed, by its exact time.
    first: Option<&'a str>,
    /// Every date whose day began before this time is passed.
    time: Option<u64>,
    /// The tip's height and median time, where a date still ahead is weighed against its heir's wait.
    tip: Option<(u64, u64)>,
}

impl Passed<'_> {
    /// Each date by its day (BIP 113 compares a lock with the tip's median time).
    pub(crate) fn by_day(mediantime: u64) -> Self {
        Self {
            first: None,
            time: Some(mediantime),
            tip: None,
        }
    }

    /// Seen from the tip (`blocks`, `mediantime`): an heir whose own wait ends after their date is
    /// held by the wait alone ([`Reading::coin_open_height_reached`]).
    pub(crate) fn at_tip(mut self, blocks: u64, mediantime: u64) -> Self {
        self.tip = Some((blocks, mediantime));
        self
    }

    /// Whether the date `d`, still ahead, will be passed at block `at`, at 600 seconds a block.
    pub(crate) fn passed_by(self, d: &str, at: u64) -> bool {
        self.tip
            .zip(crate::dashboard::grid::date_unix(d))
            .is_some_and(|((blocks, time), d)| {
                let ahead = u64::try_from(d).unwrap_or(0).saturating_sub(time);
                blocks.saturating_add(ahead.div_ceil(600)) <= at
            })
    }

    /// The tip's own UTC day counts as passed.
    pub(crate) fn own_day(mediantime: u64) -> Self {
        Self::by_day(mediantime.saturating_add(1))
    }

    /// Whether the date `d` is passed.
    pub fn date(self, d: &str) -> bool {
        let time = self.time.and_then(|t| i64::try_from(t).ok());
        self.first == Some(d)
            || time
                .zip(crate::dashboard::grid::date_unix(d))
                .is_some_and(|(time, d)| d < time)
    }
}

impl Reading {
    /// The dates of this main wallet's label that are passed. `open`: whether mr's time deadline of
    /// the epoch, which is the label's earliest date with its exact time, is below the tip's median
    /// time; no date is passed before it, and a later date is judged by its own day.
    pub fn passed(&self, open: bool, mediantime: u64) -> Passed<'_> {
        if !open {
            return Passed::default();
        }
        let dates = self.parts.iter().flat_map(|p| p.locks.iter());
        Passed {
            first: dates
                .filter_map(|l| match l {
                    Lock::FromDate(d) => Some(d.as_str()),
                    _ => None,
                })
                .min(),
            time: Some(mediantime),
            tip: None,
        }
    }

    /// Whether somebody besides the holder of one path can spend now: more than one path is open at
    /// any time, or several people can each use the one that is.
    pub fn others_open_now(&self) -> bool {
        let mut open = self.parts.iter().filter(|p| p.kind == PartKind::Open);
        match (open.next(), open.next()) {
            (Some(only), None) => only.several_can_use_it(),
            (_, second) => second.is_some(),
        }
    }

    /// Whether a complete heir path with no relative wait has opened. Dates in a
    /// descriptor label have day precision. The tip's own UTC day counts as
    /// reached for this label. Only mr compares median time past with the exact
    /// lock time, which may still be later on that day.
    pub(crate) fn independent_path_open(&self, blocks: u64, mediantime: u64) -> bool {
        let date = super::texts::block_date(mediantime);
        self.parts.iter().any(|p| {
            p.kind == PartKind::Date
                && p.locks.iter().all(|lock| match lock {
                    Lock::FromHeight(h) => u64::try_from(*h).is_ok_and(|h| h <= blocks),
                    Lock::FromDate(d) => d <= &date,
                    _ => false,
                })
        })
    }

    /// Opening height using only calendar information the displayed tip proves; the tip's own UTC
    /// day counts as reached (the same rule as [`Self::independent_path_open`]).
    pub(crate) fn opening_at_tip(&self, confirmation: u64, mediantime: u64) -> Option<u64> {
        self.coin_open_height_reached(confirmation, Passed::own_day(mediantime))
    }

    /// Whether an heir with a wait can spend a coin confirmed in the next block sooner than every heir
    /// who has a block or a date and no wait, a block counted as 600 seconds. No such block or date
    /// is then the coin's first opening, and it does not come before the wait ends.
    pub(crate) fn wait_ends_first(&self, blocks: u64, mediantime: u64) -> bool {
        let left = |p: &Part| {
            p.locks.iter().try_fold(0u64, |most, l| {
                let left = match l {
                    Lock::AnyTime => 0,
                    Lock::Wait { n, seconds: true } => *n,
                    Lock::Wait { n, .. } => n.saturating_add(1).saturating_mul(600),
                    Lock::FromHeight(h) => u64::try_from(*h)
                        .ok()?
                        .saturating_sub(blocks)
                        .saturating_mul(600),
                    Lock::FromDate(d) => u64::try_from(crate::dashboard::grid::date_unix(d)?)
                        .ok()?
                        .saturating_sub(mediantime),
                    Lock::FromNever => return None,
                };
                Some(most.max(left))
            })
        };
        let first = |waits: bool| {
            self.parts
                .iter()
                .filter(|p| p.kind != PartKind::Open && (p.kind != PartKind::Date) == waits)
                .filter_map(left)
                .min()
        };
        first(true)
            .zip(first(false))
            .is_some_and(|(wait, own)| wait < own)
    }

    /// Whether the deposit sentence can use a single opening height or the
    /// shortest waits without giving one path another path's floor.
    pub(crate) fn one_deposit_sentence(&self, blocks: u64) -> bool {
        if self.ordered && wallet_open_height(self, blocks, None).is_some() {
            return true;
        }
        let mut common = None;
        for part in &self.parts {
            let floor = match part.locks.as_slice() {
                [Lock::AnyTime] | [Lock::FromDate(_) | Lock::FromHeight(_)] => continue,
                [Lock::Wait { .. }] => None,
                [Lock::Wait { .. }, Lock::FromDate(d)] | [Lock::FromDate(d), Lock::Wait { .. }] => {
                    Some(d)
                }
                _ => return false,
            };
            if *common.get_or_insert(floor) != floor {
                return false;
            }
        }
        true
    }

    /// Preserve conjunctions and separate paths when there is no single opening height.
    pub(crate) fn spending_conditions(&self) -> String {
        let paths = self
            .parts
            .iter()
            .filter(|p| p.kind != PartKind::Open)
            .map(|p| p.text.as_str())
            .collect::<Vec<_>>();
        if paths.is_empty() {
            return refugium_words::wallet::OPENING_TIME_UNAVAILABLE.to_owned();
        }
        refugium_words::wallet::heir_spending_conditions(paths.join(" or "))
    }

    /// The open height of a coin first confirmed at height `h` (SP-2 A coin's opening): each heir
    /// part opens at the latest of its locks, the coin at the earliest of the parts whose locks
    /// are all heights; none for a label with a seconds wait.
    pub fn coin_open_height(&self, h: u64) -> Option<u64> {
        self.coin_open_height_reached(h, Passed::default())
    }

    /// SP-2 Unordered locks, separate parts: an heir part whose every lock is a passed date has
    /// opened, so the coin is open now and has no block to name.
    pub fn date_part_open(&self, passed: Passed) -> bool {
        self.parts.iter().any(|p| {
            p.kind == PartKind::Date
                && p.locks
                    .iter()
                    .all(|l| matches!(l, Lock::FromDate(d) if passed.date(d)))
        })
    }

    /// [`Self::coin_open_height`] with the dates the holder's screen knows are `passed`: a
    /// `from <date>` lock of such a date (SP-2 "Once one is reached the opening is one answer
    /// again") does not hold its part, so a wait beside a reached floor date opens at h + N. A part
    /// whose locks are passed dates only has opened (SP-2 "the reached one for separate parts"):
    /// the coin is open now and this answers none ([`Self::date_part_open`]), never a later block
    /// of another part. With the tip ([`Passed::at_tip`]), a part whose wait ends after its date opens
    /// at the end of that wait; when every part still waits for a date, this answers none as before.
    pub fn coin_open_height_reached(&self, h: u64, passed: Passed) -> Option<u64> {
        if self.seconds_wait || self.date_part_open(passed) {
            return None;
        }
        let first = |passed: Passed| {
            self.parts
                .iter()
                .filter(|p| p.kind != PartKind::Open)
                .filter_map(|p| self.part_open_height(p, h, passed))
                .min()
        };
        first(Passed {
            tip: None,
            ..passed
        })?;
        first(passed)
    }

    /// The earliest date still ahead that can open a coin first confirmed at `h` before the height
    /// [`Self::coin_open_height_reached`] gives it: that of an heir who waits for the date too and
    /// whose own wait ends sooner. None when the coin has no height, or has opened at the tip
    /// (`blocks`, `mediantime`).
    pub(crate) fn date_before_height(
        &self,
        h: u64,
        (blocks, mediantime): (u64, u64),
        passed: Passed,
    ) -> Option<String> {
        let open = self
            .coin_open_height_reached(h, passed)
            .filter(|open| *open > blocks)?;
        self.parts
            .iter()
            .filter(|p| p.kind == PartKind::Floored)
            .filter_map(|p| {
                let date = latest_date(p).filter(|d| !passed.date(d))?;
                // Where this path opens with every date behind it.
                let at = self.part_open_height(p, h, Passed::by_day(i64::MAX.unsigned_abs()))?;
                (at < open && date_can_come_first(date, open, (blocks, mediantime))).then_some(date)
            })
            .min()
            .map(str::to_owned)
    }

    /// When the one heir part `p` opens for a coin first confirmed at `h`, `passed` as in
    /// [`Self::coin_open_height_reached`]; none when that is no height.
    pub(crate) fn part_open_height(&self, p: &Part, h: u64, passed: Passed) -> Option<u64> {
        let mut at = 0u64;
        let mut heights = false;
        let mut dated = false;
        let mut ahead: Option<&str> = None;
        for l in &p.locks {
            at = at.max(match l {
                Lock::Wait { n, .. } => {
                    heights = true;
                    h.saturating_add(*n)
                }
                Lock::FromHeight(x) => {
                    heights = true;
                    u64::try_from(*x).ok()?
                }
                Lock::AnyTime => {
                    heights = true;
                    0
                }
                Lock::FromDate(d) if passed.date(d) => {
                    dated = true;
                    0
                }
                Lock::FromDate(d) if p.kind == PartKind::Floored => {
                    ahead = ahead.max(Some(d));
                    0
                }
                Lock::FromDate(_) | Lock::FromNever => return None,
            });
        }
        if ahead.is_some_and(|d| !passed.passed_by(d, at)) {
            return None;
        }
        (heights || !dated).then_some(at)
    }
}

#[cfg(test)]
mod boundary_tests {
    use super::*;

    fn lab(p: &str) -> String {
        format!(
            "member (0, 0) [card 0af3092e]: chain 0, change chain 1; {p}; shape 0 (id 41a87051)"
        )
    }
    const PATHS: &str =
        "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2025-05-18";

    /// rw#238 s1 I-2: the tip's own UTC day counts as reached.
    #[test]
    fn opening_at_tip_counts_the_locks_own_day_as_reached() {
        let r = read_label(&lab(PATHS)).expect("label");
        // 2025-05-17 23:59:59 UTC: the lock's day is still ahead.
        assert_eq!(r.opening_at_tip(300_000, 1_747_526_399), Some(352_560));
        // This label compares calendar days. It does not establish transaction finality.
        assert_eq!(r.opening_at_tip(300_000, 1_747_526_400), None);
        // 2025-05-18 12:00 UTC: the lock's own day is reached.
        assert_eq!(r.opening_at_tip(300_000, 1_747_569_600), None);
        // 2025-05-19 00:00:01 UTC.
        assert_eq!(r.opening_at_tip(300_000, 1_747_612_801), None);
    }

    #[test]
    fn independent_path_counts_the_locks_own_day_as_reached() {
        let r = read_label(&lab("@0 any time; @1 from 2025-05-18")).expect("label");
        assert!(!r.independent_path_open(1, 1_747_526_399)); // 2025-05-17 23:59:59 UTC
        assert!(r.independent_path_open(1, 1_747_569_600)); // 2025-05-18 12:00 UTC
        assert!(r.independent_path_open(1, 1_747_612_801)); // 2025-05-19 00:00:01 UTC
    }

    #[test]
    fn from_never_is_not_open() {
        let r = read_label(&lab("@0 any time; @1 from after the year 9999")).expect("label");
        assert!(!r.independent_path_open(5_000_000, 4_000_000_000));
    }
}

#[test]
fn change_requires_the_immediate_successor_to_be_change() {
    let receive = WatchDescriptor {
        label: "member (2, 0) [card 7cd98b1f]: chain 0, change chain 1; shape 1 (id 4452bccb)"
            .into(),
        descriptor: "receive".into(),
        change: false,
        discovery: false,
    };
    let mut pair = [receive.clone(), receive];
    assert!(wallet_descriptor(&pair, 1, 2).is_some());
    assert!(change_descriptor(&pair, 1, 2).is_none());
    pair[1].change = true;
    assert!(change_descriptor(&pair, 1, 2).is_some_and(|w| std::ptr::eq(w, &pair[1])));
}
