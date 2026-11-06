//! Build my own's step 3 checks (S4-6): the card warnings A, B and D, and the
//! refuges gate's items 1 to 13.

use std::collections::HashMap;

use super::RefugeId;
use super::derive::{refuge_blocks, seats, seed_of, template};
use super::path::{Field, NbMode, Path, PathId, PathKind, commas};
use super::people::People;
use super::plane::{Plane, Refuge};
use super::seeds::{SeedId, seeds};
use crate::create::{Role, RowId};
use crate::dashboard::format::wait_text;

/// The most seeds one card tells apart by letter (S4-6 item 10).
pub const MAX_SEEDS: usize = 16;
/// The most seats one card holds (S4-6 item 13).
pub const MAX_SEATS: usize = 32;
/// mr's work limit, checked by `mr_codec::cost::path_limit` (S4-6 item 12).
const GATE_HEIGHT: u64 = 0;

/// One phase of a path (S4-6 Warning A): its seeds, keys needed, wait (in
/// days or blocks) and Not before (kind and value).
struct Phase {
    seeds: Vec<SeedId>,
    k: u32,
    wait: Option<(bool, u32)>,
    a: Option<(NbMode, u64)>,
}

fn phases(p: &Path, now: u64) -> Vec<Phase> {
    let seeds: Vec<SeedId> = p.people().iter().map(|&x| seed_of(p, x)).collect();
    let days = p.wait_unit_is_days();
    let w = p.wait_raw(Field::Wait, now);
    let d = p.wait_raw(Field::DecayWait, now);
    let a = p
        .nb_counts(now)
        .and_then(|m| p.after_value(0, now).map(|v| (m, v)));
    let one = |k: u32, w: Option<u32>| Phase {
        seeds: seeds.clone(),
        k,
        wait: w.map(|w| (days, w)),
        a,
    };
    match p.kind() {
        PathKind::Multisig => vec![one(p.keys(), w)],
        PathKind::Decaying => {
            let w1 = match (w, d) {
                (Some(a), Some(b)) => Some(a.max(b)),
                (x, None) | (None, x) => x,
            };
            vec![one(p.keys(), w), one(p.keys_after(), w1)]
        }
        _ => vec![one(1, w)],
    }
}

fn covers(i: &Phase, j: &Phase) -> bool {
    let outside = j.seeds.iter().filter(|s| !i.seeds.contains(s)).count();
    let k_ok = i64::from(j.k) - i64::try_from(outside).unwrap_or(0) >= i64::from(i.k);
    let w_ok = match (i.wait, j.wait) {
        (None, _) => true,
        (Some((du, wi)), Some((dj, wj))) => du == dj && wi <= wj,
        (Some(_), None) => false,
    };
    let a_ok = match (i.a, j.a) {
        (None, _) => true,
        (Some((mi, ai)), Some((mj, aj))) => mi == mj && ai <= aj,
        (Some(_), None) => false,
    };
    k_ok && w_ok && a_ok
}

fn dominates(i: &[Phase], j: &[Phase]) -> bool {
    j.iter().all(|pj| i.iter().any(|pi| covers(pi, pj)))
}

/// Warning A: for each path (index j) the lowest path i that dominates it,
/// except an equal path that comes after it.
fn dominated(r: &Refuge, now: u64) -> Vec<(usize, usize)> {
    let ph: Vec<Vec<Phase>> = r.paths.iter().map(|p| phases(p, now)).collect();
    let mut out = Vec::new();
    for j in 0..ph.len() {
        let by = (0..ph.len()).find(|&i| {
            i != j && dominates(&ph[i], &ph[j]) && !(i > j && dominates(&ph[j], &ph[i]))
        });
        if let Some(i) = by {
            out.push((j, i));
        }
    }
    out
}

/// The heirs a path lets spend alone (S4-6 Warning B), in step 2's order.
fn heirs_alone(p: &Path, people: &People) -> Vec<RowId> {
    let heirs = || {
        p.people()
            .iter()
            .copied()
            .filter(|&x| people.has(x, Role::Heir))
    };
    let alone = match p.kind() {
        _ if p.people().len() == 1 => true,
        PathKind::Multisig => p.keys() == 1,
        PathKind::Decaying => p.keys_after() == 1,
        _ => false,
    };
    if alone { heirs().collect() } else { Vec::new() }
}

/// Warning B's wait of a path: the second phase's for a Decaying multisig.
fn tested_wait(p: &Path, now: u64) -> Option<u32> {
    let w = p.wait_raw(Field::Wait, now);
    if p.kind() == PathKind::Decaying {
        let d = p.wait_raw(Field::DecayWait, now);
        return match (w, d) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (x, None) | (None, x) => x,
        };
    }
    w
}

/// Warnings A, B and D of a refuge, in that order, each in path order.
#[allow(unused_variables)]
pub fn warnings(r: &Refuge, people: &People, now: u64) -> Vec<String> {
    unimplemented!()
}

/// One thing that stops step 3's Continue (S4-6 "Step 3's gate").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// The item's number, 1 to 13.
    pub n: u8,
    /// The text.
    pub text: String,
    /// The refuge it names (items 2 to 8, 11, 12).
    pub refuge: Option<RefugeId>,
    /// The path it names (items 4 to 8).
    pub path: Option<PathId>,
}

fn item(n: u8, text: String, refuge: Option<RefugeId>, path: Option<PathId>) -> Item {
    Item {
        n,
        text,
        refuge,
        path,
    }
}

fn no_lock(p: &Path, now: u64) -> bool {
    p.kind() != PathKind::Decaying
        && p.wait_raw(Field::Wait, now).is_none()
        && p.nb_counts(now).is_none()
}

/// Every item of the refuges gate that applies, in the gate's order.
/// `advanced` is whether the Slot tables count (S4-8).
#[allow(unused_variables)]
pub fn items(people: &People, plane: &Plane, advanced: bool, now: u64) -> Vec<Item> {
    unimplemented!()
}

/// Whether mr-codec's own work-limit test refuses this refuge's template.
fn too_many_paths(r: &Refuge, st: &super::derive::Seats, first: usize, now: u64) -> bool {
    use mr_codec::template::{Keys, parse_template};
    let text = template(r, st, first, GATE_HEIGHT, now);
    let Ok(t) = parse_template(&text, Keys::Synthetic, crate::create::run::NETWORK) else {
        return false;
    };
    let Ok(w) = mr_codec::walk::unit_walk(&t.descriptor) else {
        return false;
    };
    matches!(
        mr_codec::cost::path_limit(&w.root),
        Err(mr_codec::Error::TooManyPaths(_))
    )
}
