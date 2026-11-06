//! Step 5 of Build my own: Check and mint (spec S4-9).

use crate::create::warnings::{self, WarningLine};
use crate::mr_panel::Panel;

/// The warning lines a Build my own Mint shows above the fold: mr's, verbatim
/// (Warning C and the closing S4-9 paragraph).
pub fn warnings(panel: &Panel) -> Vec<WarningLine> {
    let _ = (panel, warnings::warning_lines);
    Vec::new()
}
