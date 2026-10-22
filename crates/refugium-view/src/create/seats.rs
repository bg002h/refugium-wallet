//! Seat names, Spends texts and the heir rule of Create's step 2 (UI §8.3
//! "Seat names", "An heir's seeds" [D24-E23]; PROVISIONAL P-8, P-8c).

use crate::dashboard::format::Dating;

/// Seat `seat`'s name on `preset` (each `-tr` form as its `wsh` form).
pub fn seat_name(_preset: &str, _seat: usize) -> Option<&'static str> {
    None
}

/// Seat `seat`'s Spends text on `preset`.
pub fn seat_spends(_preset: &str, _seat: usize, _dating: Dating) -> Option<String> {
    None
}

/// The "any time" seats of `preset`, and how many of them an heir may not
/// fill.
pub fn any_time_seats(_preset: &str) -> (Vec<usize>, usize) {
    (Vec::new(), 0)
}

/// The any-time seats among `filled` when the heir rule refuses them (R-1);
/// empty when it passes.
pub fn heir_any_time_seats(_preset: &str, _filled: &[usize]) -> Vec<usize> {
    Vec::new()
}
