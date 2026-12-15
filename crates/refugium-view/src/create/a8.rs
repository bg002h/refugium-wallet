//! MOH A8: the two records an accepted result writes into a Create-made owner-heir wallet's
//! file, the backup status (`0x0011`, spec W-32) and the wallet state (`0x0012`, spec RW-7).

use serde_json::Value;

/// The `0x0011` record's bytes from the accepted receipt (never from the draft); `inventory` is
/// the result's `core.inventory` text.
#[must_use]
pub fn backup_status_record(_receipt: &Value, _inventory: &str) -> Option<Vec<u8>> {
    None
}

/// The `0x0012` record's bytes of a created wallet from the accepted approval; `name` is the
/// wallet's name and `now` this computer's clock (Unix seconds) at A8.
#[must_use]
pub fn wallet_state_record(_approval: &Value, _name: &str, _now: u64) -> Option<Vec<u8>> {
    None
}
