//! Build my own's step 3 checks (S4-6): the card warnings A, B and D, and the
//! refuges gate's items 1 to 14.

use std::collections::HashMap;

use super::RefugeId;
use super::derive::{refuge_blocks, seats, template};
use super::path::{Field, NbMode, Path, PathId, PathKind, commas};
use super::people::People;
use super::plane::{Plane, Refuge};
use super::seeds::seeds;
use crate::create::{Role, RowId};
use crate::dashboard::format::wait_text;

/// The most seeds one card tells apart by letter (S4-6 item 10).
pub const MAX_SEEDS: usize = 16;
/// The most seats one card holds (S4-6 item 13).
pub const MAX_SEATS: usize = 32;
/// The most spending paths one refuge holds (RF-S3, item 14).
pub const MAX_PATHS: usize = 16;
/// The height items 11 and 12 build their blocks and templates at; neither the
/// equality nor the path count depends on it (S4-6 item 12, architect s4-build-choices-4 Q3).
const GATE_HEIGHT: u64 = 0;

/// One phase of a path (S4-6 Warning A): its seeds, keys needed, wait (in
/// days or blocks) and Not before (kind and value).
struct Phase {
    seeds: Vec<(RowId, bool)>,
    k: u32,
    wait: Option<(bool, u32)>,
    a: Option<(NbMode, u64)>,
}

fn phases(p: &Path, now: u64) -> Vec<Phase> {
    let emergency = p.kind() == PathKind::Emergency;
    let seeds: Vec<(RowId, bool)> = p.people().iter().map(|&x| (x, emergency)).collect();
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
pub(crate) fn heirs_alone(p: &Path, people: &People) -> Vec<RowId> {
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
pub fn warnings(r: &Refuge, people: &People, now: u64) -> Vec<String> {
    let mut v = Vec::new();
    for (j, i) in dominated(r, now) {
        v.push(format!(
            "Spending path {} never opens first: spending path {} lets the same people spend as soon or sooner. Move it to a refuge of its own, or remove it.",
            j + 1,
            i + 1
        ));
    }
    for p in &r.paths {
        if p.nb_counts(now).is_some() {
            continue;
        }
        let Some(w) = tested_wait(p, now) else {
            continue;
        };
        let days = p.wait_unit_is_days();
        if (days && w >= 91) || (!days && w >= 13_140) {
            continue;
        }
        for h in heirs_alone(p, people) {
            let name = people.title(h);
            v.push(if days {
                format!(
                    "{name} can spend alone {w} {} after each deposit or refresh, under the suggested 91 days (about 3 months).",
                    if w == 1 { "day" } else { "days" }
                )
            } else {
                format!(
                    "{name} can spend alone {} after each deposit or refresh ({} blocks), under the suggested 13,140 blocks (about 3 months).",
                    wait_text(w),
                    commas(u64::from(w))
                )
            });
        }
    }
    if !r.paths.is_empty()
        && let Some(c) = people
            .ids()
            .into_iter()
            .find(|&x| people.has(x, Role::Creator))
        && !r.paths.iter().any(|p| p.people().contains(&c))
    {
        let t = people.title(c);
        v.push(format!(
            "{t} is on no spending path of this refuge: once it is funded, {t} can never spend it or take it back."
        ));
    }
    v
}

/// One thing that stops step 3's Continue (S4-6 "Step 3's gate").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// The item's number, 1 to 14.
    pub n: u8,
    /// The text.
    pub text: String,
    /// The refuge it names (items 2 to 8, 11, 12).
    pub refuge: Option<RefugeId>,
    /// The path it names (items 4 to 8).
    pub path: Option<PathId>,
}

impl Item {
    /// Whether the item shows at the top of the plane (S4-6): items 9, 10, 11
    /// and 13 do; the rest show under the refuge or path they name, except
    /// item 1, which shows only as the bar's reason.
    pub fn at_top(&self) -> bool {
        matches!(self.n, 9 | 10 | 11 | 13)
    }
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
pub fn items(people: &People, plane: &Plane, advanced: bool, now: u64) -> Vec<Item> {
    let mut v = Vec::new();
    let refuges = plane.ordered();
    if refuges.is_empty() {
        v.push(item(1, "Add a refuge first.".to_owned(), None, None));
    }
    for r in &refuges {
        if r.catalog.is_some() {
            for p in &r.paths {
                if let Some(who) = p.people().iter().find(|id| {
                    let roles = people.roles(**id);
                    roles.is_empty() || roles == [Role::Helper]
                }) {
                    v.push(item(5, format!("{} needs a signing role for {}. Edit their role at step 2, or remove this refuge.", r.name, people.title(*who)), Some(r.id), Some(p.id)));
                }
            }
        }
        if let Some(t) = plane.name_refusal(r.id) {
            v.push(item(2, t, Some(r.id), None));
        }
    }
    for r in &refuges {
        if r.paths.is_empty() {
            v.push(item(
                3,
                format!(
                    "{} has no spending path: add one, or remove the refuge.",
                    r.name
                ),
                Some(r.id),
                None,
            ));
        }
    }
    for r in &refuges {
        for (j, p) in r.paths.iter().enumerate() {
            let fields = [Field::DecayWait, Field::Wait, Field::NotBefore];
            if let Some(t) = fields.into_iter().find_map(|f| p.field_refusal(f, now)) {
                v.push(item(
                    4,
                    format!("Spending path {} of {}: {t}", j + 1, r.name),
                    Some(r.id),
                    Some(p.id),
                ));
            }
        }
    }
    let heir_kind = |p: &Path| matches!(p.kind(), PathKind::PrimaryHeir | PathKind::SecondaryHeir);
    for r in &refuges {
        for (j, p) in r.paths.iter().enumerate() {
            if !heir_kind(p) {
                continue;
            }
            let Some(&who) = p.people().first() else {
                continue;
            };
            if people.has(who, Role::Heir) {
                continue;
            }
            let t = people.title(who);
            let text = if people.has(who, Role::Creator) {
                format!(
                    "Spending path {} of {}: {t} is now the Creator, who cannot also be an heir. Remove this path.",
                    j + 1,
                    r.name
                )
            } else {
                format!(
                    "Spending path {} of {}: {t} is no longer an heir. Remove this path, or make them an heir again at step 2.",
                    j + 1,
                    r.name
                )
            };
            v.push(item(5, text, Some(r.id), Some(p.id)));
        }
    }
    for r in &refuges {
        for (j, p) in r.paths.iter().enumerate() {
            if p.kind() != PathKind::Emergency {
                continue;
            }
            if let Some(&who) = p.people().iter().find(|&&x| !people.has(x, Role::Creator)) {
                v.push(item(
                    6,
                    format!(
                        "Spending path {} of {}: emergency keys are yours alone. Remove this path, or make {} the Creator again at step 2.",
                        j + 1,
                        r.name,
                        people.title(who)
                    ),
                    Some(r.id),
                    Some(p.id),
                ));
            }
        }
    }
    for r in &refuges {
        for (j, p) in r.paths.iter().enumerate() {
            if no_lock(p, now)
                && let Some(h) = heirs_alone(p, people).first()
            {
                v.push(item(
                    7,
                    format!(
                        "Spending path {} of {}: {} is an heir, and this path lets them spend alone any time. Give it a wait or a Not before.",
                        j + 1,
                        r.name,
                        people.title(*h)
                    ),
                    Some(r.id),
                    Some(p.id),
                ));
            }
        }
    }
    for r in &refuges {
        for (j, p) in r.paths.iter().enumerate() {
            if p.kind() == PathKind::Emergency && no_lock(p, now) {
                v.push(item(
                    8,
                    format!(
                        "Spending path {} of {}: an emergency key needs a wait or a Not before; without one it is a second key that spends any time.",
                        j + 1,
                        r.name
                    ),
                    Some(r.id),
                    Some(p.id),
                ));
            }
        }
    }
    if let Some(x) = people.ids().into_iter().find(|&x| {
        people.roles(x).iter().any(|r| *r != Role::Helper)
            && !refuges
                .iter()
                .any(|r| r.paths.iter().any(|p| p.people().contains(&x)))
    }) {
        let t = people.title(x);
        let text = if people.has(x, Role::Creator) {
            format!("{t} is on no spending path: add them to one.")
        } else {
            format!("{t} is on no spending path: add them to one, or remove them at step 2.")
        };
        v.push(item(9, text, None, None));
    }
    let n = seeds(people, plane).len();
    if n > MAX_SEEDS {
        let emergency = refuges
            .iter()
            .any(|r| r.paths.iter().any(|p| p.kind() == PathKind::Emergency));
        v.push(item(
            10,
            format!(
                "This Refugium needs {n} seeds, and one Refugium tells at most 16 seeds apart by letter: remove people who hold a key at step 2 until it needs 16 or fewer{}.",
                if emergency && n == 17 {
                    ", or remove every emergency key path"
                } else {
                    ""
                }
            ),
            None,
            None,
        ));
    }
    let blocks = refuge_blocks(people, plane, advanced, GATE_HEIGHT, now);
    let mut seen: HashMap<Vec<String>, RefugeId> = HashMap::new();
    for (id, lines) in &blocks {
        if let Some(&earlier) = seen.get(lines) {
            v.push(item(
                11,
                format!(
                    "{} is the same as {}: a Refugium cannot hold two refuges with the same spending paths. Change one of them, or remove one.",
                    plane.name(*id),
                    plane.name(earlier)
                ),
                Some(*id),
                None,
            ));
            break;
        }
        seen.insert(lines.clone(), *id);
    }
    let st = seats(people, plane);
    let mut first = 0usize;
    for r in &refuges {
        if !r.paths.is_empty() && too_many_paths(r, &st, first, now) {
            v.push(item(
                12,
                format!(
                    "{} has more ways to sign than mr can check (over 4,096 spending paths). Give its Decaying multisig fewer people or fewer keys at first, or use a Multisig instead.",
                    r.name
                ),
                Some(r.id),
                None,
            ));
            break;
        }
        first += r.paths.len();
    }
    let seats_n = st.seats.len();
    if seats_n > MAX_SEATS {
        v.push(item(
            13,
            format!(
                "This Refugium needs {seats_n} seats, and one Refugium holds at most 32: put fewer people on one refuge's spending paths, or remove a person who holds a key at step 2."
            ),
            None,
            None,
        ));
    }
    // RF-S3 (CAP F-1): a refuge holds at most 16 spending paths as the Refuges page lists
    // them, one unit each; the codec refuses more.
    for r in &refuges {
        let n = r.paths.len();
        if n > MAX_PATHS {
            v.push(item(
                14,
                format!(
                    "{} has {n} spending paths, and a refuge holds at most 16: remove a spending path, or move some to a new refuge.",
                    r.name
                ),
                Some(r.id),
                None,
            ));
        }
    }
    v.sort_by_key(|i| i.n);
    v
}

/// Whether mr-codec's own work-limit test refuses this refuge's template.
fn too_many_paths(r: &Refuge, st: &super::derive::Seats, first: usize, now: u64) -> bool {
    use mr_codec::template::{Keys, parse_template};
    let text = template(r, st, first, GATE_HEIGHT, now);
    let Ok(t) = parse_template(&text, Keys::Synthetic, crate::restore::session_network()) else {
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
