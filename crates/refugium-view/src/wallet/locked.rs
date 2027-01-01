//! The same opening calculation for a prospective deposit and a coin already here.
//! A waiting path and an absolute lock can have different clocks. Keep both until
//! they are comparable, and never turn a missing block time into permission to spend.
mod display;
use super::{Lock, Part, read_label};
use crate::dashboard::format::{Dating, Tip, height_when, when};
use crate::send::timing;
use miniscript::{Descriptor, DescriptorPublicKey, policy::Liftable};

/// What is known of the deposit when reading its paths.
#[derive(Debug, Clone, Copy)]
pub enum CoinAt {
    /// Not sent yet.
    New,
    /// Seen, but the wait has not started.
    Unconfirmed,
    /// Included in a block.
    Confirmed {
        /// Block of inclusion.
        height: u64,
        /// Median time of the preceding block, if read.
        before: Option<u64>,
    },
}
/// Earliest opening of any path for this coin at the supplied tip.
#[derive(Debug, PartialEq, Eq)]
pub enum Opens {
    /// A path needs nothing more.
    Now,
    /// The remaining alternatives in label order.
    Later(String),
    /// No path opens before the year 10000.
    Never,
    /// Missing information, with no path known to be open.
    Unread,
}
/// A readable WSH wallet with no path open at creation.
#[derive(Clone, Debug)]
pub struct Locked {
    paths: Vec<Path>,
}

#[derive(Debug, Clone)]
struct Path {
    who: String,
    raw_time: Option<u32>,
    together: bool,
    block: Option<i64>,
    time: Option<u64>,
    wait: Option<u32>,
    never: bool,
}

impl Path {
    fn read(part: &Part, dates: &[u32]) -> Option<Self> {
        let mut p = Self {
            who: display::who(part.keys()),
            raw_time: None,
            together: match crate::balance::plain::keys_of(part.keys()) {
                Some((m, _)) => m > 1,
                // "@0 + 1 of @1, @2", "one of @0 or @1 + @2", a cut list: mr's own words, and a
                // wallet that is locked whatever they say. One key alone may do for one of them.
                None => !part
                    .keys()
                    .strip_prefix("one of ")
                    .is_some_and(|sets| sets.split(" or ").any(|set| !set.contains(" + "))),
            },
            block: None,
            time: None,
            wait: None,
            never: part.text.contains("estimated after the year 9999"),
        };
        for lock in &part.locks {
            match lock {
                Lock::AnyTime => return None,
                Lock::FromNever => p.never = true,
                Lock::FromHeight(h) => p.block = p.block.max(Some(*h)),
                Lock::FromDate(day) => {
                    // mr prints the UTC day only. Use the latest timestamp on that
                    // day, so a second path at midnight cannot open this one early.
                    let latest = dates
                        .iter()
                        .copied()
                        .filter(|&t| {
                            t >= timing::TIME_THRESHOLD
                                && chrono::DateTime::from_timestamp(i64::from(t), 0)
                                    .is_some_and(|dt| dt.date_naive().to_string() == *day)
                        })
                        .max()?;
                    p.raw_time = p.raw_time.max(Some(latest));
                    p.time = p.time.max(Some(timing::midnight(u64::from(latest))));
                }
                Lock::Wait { n, seconds } => {
                    let units = if *seconds { n.div_ceil(512) } else { *n };
                    if !(1..=65535).contains(&units) {
                        return None;
                    }
                    let seq =
                        u32::try_from(units).ok()? | if *seconds { timing::TIME_FLAG } else { 0 };
                    if p.wait
                        .is_some_and(|old| (old ^ seq) & timing::TIME_FLAG != 0)
                    {
                        return None;
                    }
                    p.wait = p.wait.max(Some(seq));
                }
            }
        }
        Some(p)
    }
    fn never(&self, tip: Tip) -> bool {
        self.never
            || self
                .block
                .is_some_and(|h| height_when(h, tip, false) == "estimated after the year 9999")
    }
    fn missing(&self, coin: CoinAt, tip: Tip) -> Option<Needs> {
        let mut m = Needs::default();
        if let Some(h) = self.block.filter(|&h| h > tip.height) {
            m.block = h.try_into().ok()?;
        }
        let median = u64::try_from(tip.time).ok()?;
        if let Some(t) = self.time.filter(|&t| t >= median) {
            m.day = t;
        }
        if let Some(seq) = self.wait {
            let timed = seq & timing::TIME_FLAG != 0;
            let n = u64::from(seq & 0xffff);
            if let CoinAt::Confirmed { height, before } = coin {
                if timed {
                    let end = before?.checked_add(n * 512)?;
                    if end > median {
                        m.day = m.day.max(timing::midnight(end));
                    }
                } else {
                    let at = height.checked_add(n)?;
                    if at > u64::try_from(tip.height).ok()?.checked_add(1)? {
                        m.block = m.block.max(at);
                    }
                }
            } else if timed {
                m.units = seq;
            } else {
                m.blocks = seq;
            }
        }
        Some(m)
    }
}

#[derive(Default, PartialEq, Eq)]
struct Needs {
    block: u64,
    day: u64,
    blocks: u32,
    units: u32,
}
impl Needs {
    fn no_later(&self, b: &Self) -> bool {
        self.block <= b.block
            && self.day <= b.day
            && self.blocks <= b.blocks
            && self.units <= b.units
    }
    fn text(&self, tip: Tip, plural: bool) -> String {
        let mut text = String::new();
        if self.block > 0 {
            text = when(self.block as i64, Dating::Live(tip));
        }
        if self.day > 0 {
            if !text.is_empty() {
                text.push_str(refugium_words::wallet::LOCK_NOT_BEFORE);
            }
            text += &timing::calendar(self.day);
        }
        let wait = self.blocks.max(self.units);
        if wait > 0 {
            if !text.is_empty() {
                text.push_str(refugium_words::wallet::LOCK_AND_AT_LEAST);
            }
            text += &timing::wait_text(wait);
            text += if plural {
                " after they confirm"
            } else {
                " after it confirms"
            };
        }
        text
    }
}
impl Locked {
    /// Read the descriptor and its corresponding mr receive label together.
    pub fn read(descriptor: &str, label: &str) -> Option<Self> {
        if !descriptor.starts_with("wsh(") {
            return None;
        }
        let reading = read_label(label)?;
        let d = descriptor.parse::<Descriptor<DescriptorPublicKey>>().ok()?;
        let dates = d.lift().ok()?.absolute_timelocks();
        let paths = reading
            .parts
            .iter()
            .map(|p| Path::read(p, &dates))
            .collect::<Option<_>>()?;
        Some(Self { paths })
    }
    /// Absolute locks already reached on paths that take a new deposit
    /// without a wait, in height order and then calendar order.
    pub fn open_locks(&self, tip: Tip) -> String {
        let mut locks = std::collections::BTreeSet::new();
        for p in &self.paths {
            if p.never(tip) || p.missing(CoinAt::New, tip) != Some(Needs::default()) {
                continue;
            }
            if let Some(h) = p.block {
                locks.insert((false, h));
            }
            if let Some(t) = p.time {
                locks.insert((true, t as i64));
            }
        }
        let words = locks
            .into_iter()
            .map(|(date, n)| {
                if date {
                    timing::calendar(n as u64)
                } else {
                    crate::dashboard::format::block(n)
                }
            })
            .collect::<Vec<_>>();
        super::who::join(&words.iter().map(String::as_str).collect::<Vec<_>>())
    }

    /// The picker names the wallet in its heading. Above an address use the
    /// longer warning, whether or not this choice also needs acknowledgment.
    pub fn deposit(&self, tip: Tip, picker: bool) -> String {
        use refugium_words::wallet as w;
        match self.opens(CoinAt::New, tip) {
            Opens::Later(when) => {
                (if picker { w::LW_12 } else { w::LW_10 }).replace("{when}", &when)
            }
            Opens::Now => w::LW_16.replace("{locks}", &self.open_locks(tip)),
            Opens::Never => w::LW_11.into(),
            Opens::Unread => String::new(),
        }
    }
    /// Compute opening from this tip alone. The block after the tip is the
    /// candidate inclusion height for a relative block wait.
    pub fn opens(&self, coin: CoinAt, tip: Tip) -> Opens {
        Self::across(std::iter::once((self, coin)), tip)
    }
    /// Aggregate the paths of funded members without losing each coin's own starting point.
    pub(crate) fn across<'a>(
        members: impl IntoIterator<Item = (&'a Self, CoinAt)>,
        tip: Tip,
    ) -> Opens {
        let mut plural = false;
        let mut needs = Vec::<Needs>::new();
        let mut unread = false;
        for (wallet, coin) in members {
            plural |= matches!(coin, CoinAt::Unconfirmed);
            for p in &wallet.paths {
                if p.never(tip) {
                    continue;
                }
                let Some(m) = p.missing(coin, tip) else {
                    unread = true;
                    continue;
                };
                if m == Needs::default() {
                    return Opens::Now;
                }
                if needs.iter().any(|old| old.no_later(&m)) {
                    continue;
                }
                needs.retain(|old| !m.no_later(old));
                needs.push(m);
            }
        }
        if unread {
            return Opens::Unread;
        }
        if needs.is_empty() {
            return Opens::Never;
        }
        let mut lines = Vec::new();
        for n in needs {
            let line = n.text(tip, plural);
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
        let mut text = lines.join(", or ");
        if lines.len() > 1 {
            text += refugium_words::wallet::LOCK_FIRST_SUFFIX;
        }
        Opens::Later(text)
    }
}
pub(crate) fn never_opens(desc: &mr_codec::api::WatchDescriptor, blocks: u64, median: u64) -> bool {
    Locked::read(&desc.descriptor, &desc.label).is_some_and(|w| {
        w.opens(
            CoinAt::New,
            Tip {
                height: blocks as i64,
                time: median as i64,
            },
        ) == Opens::Never
    })
}

#[cfg(test)]
mod tests;

impl Locked {
    /// Sequence, absolute lock (the actual consensus value), and key requirement.
    pub(crate) fn requirements(&self, tip: Tip) -> Vec<(u32, u32, bool)> {
        self.paths
            .iter()
            .filter(|p| !p.never(tip))
            .map(|p| {
                (
                    p.wait.unwrap_or(0),
                    p.raw_time
                        .or_else(|| p.block.and_then(|h| h.try_into().ok()))
                        .unwrap_or(0),
                    p.together,
                )
            })
            .collect()
    }
}
