//! What a person can do: the kinds of path and the epoch in use (spec 8.2). Every other file of
//! the page asks here. Never from the word heir.

use std::collections::BTreeSet;

use mr_codec::paths::{LockKind, Path, Quorum};

use crate::balance::FirstEpoch;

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
        }
    }

    /// Whether the seats `own` sign this path with nobody else.
    pub fn alone(&self, own: &BTreeSet<u8>) -> bool {
        self.sets.iter().any(|s| s.is_subset(own))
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
    /// The person alone, one waiting time in blocks the only lock.
    Rest,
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
/// line for by kind is left out; with an open path the person opens alone, so is every locked one.
pub fn kinds(wallet: &[Spend], own: &BTreeSet<u8>) -> Vec<(usize, Kind)> {
    let mine = |p: &Spend| !p.seats.is_disjoint(own);
    let in_open = wallet.iter().any(|p| p.locks.is_empty() && mine(p));
    let open_alone = wallet.iter().any(|p| p.locks.is_empty() && p.alone(own));
    let height = heir_height(wallet);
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
        } else if p.alone(own) && matches!(p.locks.as_slice(), [(LockKind::Blocks, _)]) {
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
