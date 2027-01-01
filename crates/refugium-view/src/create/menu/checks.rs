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
    seeds: Vec<(RowId, bool, u32)>,
    k: u32,
    wait: Option<(bool, u32)>,
    a: Option<(NbMode, u64)>,
}

fn phases(p: &Path, now: u64) -> Vec<Phase> {
    let emergency = p.kind() == PathKind::Emergency;
    let seeds: Vec<_> = p
        .holders()
        .into_iter()
        .flat_map(|(id, n)| (1..=n).map(move |ordinal| (id, emergency, ordinal)))
        .collect();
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
    let needed = match p.kind() {
        PathKind::Multisig => p.keys(),
        PathKind::Decaying => p.keys_after(),
        _ => 1,
    };
    alone_at(p, people, needed)
}

fn alone_at(p: &Path, people: &People, needed: u32) -> Vec<RowId> {
    p.holders()
        .into_iter()
        .filter_map(|(id, n)| (n >= needed && people.has(id, Role::Heir)).then_some(id))
        .collect()
}

fn heirs_alone_at_first(p: &Path, people: &People) -> Vec<RowId> {
    if p.kind() == PathKind::Decaying {
        alone_at(p, people, p.keys())
    } else {
        Vec::new()
    }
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

/// Warnings A, B, D and F of a refuge, in that order, each in path order.
pub fn warnings(r: &Refuge, people: &People, now: u64) -> Vec<String> {
    let mut v = Vec::new();
    for (j, i) in dominated(r, now) {
        v.push(refugium_words::create::spending_path_never_opens_first_spending(j + 1, i + 1));
    }
    for p in &r.paths {
        if p.nb_counts(now).is_some() {
            continue;
        }
        let first = heirs_alone_at_first(p, people);
        for h in heirs_alone(p, people) {
            let wait = if first.contains(&h) {
                p.wait_raw(Field::Wait, now)
            } else {
                tested_wait(p, now)
            };
            let Some(w) = wait else {
                continue;
            };
            let days = p.wait_unit_is_days();
            if (days && w >= 91) || (!days && w >= 13_140) {
                continue;
            }
            let name = people.title(h);
            v.push(if days {
                refugium_words::create::can_spend_alone_after_each_deposit(
                    if w == 1 { "day" } else { "days" },
                    &name,
                    w,
                )
            } else {
                refugium_words::create::can_spend_alone_after_each_deposit_2(
                    wait_text(w),
                    commas(u64::from(w)),
                    &name,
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
        v.push(refugium_words::create::is_on_no_spending_path_of(&t));
    }
    v.extend(needed_always_text(r, people));
    v.extend(every_key_needed_text(r, people));
    v
}

/// One person is alone on every path, and every path needs all the keys they hold on it, two or
/// more: one lost seed ends the refuge.
fn every_key_needed_text(r: &Refuge, people: &People) -> Option<String> {
    let mut who = None;
    let mut least = usize::MAX;
    for p in &r.paths {
        let holders = p.people();
        let first = *holders.first()?;
        let needed = match p.kind() {
            PathKind::Multisig => p.keys(),
            PathKind::Decaying => p.keys().min(p.keys_after()),
            _ => 1,
        };
        if holders.len() < 2
            || usize::try_from(needed) != Ok(holders.len())
            || holders.iter().any(|x| *who.get_or_insert(first) != *x)
        {
            return None;
        }
        least = least.min(holders.len());
    }
    Some(refugium_words::create::every_way_to_spend_needs_all_keys(
        people.title(who?),
        least,
    ))
}

/// The number of the item that waits for Warning F's tick (`CreateModel::needs_tick`).
pub const NEEDS_TICK: u8 = 16;

/// Warning F: the people without whose seeds no path of `r` can ever be satisfied, in step 2's
/// order. Empty when the refuge names one person alone. It counts people, never keys, and a path
/// that waits is a way to spend like any other.
pub fn needed_always(r: &Refuge, people: &People) -> Vec<RowId> {
    let named: Vec<RowId> = people
        .ids()
        .into_iter()
        .filter(|x| r.paths.iter().any(|p| p.people().contains(x)))
        .collect();
    if named.len() < 2 {
        return Vec::new();
    }
    // The fewest keys the path ever asks for: a decaying multisig's after its wait.
    let fewest = |p: &Path| match p.kind() {
        PathKind::Multisig => p.keys(),
        PathKind::Decaying => p.keys().min(p.keys_after()),
        _ => 1,
    };
    // The others' keys on the path are enough for it.
    let opens_without = |p: &Path, x: RowId| {
        let others = p.people().iter().filter(|y| **y != x).count();
        u32::try_from(others).unwrap_or(u32::MAX) >= fewest(p)
    };
    named
        .into_iter()
        .filter(|&x| !r.paths.iter().any(|p| opens_without(p, x)))
        .collect()
}

/// Warning F's text.
fn needed_always_text(r: &Refuge, people: &People) -> Option<String> {
    let names: Vec<String> = needed_always(r, people)
        .into_iter()
        .map(|x| people.title(x))
        .collect();
    let named = people
        .ids()
        .into_iter()
        .filter(|x| r.paths.iter().any(|p| p.people().contains(x)))
        .count();
    match names.as_slice() {
        [] => None,
        [a, b] if named == 2 => Some(refugium_words::create::every_way_to_spend_needs_both(a, b)),
        [one] => Some(refugium_words::create::every_way_to_spend_needs_one(one)),
        _ => Some(refugium_words::create::every_way_to_spend_needs(
            super::path::join_names(&names),
        )),
    }
}

/// Warning E: when every path has a Not before two years or more away, the first one's phrase.
pub fn nobody_can_move(r: &Refuge, now: u64) -> Option<String> {
    use crate::create::heir_date::{NEAR_BLOCKS, NEAR_SECONDS, distance};
    let mut first: Option<(u64, &Path)> = None;
    for p in &r.paths {
        let d = distance(p, now)?;
        let secs = match p.nb_mode {
            NbMode::Blocks if d >= NEAR_BLOCKS => d * 540,
            NbMode::Date if d >= NEAR_SECONDS => d,
            _ => return None,
        };
        if first.is_none_or(|(s, _)| secs < s) {
            first = Some((secs, p));
        }
    }
    first?.1.nb_phrase_of(now)
}

/// The number of the item `CreateModel::refuges_gate_items` puts first for a preset that
/// cannot be chosen; it shows under its refuge.
pub const PRESET_REFUSED: u8 = 15;

/// One thing that stops step 3's Continue (S4-6 "Step 3's gate").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// The item's number, 1 to 14, [`PRESET_REFUSED`] or [`NEEDS_TICK`].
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
        v.push(item(
            1,
            refugium_words::create::ADD_A_REFUGE_FIRST.to_owned(),
            None,
            None,
        ));
    }
    for r in &refuges {
        if r.catalog.is_some() {
            for p in &r.paths {
                if let Some(who) = p.people().iter().find(|id| {
                    let roles = people.roles(**id);
                    roles.is_empty() || roles == [Role::Helper]
                }) {
                    v.push(item(
                        5,
                        refugium_words::create::needs_a_signing_role_for_edit(
                            &r.name,
                            people.title(*who),
                        ),
                        Some(r.id),
                        Some(p.id),
                    ));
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
                refugium_words::create::has_no_spending_path_add_one(&r.name),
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
                    refugium_words::create::spending_path_of(j + 1, &r.name, &t),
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
                refugium_words::create::spending_path_of_is_now_the(j + 1, &r.name, &t)
            } else {
                refugium_words::create::spending_path_of_is_no_longer(j + 1, &r.name, &t)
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
                    refugium_words::create::spending_path_of_emergency_keys_are(
                        j + 1,
                        &r.name,
                        people.title(who),
                    ),
                    Some(r.id),
                    Some(p.id),
                ));
            }
        }
    }
    for r in &refuges {
        for (j, p) in r.paths.iter().enumerate() {
            let first = if p.kind() == PathKind::Decaying {
                heirs_alone_at_first(p, people)
            } else {
                heirs_alone(p, people)
            };
            if p.wait_raw(Field::Wait, now).is_none()
                && p.nb_counts(now).is_none()
                && let Some(h) = first.first()
            {
                v.push(item(
                    7,
                    refugium_words::create::spending_path_of_is_an_heir(
                        j + 1,
                        &r.name,
                        people.title(*h),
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
                    refugium_words::create::spending_path_of_an_emergency_key(j + 1, &r.name),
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
            refugium_words::create::is_on_no_spending_path_add(&t)
        } else {
            refugium_words::create::is_on_no_spending_path_add_2(&t)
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
            refugium_words::create::this_refugium_needs_seeds_and_one(
                if emergency && n == 17 {
                    refugium_words::create::OR_REMOVE_EVERY_EMERGENCY_KEY_PATH
                } else {
                    ""
                },
                n,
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
                refugium_words::create::is_the_same_as_a_refugium(
                    plane.name(*id),
                    plane.name(earlier),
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
                refugium_words::create::has_more_ways_to_sign_than(&r.name),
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
            refugium_words::create::this_refugium_needs_seats_and_one(seats_n),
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
                refugium_words::create::has_spending_paths_and_a_refuge(&r.name, n),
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

#[test]
fn skp_heirs_alone_agrees_with_counting() {
    let mut state = 0x7532_1367_1423_0011u64;
    let mut pick = |limit: u32| {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state >> 32) as u32 % limit
    };
    for case in 0..500 {
        let mut people = People::new();
        let mut seats = vec![people.ids()[0]; (1 + pick(3)) as usize];
        for _ in 0..(1 + pick(3)) {
            let id = people.add();
            people.tick(id, Role::Heir, true);
            seats.extend(std::iter::repeat_n(id, (1 + pick(3)) as usize));
        }
        let decaying = pick(2) == 1;
        let kind = if decaying {
            PathKind::Decaying
        } else {
            PathKind::Multisig
        };
        let mut p = Path::new(PathId(case), kind, seats.clone(), None);
        let min = if decaying { 2 } else { 1 };
        let k = min + pick(seats.len() as u32 + 1 - min);
        p.set_keys(k);
        if decaying {
            p.set_keys_after(1 + pick(k - 1));
        }
        let oracle = |k: u32| {
            people
                .ids()
                .into_iter()
                .filter(|&id| {
                    people.has(id, Role::Heir)
                        && (1u32..(1u32 << seats.len())).any(|mask| {
                            mask.count_ones() == k
                                && seats
                                    .iter()
                                    .enumerate()
                                    .all(|(i, &holder)| mask & (1 << i) == 0 || holder == id)
                        })
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            heirs_alone(&p, &people),
            oracle(if decaying { p.keys_after() } else { p.keys() }),
            "case {case}"
        );
        assert_eq!(
            heirs_alone_at_first(&p, &people),
            if decaying { oracle(p.keys()) } else { vec![] },
            "case {case}"
        );
    }
}
