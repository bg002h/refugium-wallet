//! Step 4's Minted section (UI §8.3 "What step 4 shows from the
//! `Outcome`", Minted; "Minted's seat lines" [D24-E27]; PROVISIONAL P-15,
//! P-16; D24-E34 (7)).

use crate::dashboard::format::Dating;

/// "Who can spend, and when": step 1's lines for `preset`, each followed by
/// " (<the names of the seats it covers>)".
pub fn who_can_spend(_preset: &str, _dating: Dating) -> Vec<String> {
    Vec::new()
}

/// Whether `line` is mr's set-end warning (§8.3's pattern, anchored at both
/// ends).
pub fn is_set_end(_line: &str) -> bool {
    false
}

/// The placeholder legend of a Minted panel's `text` (R-6).
pub fn placeholder_legend(_text: &str) -> Vec<&'static str> {
    Vec::new()
}

/// The to-do of one of "Minted's seat lines".
pub fn todo_line(_line: &str, _seat_names: &[String], _holders: &dyn Fn(char) -> String) -> String {
    String::new()
}
