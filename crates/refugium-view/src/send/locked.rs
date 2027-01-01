//! Payment answers for WSH wallets without an any-time path.
//! Sequence zero identifies a date-only answer in the UI, never a wire sequence.
use super::{
    rest::Rested,
    schedule::{self, Choice, Schedule},
    texts::*,
    timing,
};
use crate::{
    balance::{read::Counted, sbtc},
    dashboard::format::Tip,
    wallet::{
        Coin,
        locked::{CoinAt, Locked, Opens},
    },
};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Plan {
    paths: Vec<(u32, u32, bool)>,
    pub open: String,
}
fn calendar(t: u32) -> bool {
    t >= timing::TIME_THRESHOLD
}
fn matches_wait(seq: u32, limit: u32) -> bool {
    seq != 0 && seq <= limit && (seq ^ limit) & timing::TIME_FLAG == 0
}
fn includes(lock: u32, height: u32) -> bool {
    lock == 0 || (calendar(lock) == calendar(height) && lock <= height)
}
pub(super) fn tip(c: &Counted) -> Tip {
    Tip {
        height: c.blocks as i64,
        time: c.epochs.mediantime as i64,
    }
}
pub(crate) fn plan(w: &Locked, tip: Tip) -> Schedule {
    let paths = w.requirements(tip);
    let mut groups = BTreeMap::<Choice, Vec<u32>>::new();
    for &(sequence, h, together) in &paths {
        let choice = Choice {
            sequence,
            together: sequence != 0 && together,
            dated: if sequence == 0 { calendar(h) } else { h > 0 },
        };
        let dates = groups.entry(choice).or_default();
        if h > 0 {
            dates.push(h);
        }
    }
    let mut s = Schedule::default();
    for (a, mut dates) in groups {
        dates.sort_unstable();
        dates.dedup();
        let ambiguous = a.sequence & timing::TIME_FLAG != 0
            && paths.iter().any(|&(other, _, _)| {
                other != a.sequence
                    && other & timing::TIME_FLAG != 0
                    && timing::days(other & 65535) == timing::days(a.sequence & 65535)
            });
        if ambiguous
            || dates
                .first()
                .zip(dates.last())
                .is_some_and(|(&x, &y)| calendar(x) != calendar(y))
        {
            s.hidden = true;
            continue;
        }
        s.answers.push((a, dates));
    }
    s.answers.sort_by_key(|(a, _)| a.order());
    s.locked = Some(Plan {
        paths,
        open: w.open_locks(tip),
    });
    s
}
pub(crate) fn label(a: Choice) -> String {
    if a.sequence == 0 {
        return (if a.dated { LW_41 } else { LW_40 }).into();
    }
    if a.together {
        return a.label();
    }
    (if a.dated { LW_43 } else { LW_42 }).replace("{wait}", &timing::wait_text(a.sequence))
}
pub(super) fn available(
    a: Choice,
    dates: &[u32],
    coins: &[super::rest::Coin],
    c: &Counted,
) -> Rested {
    let h = c.blocks;
    let t = c.epochs.mediantime;
    if let Some(line) = schedule::date_off(dates, a.sequence, h, t) {
        return Rested::off(line);
    }
    if a.sequence == 0 {
        let mut lines = vec![];
        if dates.len() == schedule::reached(dates, h, t).len() {
            lines.push(
                (if a.dated { LW_69 } else { LW_44 }).replace("{locks}", &schedule::list(dates)),
            );
        }
        return Rested {
            sum: coins.iter().map(|(s, _)| s).sum(),
            none: None,
            lines,
        };
    }
    if a.sequence & timing::TIME_FLAG != 0 {
        Rested::by_time(coins, a.sequence, h, t, &c.parent_times)
    } else {
        Rested::of(coins, a.sequence, h, t)
    }
}
pub(crate) fn status(w: &Locked, coins: &[Coin], c: &Counted) -> Result<(), String> {
    let tip = tip(c);
    let confirmed = coins
        .iter()
        .filter(|c| c.confirmations > 0)
        .map(|c| (c.sats, c.confirmations))
        .collect::<Vec<_>>();
    let p = plan(w, tip);
    if !confirmed.is_empty()
        && p.answers
            .iter()
            .any(|(a, d)| available(*a, d, &confirmed, c).none.is_none())
    {
        return Ok(());
    }
    let at = coins
        .iter()
        .max_by_key(|c| c.confirmations)
        .map(|c| CoinAt::at(tip, c.confirmations, c.before))
        .unwrap_or(CoinAt::New);
    Err(if w.opens(at, tip) == Opens::Now {
        LW_51.to_owned()
    } else {
        w.note(at, tip).body
    })
}
impl Plan {
    pub fn count(&self, a: Choice, h: u32) -> usize {
        self.paths
            .iter()
            .filter(|&&(seq, d, _)| (seq == 0 || matches_wait(seq, a.sequence)) && includes(d, h))
            .count()
    }
    pub fn signing(&self, a: Choice, h: u32) -> String {
        let mut lines = vec![];
        let mut groups = BTreeMap::<(bool, bool, u32), Vec<u32>>::new();
        for &(seq, d, group) in &self.paths {
            if (seq == 0 || matches_wait(seq, a.sequence)) && includes(d, h) {
                groups
                    .entry((seq > 0 && d > 0, seq > 0 && group, seq))
                    .or_default()
                    .push(d);
            }
        }
        for ((dated, group, seq), mut dates) in groups {
            dates.sort_unstable();
            dates.dedup();
            let wait = if seq == 0 {
                String::new()
            } else {
                timing::wait_text(seq)
            };
            lines.push(if seq == 0 {
                LW_47.replace("{locks}", &schedule::list(&dates))
            } else if dated {
                (if group { PW_09 } else { LW_49 })
                    .replace("{locks}", &schedule::list(&dates))
                    .replace("{wait}", &wait)
            } else if group {
                by_several_together_after_the_money(wait)
            } else {
                LW_48.replace("{wait}", &wait)
            });
        }
        LW_46.replace("{list}", &lines.join(", or "))
    }
    pub fn waits(&self) -> bool {
        self.paths.iter().any(|p| p.0 > 0)
    }
    pub fn change(&self, a: Choice, h: u32, sum: u64) -> String {
        let amount = sbtc(sum);
        if a.sequence == 0 {
            let mut text = LW_52
                .replace("{change}", &amount)
                .replace("{locks}", &self.open);
            if self.waits() {
                text += LW_53
            }
            return text;
        }
        let mut text = LW_50
            .replace("{change}", &amount)
            .replace("{wait}", &timing::wait_text(a.sequence));
        if a.dated {
            let mut dates = self
                .paths
                .iter()
                .filter(|&&(seq, d, group)| {
                    seq == a.sequence && group == a.together && d > 0 && includes(d, h)
                })
                .map(|p| p.1)
                .collect::<Vec<_>>();
            dates.sort_unstable();
            dates.dedup();
            text += &LW_54.replace("{locks}", &schedule::list(&dates));
        }
        if !self.open.is_empty() {
            text += &LW_55.replace("{locks}", &self.open)
        }
        text += LW_56;
        text
    }
}
