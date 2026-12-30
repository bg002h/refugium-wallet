//! Build my own's derivation (S4-8): seats, fragments, templates, the shapes
//! file and the request's role values.

use super::RefugeId;
use super::path::{Field, NbMode, Path, PathKind};
use super::people::People;
use super::plane::{Plane, Refuge};
use super::seeds::{Letters, SeedId, SeedKind, kind_on, seeds};
use crate::create::{HeirCard, Role, RowId};

/// `delta-blocks` (S4-8).
pub const DELTA_BLOCKS_LINE: &str = "delta-blocks 52560";
/// `delta-seconds` (S4-8).
pub const DELTA_SECONDS_LINE: &str = "delta-seconds 31536000";

/// The seats of a card and which seats each path uses.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seats {
    /// Each seat's seed, in seat order.
    pub seats: Vec<SeedId>,
    /// For each path (plane order, then path order), its people's seats.
    pub paths: Vec<Vec<usize>>,
}

/// The seed a person has on a path.
pub fn seed_of(people: &People, p: &Path, person: RowId) -> SeedId {
    SeedId {
        person,
        kind: kind_on(people, p.kind(), person),
    }
}

/// The seats (S4-8 "Seats").
pub fn seats(people: &People, plane: &Plane) -> Seats {
    let mut out = Seats::default();
    for r in plane.ordered() {
        let mut used: Vec<usize> = Vec::new();
        for p in &r.paths {
            let mut this = Vec::new();
            for &person in p.people() {
                let seed = seed_of(people, p, person);
                let mine: Vec<usize> = out
                    .seats
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| **s == seed)
                    .map(|(i, _)| i)
                    .collect();
                let seat = match mine.into_iter().find(|i| !used.contains(i)) {
                    Some(i) => i,
                    None => {
                        out.seats.push(seed);
                        out.seats.len() - 1
                    }
                };
                this.push(seat);
            }
            used.extend(this.iter().copied());
            out.paths.push(this);
        }
    }
    out
}

/// Seat `seat`'s name (S4-7): its seed's title when that seed has one seat,
/// else "<seed title>, key <m>", m counting that seed's seats in seat order
/// from 1.
pub fn seat_name(people: &People, plane: &Plane, st: &Seats, seat: usize) -> String {
    let Some(&sd) = st.seats.get(seat) else {
        return String::new();
    };
    let title = super::seeds::title(people, plane, sd);
    let same: Vec<usize> = (0..st.seats.len()).filter(|&i| st.seats[i] == sd).collect();
    if same.len() == 1 {
        return title;
    }
    let m = same.iter().position(|&i| i == seat).map_or(1, |p| p + 1);
    refugium_words::create::key_3(&title, m)
}

/// Each seat's Spends line (S4-7): "Signs: <refuge name> path <j>, ..." for
/// every (refuge, path) it signs, in plane then path order.
pub fn spends(plane: &Plane, st: &Seats) -> Vec<String> {
    let mut signs: Vec<Vec<String>> = vec![Vec::new(); st.seats.len()];
    let mut k = 0;
    for r in plane.ordered() {
        let name = plane.name(r.id);
        for j in 0..r.paths.len() {
            for &seat in &st.paths[k] {
                signs[seat].push(format!("{name} path {}", j + 1));
            }
            k += 1;
        }
    }
    signs
        .into_iter()
        .map(|v| format!("Signs: {}", v.join(", ")))
        .collect()
}

/// A path's fragment (S4-8 "A path's fragment") with its seats `at`, at a Mint
/// whose tip is at `height`.
pub fn fragment(p: &Path, at: &[usize], height: u64, now: u64) -> String {
    let wait = p.older_value(Field::Wait, now);
    let after = p.after_value(height, now);
    let lock = match (after, wait) {
        (None, None) => None,
        (None, Some(w)) => Some(format!("older({w})")),
        (Some(a), None) => Some(format!("after({a})")),
        (Some(a), Some(w)) => Some(format!("and_v(v:after({a}),older({w}))")),
    };
    let s = |i: usize| format!("@{}", at[i]);
    let (single, key) = match p.kind() {
        PathKind::Decaying => {
            let v = p.older_value(Field::DecayWait, now).unwrap_or(0);
            let mut t = format!("thresh({},pk({})", p.keys(), s(0));
            for i in 1..at.len() {
                t.push_str(&format!(",s:pk({})", s(i)));
            }
            for _ in 0..p.keys().saturating_sub(p.keys_after()) {
                t.push_str(&format!(",sln:older({v})"));
            }
            t.push(')');
            (false, t)
        }
        _ if at.len() == 1 => (true, format!("pk({})", s(0))),
        _ => {
            let list: Vec<String> = (0..at.len()).map(s).collect();
            (false, format!("multi({},{})", p.keys(), list.join(",")))
        }
    };
    match lock {
        None => key,
        Some(l) if single => format!("and_v(v:pkh({}),{l})", s(0)),
        Some(l) => format!("and_v(v:{key},{l})"),
    }
}

/// Whether a refuge whose only path is `p`, of `n` people, is sorted (S5-8): a
/// Multisig of 2 to 15 people with no wait and no Not before.
pub fn is_sorted(p: &Path, n: usize, height: u64, now: u64) -> bool {
    p.kind() == PathKind::Multisig
        && (2..=15).contains(&n)
        && p.older_value(Field::Wait, now).is_none()
        && p.after_value(height, now).is_none()
}

/// A refuge's template (S4-8 "A refuge's template"); `first` is the index of
/// its first path in [`Seats::paths`].
pub fn template(r: &Refuge, st: &Seats, first: usize, height: u64, now: u64) -> String {
    if let Some(name) = r.catalog {
        let mapping = st.paths[first..first + r.paths.len()].concat();
        let Some((_, src, _)) = crate::create::preset_entry(name) else {
            return String::new();
        };
        let mut policy = (*src).to_owned();
        for p in &r.paths {
            let (_, value) = p.catalog_field();
            if p.catalog_deadline {
                policy = policy.replace("after(1260000)", &format!("after({value})"));
            } else if p.kind == PathKind::PrimaryHeir {
                policy = policy.replace("older(65535)", &format!("older({value})"));
            } else if p.people.len() > 1 {
                let original = if name.starts_with("2of3") { 2 } else { 3 };
                policy =
                    policy.replace(&format!("thresh({original},"), &format!("thresh({value},"));
            } else if value != 0 {
                // A relative lock on the owner must never be evaluated on the heir branch.
                let owner = format!("and_v(v:pk(@0),older({value}))");
                policy = if name.ends_with("-tr") {
                    policy.replacen("{pk(@0),", &format!("{{{owner},"), 1)
                } else {
                    policy.replacen("or_d(pk(@0),", &format!("or_i({owner},"), 1)
                };
            }
        }
        return crate::create::preset_set::remap_template(&policy, &mapping).unwrap_or_default();
    }
    if let [p] = r.paths.as_slice()
        && is_sorted(p, st.paths[first].len(), height, now)
    {
        let list: Vec<String> = st.paths[first].iter().map(|i| format!("@{i}")).collect();
        return format!("wsh(sortedmulti({},{}))", p.keys(), list.join(","));
    }
    let frags: Vec<String> = r
        .paths
        .iter()
        .enumerate()
        .map(|(i, p)| fragment(p, &st.paths[first + i], height, now))
        .collect();
    let mut it = frags.into_iter().rev();
    let Some(mut t) = it.next() else {
        return String::new();
    };
    for f in it {
        t = format!("or_i({f},{t})");
    }
    format!("wsh({t})")
}

/// The shapes file (S4-8 "The shapes file"): one block per refuge that has a
/// path, separated by an empty line. `advanced` lets a refuge write
/// `slots classic`.
pub fn shapes_file(
    people: &People,
    plane: &Plane,
    advanced: bool,
    height: u64,
    now: u64,
) -> String {
    let mut blocks = Vec::new();
    for (id, mut lines) in refuge_blocks(people, plane, advanced, height, now) {
        lines.push(format!("name {}", plane.name(id)));
        blocks.push(lines.join("\n"));
    }
    let mut s = blocks.join("\n\n");
    s.push('\n');
    s
}

/// Each refuge's shapes-file block with a path, in plane order, as its lines
/// but for the `name` line.
pub fn refuge_blocks(
    people: &People,
    plane: &Plane,
    advanced: bool,
    height: u64,
    now: u64,
) -> Vec<(RefugeId, Vec<String>)> {
    let st = seats(people, plane);
    let mut out = Vec::new();
    let mut first = 0usize;
    for r in plane.ordered() {
        let n = r.paths.len();
        if n > 0 {
            let declaration = match r.catalog {
                Some(name)
                    if crate::create::preset_entry(name).is_some_and(|(_, src, _)| {
                        *src == template(r, &st, first, height, now)
                    }) && st.paths[first..first + n]
                        .iter()
                        .flatten()
                        .copied()
                        .enumerate()
                        .all(|(i, seat)| i == seat) =>
                {
                    format!("preset {name}")
                }
                _ => format!("template {}", template(r, &st, first, height, now)),
            };
            let mut b = vec![declaration];
            b.push(format!(
                "slots {}",
                if advanced && r.classic {
                    "classic"
                } else {
                    "none"
                }
            ));
            let modes: Vec<NbMode> = r.paths.iter().filter_map(|p| p.nb_counts(now)).collect();
            if modes.contains(&NbMode::Blocks) {
                b.push(DELTA_BLOCKS_LINE.to_owned());
            }
            if modes.contains(&NbMode::Date) {
                b.push(DELTA_SECONDS_LINE.to_owned());
            }
            out.push((r.id, b));
        }
        first += n;
    }
    out
}

/// A person's token: their first role's name, with its number.
pub fn token(people: &People, id: RowId) -> Option<String> {
    let role = *people.roles(id).first()?;
    Some(if role == Role::Creator {
        "creator".to_owned()
    } else {
        format!("{}{}", role.name(), people.number(id, role))
    })
}

/// Seed identities listed for a person's kit and passed to Mint for this role.
pub(in crate::create) fn listed_seeds(mine: &[SeedId], role: Role) -> Vec<SeedId> {
    if role == Role::Helper {
        return Vec::new();
    }
    // Preserve emergency seeds even in a partly edited plan. The Refuges gate
    // rejects the combination of two distinct ordinary seeds and an emergency
    // seed for the same person before Mint.
    let two = mine.iter().filter(|s| !s.is_emergency()).count() > 1;
    let own = if role == Role::Cosigner {
        SeedKind::Cosigner
    } else {
        SeedKind::Heir
    };
    mine.iter()
        .copied()
        .filter(|s| !two || s.is_emergency() || s.kind == own)
        .collect()
}

/// The `role` values (S4-8 "The request").
pub fn role_values(people: &People, plane: &Plane, letters: &Letters) -> Vec<String> {
    let all = seeds(people, plane);
    let mut v = Vec::new();
    for id in people.ids() {
        let Some(tok) = token(people, id) else {
            continue;
        };
        let mine: Vec<SeedId> = all.iter().copied().filter(|s| s.person == id).collect();
        for role in people.roles(id) {
            if role == Role::Helper {
                v.push(format!("{tok}=helper"));
                continue;
            }
            let ls: Vec<String> = listed_seeds(&mine, role)
                .iter()
                .filter_map(|s| letters.get(*s))
                .map(String::from)
                .collect();
            v.push(format!("{tok}={}:{}", role.name(), ls.join(",")));
        }
    }
    v
}

/// The `heir_card` values, one per Heir.
pub fn heir_card_values(people: &People) -> Vec<String> {
    let mut v = Vec::new();
    for id in people.ids() {
        if !people.has(id, Role::Heir) {
            continue;
        }
        let Some(tok) = token(people, id) else {
            continue;
        };
        let mode = match people.heir_card(id) {
            HeirCard::Sealed => "sealed".to_owned(),
            HeirCard::Open => "open".to_owned(),
            HeirCard::Executor(h) => {
                let helper = h
                    .filter(|h| people.has(*h, Role::Helper))
                    .and_then(|h| token(people, h))
                    .unwrap_or_default();
                format!("executor:{helper}")
            }
        };
        v.push(format!("{tok}={mode}"));
    }
    v
}

/// The seat map: each seat's letter, comma-separated, in seat order.
pub fn seat_map(st: &Seats, letters: &Letters) -> String {
    st.seats
        .iter()
        .map(|s| letters.get(*s).map(String::from).unwrap_or_default())
        .collect::<Vec<_>>()
        .join(",")
}
