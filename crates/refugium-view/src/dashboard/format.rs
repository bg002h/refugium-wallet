//! UI §5.4: numbers, dates and epochs, as the dashboard shows them.
//!
//! Every date, duration and block-to-time conversion is the library's
//! (`mr_codec::tip::height_time` and `format_date` at 9 minutes per block,
//! `mr_codec::hot::days_text` for the "after N days" family); this module only
//! words them. The height is shown beside every date.

pub use mr_codec::eval::Tip;
use mr_codec::tip;

/// English month abbreviations, for "about Mon YYYY" (UI §5.4, v1 English only).
pub const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Satoshis per coin.
const COIN: u64 = 100_000_000;

/// An amount with 8 decimals and "." as separator, whatever the locale (UI
/// §5.4): `30_000_000` is `0.30000000`.
pub fn amount(sats: u64) -> String {
    format!("{}.{:08}", sats / COIN, sats % COIN)
}

/// [`amount`] followed by the network's unit: `0.30000000 sBTC`.
pub fn amount_with_unit(sats: u64, unit: &str) -> String {
    format!("{} {unit}", amount(sats))
}

/// A unix time as "about Mon YYYY", in UTC (UI §5.4). The calendar date is the
/// library's (`mr_codec::tip::format_date`); a date past the year 9999 is the
/// library's own words for it.
pub fn about_date(unix: i64) -> String {
    let iso = tip::format_date(unix);
    // `YYYY-MM-DD`, from the library; anything else is passed through.
    let month = iso
        .get(5..7)
        .and_then(|m| m.parse::<usize>().ok())
        .and_then(|m| m.checked_sub(1))
        .and_then(|i| MONTHS.get(i));
    match (iso.get(0..4), month, iso.len() == 10) {
        (Some(year), Some(month), true) => format!("about {month} {year}"),
        _ => iso,
    }
}

/// A height as the app shows it: `block 1,260,000`.
pub fn block(height: i64) -> String {
    format!("block {}", tip::fmt_int(i128::from(height)))
}

/// A height with its estimated date beside it (UI §5.4): `block 922,345, about
/// Oct 2025`. A height the tip has reached reads "reached" (mr's word,
/// `tip::height_when`), since a date extrapolated backward moves with the tip.
/// Without a tip (no usable node) only the height is shown: dates are never
/// invented (UI §10.2).
pub fn when(height: i64, tip_now: Option<Tip>) -> String {
    match tip_now {
        None => block(height),
        Some(t) if height <= t.height => format!("{}, reached", block(height)),
        Some(t) => format!(
            "{}, {}",
            block(height),
            about_date(tip::height_time(height, t))
        ),
    }
}

/// A relative wait of `blocks` in the library's "after N days" family: whole
/// days rounded down, at 9 minutes per block (`mr_codec::hot::days_text` over
/// `tip::DATE_SECONDS_PER_BLOCK`, as mr's own hand-out text does).
pub fn wait_text(blocks: u32) -> String {
    mr_codec::hot::days_text(i128::from(blocks) * i128::from(tip::DATE_SECONDS_PER_BLOCK))
}

/// The epoch's numeral: Roman up to XXXIX, Arabic above (UI §5.4). Epoch 0 has
/// no numeral (it is Origin, drawn with the shield glyph), so it is empty.
pub fn epoch_numeral(n: u64) -> String {
    if n == 0 {
        return String::new();
    }
    if n > 39 {
        return n.to_string();
    }
    const TENS: [&str; 4] = ["", "X", "XX", "XXX"];
    const ONES: [&str; 10] = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX"];
    let tens = TENS.get((n / 10) as usize).copied().unwrap_or_default();
    let ones = ONES.get((n % 10) as usize).copied().unwrap_or_default();
    format!("{tens}{ones}")
}

/// The epoch as on-screen text writes it: "Origin", "Epoch III", "Epoch 40".
pub fn epoch_title(n: u64) -> String {
    if n == 0 {
        "Origin".to_owned()
    } else {
        format!("Epoch {}", epoch_numeral(n))
    }
}

/// The epoch's accessible name (UI §5.4): "Origin epoch", "Epoch 3".
pub fn epoch_a11y(n: u64) -> String {
    if n == 0 {
        "Origin epoch".to_owned()
    } else {
        format!("Epoch {n}")
    }
}

/// The epoch where a command or kit note is shown: "Epoch III (mr epoch 3)"
/// (UI §5.4).
pub fn epoch_command(n: u64) -> String {
    format!("{} (mr epoch {n})", epoch_title(n))
}
