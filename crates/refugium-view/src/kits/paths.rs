//! What a person can do: the kinds of path and the epoch in use (spec 8.2). Every other file of
//! the page asks here. Never from the word heir.

use std::collections::BTreeSet;

use mr_codec::eval::Evaluator;
use mr_codec::paths::{LockKind, Path, Quorum};

use super::people::{self, Person};
use super::record::Role;
use crate::balance::FirstEpoch;

/// The seat sets the page asks about: each name's seats, and what is left of the card without
/// that name and the owner (the cover's "can still use").
pub fn asked(people: &[Person]) -> Vec<BTreeSet<u8>> {
    let all: BTreeSet<u8> = people.iter().flat_map(Person::seats).collect();
    let owner: BTreeSet<u8> = people
        .iter()
        .filter(|p| p.role == Role::Owner)
        .flat_map(Person::seats)
        .collect();
    let mut out = Vec::new();
    for person in people {
        let form = people::same_form(&person.name);
        let mine: BTreeSet<u8> = people
            .iter()
            .filter(|p| people::same_form(&p.name) == form)
            .flat_map(Person::seats)
            .collect();
        out.push(all.difference(&(&mine | &owner)).copied().collect());
        out.push(mine);
    }
    out
}

/// The seats of a group path: (the seats of every group's need, (need, seats) per group).
pub type Groups = (BTreeSet<u8>, Vec<(usize, BTreeSet<u8>)>);

/// One path of one wallet, its seats the card's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spend {
    /// Every seat that signs in it.
    pub seats: BTreeSet<u8>,
    /// Its locks, kind and value.
    pub locks: Vec<(LockKind, i64)>,
    /// The minimal seat sets that sign it; empty past mr's cap.
    pub sets: Vec<BTreeSet<u8>>,
    /// Past the cap: the seats every set needs, and each k-of group.
    pub groups: Option<Groups>,
    /// Past the cap with no k-of form: of the seat sets asked about ([`Spend::ask`]), those that
    /// sign it. Never listed as "together with" sets.
    pub known: Vec<BTreeSet<u8>>,
}

impl Spend {
    /// From mr's path of shape seats `seats` (`@j` is card seat `seats[j]`).
    pub fn new(path: &Path, quorum: &Quorum, seats: &[u8]) -> Spend {
        let card = |s: &BTreeSet<u8>| -> BTreeSet<u8> {
            s.iter()
                .filter_map(|j| seats.get(usize::from(*j)).copied())
                .collect()
        };
        let (sets, groups) = match quorum {
            Quorum::Sets(v) => (v.iter().map(card).collect(), None),
            Quorum::Groups { mand, groups } => (
                Vec::new(),
                Some((
                    card(mand),
                    groups.iter().map(|(k, s)| (*k, card(s))).collect(),
                )),
            ),
            Quorum::Over => (Vec::new(), None),
        };
        Spend {
            seats: card(&path.keys),
            locks: path.locks.iter().map(|l| (l.kind, l.value)).collect(),
            sets,
            groups,
            known: Vec::new(),
        }
    }

    /// Past mr's cap with no k-of form: ask the tree about each set of `asked` (card seats) and
    /// keep those that sign. A set not asked about reads as one that does not sign.
    pub fn ask(&mut self, ev: &Evaluator, path: &Path, seats: &[u8], asked: &[BTreeSet<u8>]) {
        if !self.sets.is_empty() || self.groups.is_some() {
            return;
        }
        for set in asked {
            let part: BTreeSet<u8> = set.intersection(&self.seats).copied().collect();
            let local: BTreeSet<u8> = (0..)
                .zip(seats)
                .filter(|(_, seat)| part.contains(seat))
                .map(|(j, _)| j)
                .collect();
            if !part.is_empty()
                && matches!(ev.min_signers_within(0, path, &local), Ok(Some(_)))
                && !self.known.contains(&part)
            {
                self.known.push(part);
            }
        }
    }

    /// Whether the seats `own` sign this path with nobody else.
    pub fn alone(&self, own: &BTreeSet<u8>) -> bool {
        self.sets
            .iter()
            .chain(&self.known)
            .any(|s| s.is_subset(own))
            || self.groups.as_ref().is_some_and(|(mand, groups)| {
                mand.is_subset(own)
                    && groups
                        .iter()
                        .all(|(k, s)| s.intersection(own).count() >= *k)
            })
    }

    /// The seats of the signing sets that hold none of `gone`; empty when there is no such set.
    pub fn without(&self, gone: &BTreeSet<u8>) -> BTreeSet<u8> {
        if let Some((mand, groups)) = &self.groups {
            let left = |s: &BTreeSet<u8>| -> BTreeSet<u8> { s.difference(gone).copied().collect() };
            if !mand.is_disjoint(gone) || groups.iter().any(|(k, s)| left(s).len() < *k) {
                return BTreeSet::new();
            }
            return groups
                .iter()
                .flat_map(|(_, s)| left(s))
                .chain(mand.iter().copied())
                .collect();
        }
        self.sets
            .iter()
            .chain(&self.known)
            .filter(|s| s.is_disjoint(gone))
            .flatten()
            .copied()
            .collect()
    }

    fn one_key(&self, own: &BTreeSet<u8>) -> Option<u8> {
        self.sets
            .iter()
            .filter(|s| s.len() == 1)
            .flatten()
            .find(|s| own.contains(s))
            .copied()
    }
}

/// The kind of a path for one person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// No lock.
    Open,
    /// The person's key alone, on the wallet's heir's path.
    Date,
    /// One key of the person alone after a wait, with or without a date, in a wallet with an
    /// open path: Send has an answer for it (`SPEC_heir_send_restore` 3.1).
    Rest,
    /// A dated path signed with others.
    DateTogether,
    /// A waiting path signed with others.
    RestTogether,
    /// A locked path the page has no steps for (KP-54).
    Unwritten,
}

/// The height of the wallet's heir's path (FIX_heir_payment_1221 S1): a path spends at any time,
/// and every absolute lock of the wallet is one and the same height.
fn heir_height(wallet: &[Spend]) -> Option<i64> {
    if !wallet.iter().any(|p| p.locks.is_empty()) {
        return None;
    }
    let mut found = None;
    for (kind, value) in wallet.iter().flat_map(|p| &p.locks) {
        match kind {
            LockKind::Time => return None,
            LockKind::Height if found.is_some_and(|h| h != *value) => return None,
            LockKind::Height => found = Some(*value),
            LockKind::Blocks | LockKind::Seconds => {}
        }
    }
    found
}

/// The kinds of the person's paths in one wallet: (path's place, kind). A path the person has no
/// line for by kind is left out; with an open path the person opens alone, so is every locked one,
/// and redundant waits on the same key are left out.
pub fn kinds(wallet: &[Spend], own: &BTreeSet<u8>) -> Vec<(usize, Kind)> {
    for_wallet(wallet, own, false, None)
}

impl Kind {
    pub(super) fn base(self) -> Self {
        match self {
            Self::RestTogether => Self::Rest,
            Self::DateTogether => Self::Date,
            x => x,
        }
    }
    pub(super) fn together(self) -> bool {
        self.base() != self
    }
}

// Normalize only locks Send can represent on one input and one transaction.
fn limits(p: &Spend) -> Option<(u32, u32)> {
    use crate::send::timing::TIME_FLAG;
    let (mut date, mut wait) = (0, 0);
    for &(kind, value) in &p.locks {
        let n = u32::try_from(value).ok()?;
        match kind {
            LockKind::Time | LockKind::Height => date = date.max(n),
            LockKind::Blocks | LockKind::Seconds => {
                if !(1..=65535).contains(&n) {
                    return None;
                }
                let w = if kind == LockKind::Seconds {
                    TIME_FLAG | n
                } else {
                    n
                };
                if wait != 0 && (wait ^ w) & TIME_FLAG != 0 {
                    return None;
                }
                wait = wait.max(w);
            }
        }
    }
    Some((date, wait))
}

fn one_required(p: &Spend, own: &BTreeSet<u8>) -> bool {
    p.sets.iter().any(|s| s.intersection(own).count() == 1)
        || p.groups.as_ref().is_some_and(|(mand, groups)| {
            mand.intersection(own).count()
                + groups
                    .iter()
                    .map(|(k, s)| k.saturating_sub(s.difference(own).count()))
                    .sum::<usize>()
                <= 1
        })
}

pub(super) fn for_wallet(
    wallet: &[Spend],
    own: &BTreeSet<u8>,
    taproot: bool,
    tip: Option<refugium_node::node::Tip>,
) -> Vec<(usize, Kind)> {
    use crate::send::timing::{TIME_FLAG, days};
    if taproot {
        return legacy(wallet, own);
    }
    // A page made offline still has to reject heights beyond the calendar
    // even from the earliest possible reference point.
    let at = mr_codec::eval::Tip {
        height: tip.map_or(0, |t| t.blocks as i64),
        time: tip.map_or(0, |t| t.mediantime as i64),
    };
    let never = |p: &Spend| {
        p.locks.iter().any(|&(k, v)| {
            k == LockKind::Height
                && mr_codec::tip::height_when(v, at, false) == "estimated after the year 9999"
        })
    };
    let single = |p: &Spend| p.sets.iter().any(|set| set.len() == 1);
    let mine = |p: &Spend| !p.seats.is_disjoint(own);
    let open = wallet.iter().any(|p| p.locks.is_empty());
    let in_open = wallet.iter().any(|p| p.locks.is_empty() && mine(p));
    let alone = wallet.iter().any(|p| p.locks.is_empty() && p.alone(own));
    let has = |kind| {
        wallet
            .iter()
            .flat_map(|p| &p.locks)
            .any(|(k, _)| *k == kind)
    };
    let mixed = has(LockKind::Height) && has(LockKind::Time);
    let times: BTreeSet<_> = wallet
        .iter()
        .flat_map(|p| &p.locks)
        .filter_map(|&(k, v)| (k == LockKind::Seconds).then_some(u32::try_from(v).ok()?))
        .collect();
    let mut result = Vec::new();
    for (i, p) in wallet.iter().enumerate().filter(|(_, p)| mine(p)) {
        if p.locks.is_empty() {
            result.push((i, Kind::Open));
            continue;
        }
        if never(p) {
            result.push((i, Kind::Unwritten));
            continue;
        }
        if alone {
            continue;
        }
        let key = p.one_key(own);
        let locks = limits(p);
        if let (Some(key), Some((date, wait))) = (key, locks)
            && wallet.iter().enumerate().any(|(j, q)| {
                q.one_key(own) == Some(key)
                    && limits(q).is_some_and(|(d, w)| {
                        let earlier =
                            d <= date && (w == 0 || ((wait ^ w) & TIME_FLAG == 0 && w <= wait));
                        earlier && (d < date || w < wait || j < i) && (!mixed || d == 0)
                    })
            })
        {
            continue;
        }
        let writable = locks.filter(|&(d, w)| {
            let both_kinds = w > 0
                && d > 0
                && wallet.iter().any(|q| {
                    limits(q).is_some_and(|(qd, qw)| {
                        qw == w
                            && qd > 0
                            && (qd < 500_000_000) != (d < 500_000_000)
                            && single(q) == single(p)
                            && !never(q)
                    })
                });
            one_required(p, own)
                // Two keys of the person that open it without anyone else: no steps are written for
                // that, and those for several people would name others that her line does not.
                && (key.is_some() || !p.alone(own))
                && (!mixed || d == 0 || (!open && !both_kinds))
                && (w & TIME_FLAG == 0
                    || times
                        .iter()
                        .filter(|&&n| days(n) == days(w & 65535))
                        .count()
                        == 1)
        });
        let kind = match writable {
            Some((_, 0)) if key.is_some() => Kind::Date,
            Some((_, 0)) => Kind::DateTogether,
            Some(_) if key.is_some() => Kind::Rest,
            Some(_) => Kind::RestTogether,
            None if !in_open || p.alone(own) => Kind::Unwritten,
            None => continue,
        };
        result.push((i, kind));
    }
    result
}

fn legacy(wallet: &[Spend], own: &BTreeSet<u8>) -> Vec<(usize, Kind)> {
    let mine = |p: &Spend| !p.seats.is_disjoint(own);
    let in_open = wallet.iter().any(|p| p.locks.is_empty() && mine(p));
    let open_alone = wallet.iter().any(|p| p.locks.is_empty() && p.alone(own));
    let height = heir_height(wallet);
    let open = wallet.iter().any(|p| p.locks.is_empty());
    // The key and the blocks of a rest path.
    let rest = |p: &Spend| match p.locks.as_slice() {
        [(LockKind::Blocks, w)] if open && (1..=0xffff).contains(w) => {
            p.one_key(own).map(|k| (k, *w))
        }
        _ => None,
    };
    let mut out = Vec::new();
    for (i, p) in wallet.iter().enumerate().filter(|(_, p)| mine(p)) {
        if p.locks.is_empty() {
            out.push((i, Kind::Open));
            continue;
        }
        if open_alone {
            continue;
        }
        let heirs_path = match (height, p.locks.as_slice()) {
            (Some(h), [(LockKind::Height, v)]) if *v == h => p.one_key(own).is_some_and(|k| {
                !wallet
                    .iter()
                    .any(|q| q.locks.is_empty() && q.seats.contains(&k))
            }),
            _ => false,
        };
        let kind = if heirs_path {
            Kind::Date
        } else if let Some((key, wait)) = rest(p) {
            if wallet
                .iter()
                .filter_map(rest)
                .any(|(k, w)| k == key && w < wait)
            {
                continue;
            }
            Kind::Rest
        } else if !in_open || p.alone(own) {
            Kind::Unwritten
        } else {
            continue;
        };
        out.push((i, kind));
    }
    out
}

/// The epoch in use of one wallet, from `first_epoch`'s answer at the node's tip with the lead
/// [`crate::epoch::LEAD_DAYS`]: none takes deposits any more, the latest epoch that holds a coin,
/// 0 without one. `Err` is `first_epoch`'s refusal (KP-50a). With no synced node: 0.
pub fn epoch_in_use(first: Option<FirstEpoch>, coins: &BTreeSet<u64>) -> Result<u64, String> {
    match first {
        None => Ok(0),
        Some(FirstEpoch::Epoch(e)) => Ok(e),
        Some(FirstEpoch::None) => Ok(coins.last().copied().unwrap_or(0)),
        Some(FirstEpoch::Refused(line)) => Err(line),
    }
}
