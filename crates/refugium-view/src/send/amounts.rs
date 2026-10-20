//! §12.3 "Amounts": every amount is held as whole satoshis (an unsigned
//! 64-bit integer) and the fee rate as whole thousandths of a sat/vB, each
//! parsed from decimal text, never through a floating-point number, and
//! sent to Core as a JSON string with its whole part without leading zeros
//! and exactly 8 (or 3) decimals.

use crate::dashboard::format;

/// Satoshis per coin.
const COIN: u64 = 100_000_000;

/// The lowest and highest fee rates, in thousandths of a sat/vB (1 to 1000).
pub const FEE_MIN: u64 = 1_000;
/// See [`FEE_MIN`].
pub const FEE_MAX: u64 = 1_000_000;

/// Digits, then at most one "." and 1 to `decimals` digits; the text with
/// spaces removed at both ends. The value in units of `10^-decimals`, or
/// `None` when the text does not match or the value does not fit in `u64`.
fn parse_fixed(text: &str, decimals: usize, scale: u64) -> Option<u64> {
    let t = text.trim_matches(' ');
    let (int, frac) = match t.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (t, None),
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(int) {
        return None;
    }
    let part: u64 = match frac {
        None => 0,
        Some(f) if digits(f) && f.len() <= decimals => format!("{f:0<decimals$}").parse().ok()?,
        Some(_) => return None,
    };
    let whole: u64 = int.parse().ok()?;
    whole.checked_mul(scale)?.checked_add(part)
}

/// A typed Amount: the text (spaces removed at both ends) matching
/// `^[0-9]+(\.[0-9]{1,8})?$`, as satoshis; `None` otherwise, or past `u64`.
pub fn parse_amount(text: &str) -> Option<u64> {
    parse_fixed(text, 8, COIN)
}

/// A typed Fee rate: the text (spaces removed at both ends) matching
/// `^[0-9]+(\.[0-9]{1,3})?$`, as thousandths of a sat/vB; `None` otherwise,
/// or past `u64`. (1 to 1000 is the field's own check.)
pub fn parse_fee(text: &str) -> Option<u64> {
    parse_fixed(text, 3, 1_000)
}

/// An amount as sent to Core: `"0.00150000"`.
pub fn amount_string(sats: u64) -> String {
    format::amount(sats)
}

/// A fee rate as sent to Core: `"1.500"`.
pub fn fee_string(thousandths: u64) -> String {
    format!("{}.{:03}", thousandths / 1_000, thousandths % 1_000)
}
