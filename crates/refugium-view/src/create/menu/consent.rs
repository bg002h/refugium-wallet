//! Build my own's `hot_cold_seed` consent (S4-8 "The consents"): which seeds
//! mr's rule names, and the tick's label.

use super::derive::seats;
use super::path::{Field, NbMode, Path, PathKind};
use super::people::People;
use super::plane::Plane;
use super::seeds::{SeedId, join_titles};

/// One seed: the label for one seed.
const ONE: &str = "I accept: <seed title> can spend alone at once or within about 15 days, and is also one key of a multisig.";

/// A Not before must be this far after the tip at the first receivable epoch.
const LEAD_BLOCKS: u64 = 4_320;
const LEAD_SECONDS: u64 = 2_592_000;
const DELTA_BLOCKS: u64 = 52_560;
const DELTA_SECONDS: u64 = 31_536_000;

/// The smallest epoch at which every Not before of `paths` is far enough out.
fn first_epoch(paths: &[Path], height: u64, time: u64, now: u64) -> u64 {
    let mut e = 0u64;
    for p in paths {
        let Some(a) = p.after_value(height, now) else {
            continue;
        };
        let (target, d) = match p.nb_counts(now) {
            Some(NbMode::Blocks) => (height + LEAD_BLOCKS, DELTA_BLOCKS),
            _ => (time + LEAD_SECONDS, DELTA_SECONDS),
        };
        if a < target {
            e = e.max((target - a).div_ceil(d));
        }
    }
    e
}

/// A Not before's distance after the tip at epoch `e`, in seconds.
fn nb_distance(p: &Path, e: u64, height: u64, time: u64, now: u64) -> u64 {
    let Some(a) = p.after_value(height, now) else {
        return 0;
    };
    match p.nb_counts(now) {
        Some(NbMode::Blocks) => (a + e * DELTA_BLOCKS).saturating_sub(height) * 660,
        _ => (a + e * DELTA_SECONDS).saturating_sub(time),
    }
}

fn can_sign_alone(p: &Path) -> bool {
    match p.kind() {
        PathKind::Decaying => p.keys_after() == 1,
        _ => p.people().len() == 1 || p.keys() == 1,
    }
}

/// Whether a path it can sign alone does so soon (no Not before; a wait of at
/// most 2,016 blocks or 15 days, the larger for a Decaying multisig).
fn signs_soon(p: &Path, now: u64) -> bool {
    if !can_sign_alone(p) || p.nb_counts(now).is_some() {
        return false;
    }
    let w = p.wait_raw(Field::Wait, now).unwrap_or(0);
    let d = p.wait_raw(Field::DecayWait, now).unwrap_or(0);
    let raw = if p.kind() == PathKind::Decaying {
        w.max(d)
    } else {
        w
    };
    // 2,016 blocks or 15 days, each in the path's own unit.
    if p.wait_unit_is_days() {
        raw <= 15
    } else {
        raw <= 2_016
    }
}

fn quorum_key(p: &Path, opening: u64, now: u64) -> bool {
    match p.kind() {
        PathKind::Multisig => p.people().len() >= 2 && p.keys() >= 2,
        PathKind::Decaying => {
            p.keys_after() >= 2
                || (p.keys_after() == 1
                    && p.wait_seconds(Field::DecayWait, now).unwrap_or(0) > opening)
        }
        _ => false,
    }
}

/// The seeds mr's hot/cold rule names at a Mint whose tip is (`height`, `time`).
pub fn hot_cold_seeds(
    people: &People,
    plane: &Plane,
    height: u64,
    time: u64,
    now: u64,
) -> Vec<SeedId> {
    let st = seats(people, plane);
    let mut soon: Vec<SeedId> = Vec::new();
    let mut quorum: Vec<SeedId> = Vec::new();
    let mut idx = 0usize;
    for r in plane.ordered() {
        let e = first_epoch(&r.paths, height, time, now);
        for p in &r.paths {
            let seats_here = &st.paths[idx];
            idx += 1;
            let wait = p.wait_seconds(Field::Wait, now).unwrap_or(0);
            let opening = wait.max(nb_distance(p, e, height, time, now));
            let (s, q) = (signs_soon(p, now), quorum_key(p, opening, now));
            for &seat in seats_here {
                let seed = st.seats[seat];
                if s && !soon.contains(&seed) {
                    soon.push(seed);
                }
                if q && !quorum.contains(&seed) {
                    quorum.push(seed);
                }
            }
        }
    }
    let mut out: Vec<SeedId> = soon.into_iter().filter(|s| quorum.contains(s)).collect();
    out.sort_by_key(|s| st.seats.iter().position(|x| x == s));
    out
}

/// The tick's label for these seeds.
pub fn hot_cold_label(people: &People, plane: &Plane, seeds: &[SeedId]) -> String {
    let titles = join_titles(people, plane, seeds);
    if seeds.len() == 1 {
        ONE.replace("<seed title>", &titles)
    } else {
        format!(
            "I accept: {titles} can each spend alone at once or within about 15 days, and each is also one key of a multisig."
        )
    }
}
