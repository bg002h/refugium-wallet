//! Seat names, Spends texts and the heir rule of Create's step 2 (UI §8.3
//! "Seat names", "An heir's seeds" [D24-E23]; PROVISIONAL P-8, P-8c). Each
//! `-tr` form is its `wsh` form; a preset this round does not offer has no
//! seats here.

use crate::dashboard::format::{self, Dating};

/// The heir's deadline at Origin (`after(1260000)` in `TEMPLATE_PRESETS`).
pub(super) const DEADLINE: i64 = 1_260_000;
/// Heir 1's relative wait on `3of5-2heirs` (`older(65535)`).
pub(super) const HEIR1_WAIT: u32 = 65_535;

const OWNER_HEIR: [&str; 2] = ["Owner", "Heir"];
const TWO_OF_THREE: [&str; 4] = ["Key 1 of 3", "Key 2 of 3", "Key 3 of 3", "Heir"];
const THREE_OF_FIVE: [&str; 7] = [
    "Key 1 of 5",
    "Key 2 of 5",
    "Key 3 of 5",
    "Key 4 of 5",
    "Key 5 of 5",
    "Heir 1",
    "Heir 2",
];

/// The `wsh` form's name of `preset` (`-tr` dropped).
fn base(preset: &str) -> &str {
    preset.strip_suffix("-tr").unwrap_or(preset)
}

/// Seat `seat`'s name on `preset` (each `-tr` form as its `wsh` form).
pub fn seat_name(preset: &str, seat: usize) -> Option<&'static str> {
    let names: &[&'static str] = match base(preset) {
        "owner-heir" => &OWNER_HEIR,
        "2of3-heir" => &TWO_OF_THREE,
        "3of5-2heirs" => &THREE_OF_FIVE,
        _ => return None,
    };
    names.get(seat).copied()
}

/// "<D>": the heir's deadline at Origin, dated by `dating` (§8.3 "Step 1's
/// cards").
pub(crate) fn deadline_text(dating: Dating) -> String {
    format::when(DEADLINE, dating)
}

/// Early warning for the fixed absolute lock shared by the presets. Use the
/// early edge of the codec's height band, as its late-unlock guard does.
pub(super) fn preset_deadline_warning(dating: Dating) -> Option<&'static str> {
    let Dating::Live(tip) = dating else {
        return None;
    };
    let remaining = i128::from(DEADLINE) - i128::from(tip.height);
    let earliest = i128::from(tip.time) + remaining * mr_codec::tip::BAND_EARLY_SECONDS_PER_BLOCK;
    (remaining > 0 && earliest >= mr_codec::guard::LATE_UNLOCK_UNIX).then_some(
        "At this node’s height the preset’s fixed heir lock (block 1,260,000) opens in 2046 or later. Choose Build my own to set an earlier lock, or connect to a synced node with a suitable height.",
    )
}

/// "<W>": heir 1's wait on `3of5-2heirs`, "409 days".
pub(crate) fn heir1_wait_text() -> String {
    format::wait_text(HEIR1_WAIT)
}

/// Seat `seat`'s Spends text on `preset`.
pub fn seat_spends(preset: &str, seat: usize, dating: Dating) -> Option<String> {
    let from = || format!("Alone, from {}", deadline_text(dating));
    match (base(preset), seat) {
        ("owner-heir", 0) => Some("Alone, any time".to_owned()),
        ("owner-heir", 1) | ("2of3-heir", 3) | ("3of5-2heirs", 6) => Some(from()),
        ("2of3-heir", 0..=2) => Some("With any 1 other key, any time".to_owned()),
        ("3of5-2heirs", 0..=4) => Some("With any 2 other keys, any time".to_owned()),
        ("3of5-2heirs", 5) => Some(format!("Alone, {} after each deposit", heir1_wait_text())),
        _ => None,
    }
}

/// The "any time" seats of `preset`, and how many of them an heir may not
/// fill: Owner 1, `2of3-heir` 2, `3of5-2heirs` 3.
pub fn any_time_seats(preset: &str) -> (Vec<usize>, usize) {
    match base(preset) {
        "owner-heir" => (vec![0], 1),
        "2of3-heir" => ((0..3).collect(), 2),
        "3of5-2heirs" => ((0..5).collect(), 3),
        _ => (Vec::new(), 0),
    }
}

/// The any-time seats among `filled`, in seat order, when the heir rule
/// refuses them (an heir's letters fill as many of them as can spend
/// without the other holders; R-1); empty when it passes.
pub fn heir_any_time_seats(preset: &str, filled: &[usize]) -> Vec<usize> {
    let (any, limit) = any_time_seats(preset);
    let hit: Vec<usize> = any.into_iter().filter(|s| filled.contains(s)).collect();
    if limit > 0 && hit.len() >= limit {
        hit
    } else {
        Vec::new()
    }
}

/// Seat `seat`'s path in mr's path line: the text after "typed @<j> at " up
/// to, not including, the next ", " or ";" (§8.3 "The path for each seat").
pub fn seat_path(line: &str, seat: usize) -> Option<String> {
    let key = format!("typed @{seat} at ");
    let start = line.find(&key)? + key.len();
    let rest = &line[start..];
    let end = [rest.find(", "), rest.find(';')]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(rest.len());
    Some(rest[..end].to_owned())
}
