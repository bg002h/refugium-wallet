//! "Amounts are whole satoshis" (UI §12.2): every amount Core returns is
//! read from the JSON number's decimal text as an integer number of
//! satoshis, never through a floating-point number, and shown with 8
//! decimals and the unit "sBTC" (§5.4).

use crate::dashboard::format;

/// Satoshis per coin.
const COIN: u64 = 100_000_000;

/// The network's unit (§4.2: signet sBTC).
pub const UNIT: &str = "sBTC";

/// Currency suffix for amounts shown in this wallet window.
pub fn unit() -> &'static str {
    use refugium_node::node::Kind;
    match refugium_node::node::Network::session().kind() {
        Kind::Main => "BTC",
        Kind::Testnet4 => "tBTC",
        Kind::Signet | Kind::Regtest => UNIT,
    }
}

/// An amount's JSON text (`0.29000000`) as satoshis: digits, then at most
/// one "." and 1 to 8 digits. Anything else (a sign, an exponent, more than
/// 8 decimals, a value past `u64`) is not an amount Core returns: `None`.
pub fn sats(text: &str) -> Option<u64> {
    let t = text.trim();
    let (int, frac) = match t.split_once('.') {
        Some((i, f)) if !f.is_empty() => (i, f),
        Some(_) => return None,
        None => (t, ""),
    };
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if int.is_empty() || !digits(int) || !digits(frac) || frac.len() > 8 {
        return None;
    }
    let whole: u64 = int.parse().ok()?;
    let part: u64 = if frac.is_empty() {
        0
    } else {
        format!("{frac:0<8}").parse().ok()?
    };
    whole.checked_mul(COIN)?.checked_add(part)
}

/// `sats` with 8 decimals and "sBTC": `0.29000000 sBTC`.
pub fn sbtc(sats: u64) -> String {
    format::amount_with_unit(sats, unit())
}

/// A signed difference with 8 decimals (a minus sign when below 0).
pub(crate) fn signed(diff: i128) -> String {
    let abs = u64::try_from(diff.unsigned_abs()).unwrap_or(u64::MAX);
    if diff < 0 {
        format!("-{}", format::amount(abs))
    } else {
        format::amount(abs)
    }
}
