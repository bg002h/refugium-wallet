//! Which signer answers a wallet can offer. An answer is identified by all
//! three fields, since the same wait may open several different paths.
use super::timing;
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) struct Choice {
    pub sequence: u32,
    pub together: bool,
    pub dated: bool,
}
impl Choice {
    pub fn label(self) -> String {
        let w = timing::wait_text(self.sequence);
        match (self.together, self.dated) {
            (false, false) => super::texts::an_heir_whose_money_must_rest(w),
            (false, true) => {
                format!("An heir whose money must rest {w} and whose date must have come, alone")
            }
            (true, false) => format!("Several together, once the money has rested {w}"),
            (true, true) => {
                format!("Several together, once the money has rested {w} and their date has come")
            }
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Schedule {
    pub today: Vec<u32>,
    pub answers: Vec<(Choice, Vec<u32>)>,
    pub hidden: bool,
}

use miniscript::{
    Descriptor, DescriptorPublicKey, ForEachKey,
    policy::{Liftable, Semantic},
};
use std::collections::{BTreeMap, BTreeSet};
type Policy = Semantic<DescriptorPublicKey>;

fn compatible(a: u32, b: u32) -> bool {
    (a ^ b) & timing::TIME_FLAG == 0
}
fn available(p: &Policy, key: Option<&DescriptorPublicKey>, date: u32, wait: u32) -> bool {
    match p {
        Semantic::Key(k) => key.is_none_or(|x| x == k),
        Semantic::Trivial => true,
        Semantic::After(l) => l.to_consensus_u32() <= date,
        Semantic::Older(l) => {
            let n = l.to_consensus_u32();
            compatible(n, wait) && n <= wait
        }
        Semantic::Thresh(t) => t.iter().filter(|s| available(s, key, date, wait)).count() >= t.k(),
        _ => false,
    }
}

// Test one set of signers under three conditions: the chosen locks, a
// shorter wait, and an earlier date. For a new answer it must be possible
// to satisfy the first without satisfying either of the other two. An
// absent lock needs no such test. Each seat occurs once in these wallets.
fn outcomes(
    p: &Policy,
    excluded: &BTreeSet<&DescriptorPublicKey>,
    date: u32,
    wait: u32,
) -> BTreeSet<[bool; 3]> {
    let shut = [false; 3];
    let yes = [true, wait != 0, date != 0];
    let one = |x| BTreeSet::from([x]);
    match p {
        Semantic::Key(k) if !excluded.contains(k) => BTreeSet::from([shut, yes]),
        Semantic::Trivial => one(yes),
        Semantic::After(l) => {
            let n = l.to_consensus_u32();
            one([n <= date, wait != 0 && n <= date, n < date])
        }
        Semantic::Older(l) => {
            let n = l.to_consensus_u32();
            if !compatible(n, wait) {
                return one(shut);
            }
            one([n <= wait, n < wait, date != 0 && n <= wait])
        }
        Semantic::Thresh(t) => {
            // Cap counts at the threshold. This needs no enumeration of
            // the combinations of keys in a large multisignature policy.
            let mut counts = BTreeSet::from([[0usize; 3]]);
            for child in t.iter() {
                let part = outcomes(child, excluded, date, wait);
                let mut next = BTreeSet::new();
                for c in counts {
                    for a in &part {
                        next.insert(std::array::from_fn(|i| {
                            (c[i] + usize::from(a[i])).min(t.k())
                        }));
                    }
                }
                counts = next;
            }
            counts.into_iter().map(|v| v.map(|n| n == t.k())).collect()
        }
        _ => one(shut),
    }
}

fn ages(p: &Policy, out: &mut BTreeSet<u32>) {
    match p {
        Semantic::Older(l) => {
            out.insert(l.to_consensus_u32());
        }
        Semantic::Thresh(t) => t.iter().for_each(|s| ages(s, out)),
        _ => {}
    }
}

fn read(desc: &str) -> Option<Schedule> {
    let d = desc.parse::<Descriptor<DescriptorPublicKey>>().ok()?;
    if !matches!(d, Descriptor::Wsh(_)) {
        return None;
    }
    let p = d.lift().ok()?;
    if !available(&p, None, 0, 0) {
        return None;
    }
    let mut keys = BTreeSet::new();
    if !d.for_each_key(|k| keys.insert(k)) {
        return None;
    }
    let mut dates = p.absolute_timelocks();
    let mixed = dates.iter().any(|h| *h < timing::TIME_THRESHOLD)
        && dates.iter().any(|h| *h >= timing::TIME_THRESHOLD);
    if mixed {
        dates.clear();
    }
    let mut waits = BTreeSet::new();
    ages(&p, &mut waits);
    let mut schedule = Schedule::default();
    let mut answers = BTreeMap::<Choice, Vec<u32>>::new();
    for w in std::iter::once(0).chain(waits.iter().copied()) {
        let units = w & 0xffff;
        if w != 0
            && (units == 0
                || w & !(timing::TIME_FLAG | 0xffff) != 0
                || (w & timing::TIME_FLAG != 0
                    && waits.iter().any(|&v| {
                        v != w
                            && compatible(v, w)
                            && timing::days(v & 0xffff) == timing::days(units)
                    })))
        {
            schedule.hidden = true;
            continue;
        }
        let mut found = false;
        for h in std::iter::once(0).chain(dates.iter().copied()) {
            if w == 0 {
                if h > 0 && outcomes(&p, &BTreeSet::new(), h, 0).contains(&[true, false, false]) {
                    schedule.today.push(h);
                }
                continue;
            }
            let alone: BTreeSet<_> = keys
                .iter()
                .copied()
                .filter(|k| available(&p, Some(k), h, w))
                .collect();
            let single = alone.iter().any(|k| {
                !available(&p, Some(k), h, w - 1) && (h == 0 || !available(&p, Some(k), h - 1, w))
            });
            let group = outcomes(&p, &alone, h, w).contains(&[true, false, false]);
            for together in [false, true] {
                if if together { group } else { single } {
                    found = true;
                    let entry = answers
                        .entry(Choice {
                            sequence: w,
                            together,
                            dated: h != 0,
                        })
                        .or_default();
                    if h != 0 {
                        entry.push(h);
                    }
                }
            }
        }
        if w != 0 && !found {
            schedule.hidden = true;
        }
    }
    schedule.answers = answers.into_iter().collect();
    schedule.answers.sort_by_key(|(a, _)| {
        let days = a.sequence & timing::TIME_FLAG != 0;
        (
            (a.sequence & 0xffff) * if days { 512 } else { 600 },
            days,
            a.together,
            a.dated,
        )
    });
    Some(schedule)
}

pub(crate) fn of(descs: &[String]) -> Schedule {
    if let Some(first) = descs.first().and_then(|d| read(d))
        && descs
            .iter()
            .skip(1)
            .all(|d| read(d).as_ref() == Some(&first))
    {
        return first;
    }
    // Preserve the existing answer set for Taproot and for descriptors
    // outside the supported WSH shapes.
    let mut schedule = Schedule::default();
    let h = super::build::reached_height(descs, u64::MAX);
    if h > 0 {
        schedule.today.push(h);
    }
    schedule.answers = super::rest::rest_waits(descs)
        .into_iter()
        .map(|sequence| {
            (
                Choice {
                    sequence,
                    together: false,
                    dated: false,
                },
                vec![],
            )
        })
        .collect();
    schedule
}
