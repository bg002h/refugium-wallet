//! UI §5.4: numbers, dates and epochs, as the dashboard shows them.
//!
//! Every date, duration and block-to-time conversion is the library's
//! (`mr_codec::tip::height_time` and `format_date` at 9 minutes per block,
//! `mr_codec::hot::days_text` for the "after N days" family); this module only
//! words them. The height is shown beside every date.

pub use mr_codec::eval::Tip;
use mr_codec::tip;

/// English month abbreviations, for a record's "D Mon YYYY" (UI §5.4, v1 English only).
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

/// A record's date (a plate's "verified <date>", UI §7 D-4) as a UTC calendar
/// date in words: `2025-08-20` is "20 Aug 2025" (owner question 9 default:
/// a record date, not a block conversion, so not "about"). Anything else is
/// passed through unchanged.
pub fn record_date(iso: &str) -> String {
    let month = iso
        .get(5..7)
        .and_then(|m| m.parse::<usize>().ok())
        .and_then(|m| m.checked_sub(1))
        .and_then(|i| MONTHS.get(i));
    let day = iso.get(8..10).and_then(|d| d.parse::<u32>().ok());
    match (iso.get(0..4), month, day, iso.len() == 10) {
        (Some(year), Some(month), Some(day), true) => format!("{day} {month} {year}"),
        _ => iso.to_owned(),
    }
}

/// A count with thousands separators: `52,560`.
pub fn int(n: i64) -> String {
    tip::fmt_int(i128::from(n))
}

/// The UTC date of a time in Unix seconds: `2030-04-01`.
pub fn unix_date(time: u64) -> String {
    tip::format_date(i64::try_from(time).unwrap_or(i64::MAX))
}

/// What is left of a wait that counts time, in seconds: `90 days`.
pub fn days_left(seconds: i64) -> String {
    mr_codec::hot::days_text(i128::from(seconds))
}

/// A height as the app shows it: `block 1,260,000`.
pub fn block(height: i64) -> String {
    format!("block {}", tip::fmt_int(i128::from(height)))
}

/// The label of every date estimated from a stored tip (UI §4.2 "No node at
/// all": "labelled 'estimated, no node'").
pub const ESTIMATED_NO_NODE: &str = refugium_words::dashboard::ESTIMATED_NO_NODE;

/// Where the dashboard's dates come from (UI §4.2, §5.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dating {
    /// A usable node's tip (plan A1).
    Live(Tip),
    /// No usable node: the last tip A1 saw, stored with the profile (plan
    /// A2); every date says "estimated, no node" (UI §4.2; owner question 10
    /// default).
    Stored(Tip),
    /// No tip known at all: heights only.
    Unknown,
}

impl Dating {
    /// The tip dates are estimated from.
    pub fn tip(self) -> Option<Tip> {
        match self {
            Dating::Live(t) | Dating::Stored(t) => Some(t),
            Dating::Unknown => None,
        }
    }

    /// Whether the dates are estimated without a node.
    pub fn estimated(self) -> bool {
        matches!(self, Dating::Stored(_))
    }
}

/// mr's `tip::height_when`, verbatim (UI §5.4): "estimated between YYYY-MM-DD
/// and YYYY-MM-DD" (UTC), "estimated after the year 9999", "reached", or "any
/// time, an open row". Never one date: the band is mr's.
pub fn height_when(height: i64, t: Tip, open: bool) -> String {
    tip::height_when(height, t, open)
}

/// mr's words for an open row's lock ("any time, an open row"; the tip plays
/// no part in them).
pub fn open_row() -> String {
    tip::height_when(0, Tip { height: 0, time: 0 }, true)
}

/// A column's date line: mr's [`height_when`], labelled "estimated, no node"
/// from a stored tip; empty without any tip.
pub fn date_line(height: i64, dating: Dating) -> String {
    match dating.tip() {
        None => String::new(),
        Some(t) if dating.estimated() => {
            format!("{} ({ESTIMATED_NO_NODE})", height_when(height, t, false))
        }
        Some(t) => height_when(height, t, false),
    }
}

/// A height with its estimated date beside it (UI §5.4): `block 922,345,
/// estimated between 2025-10-28 and 2025-11-04`. A height the tip has reached reads "reached" (mr's word,
/// `tip::height_when`), since a date extrapolated backward moves with the tip.
/// With no node, the date comes from the stored tip, labelled "estimated, no
/// node" (UI §4.2); with no tip at all, only the height.
pub fn when(height: i64, dating: Dating) -> String {
    match dating.tip() {
        None => block(height),
        Some(_) => format!("{}, {}", block(height), date_line(height, dating)),
    }
}

/// The short form of [`when`] for a small cell (H1, Brian 2026-11-24): `block 922,345, about Nov 2025`, the
/// month and year of the early edge of mr's date band, with [`when`] (the range) kept for the cell's hover text.
/// A height the tip has reached, or no tip at all, reads as [`when`] does.
pub fn when_about(height: i64, dating: Dating) -> String {
    let full = when(height, dating);
    match about_when(height, dating) {
        Some(a) if !full.ends_with("reached") => format!("{}, {a}", block(height)),
        _ => full,
    }
}

/// A relative wait of `blocks` in the library's own form, "52,560 blocks (328
/// to 402 days)" (`mr_codec::hot::blocks_wait_text`, SP-23): no conversion of
/// ours.
pub fn wait_text(blocks: u32) -> String {
    mr_codec::hot::blocks_wait_text(i128::from(blocks))
}

/// `<ABOUT WHEN>` of a date mr printed (GR-18, GR-21 item 12): "2036-02-21" reads
/// "about Feb 2036"; "after the year 9999" stays as it is; anything else is passed through.
pub fn about_date(date: &str) -> String {
    let month = date
        .get(5..7)
        .and_then(|m| m.parse::<usize>().ok())
        .and_then(|m| m.checked_sub(1))
        .and_then(|i| MONTHS.get(i));
    match (date.get(0..4), month, date.len() == 10) {
        (Some(year), Some(month), true) => format!("about {month} {year}"),
        _ => date.to_owned(),
    }
}

/// `<ABOUT WHEN>` for a height with a tip: the month and year of the early edge of mr's date band
/// (`height_band(H, tip).0`); `None` with no tip at all (the caller prints T-GR-96). A stored tip
/// gives the same short form: the label is in the card's full text.
pub fn about_when(height: i64, dating: Dating) -> Option<String> {
    let t = dating.tip()?;
    Some(about_date(&tip::height_band(height, t).0))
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
        refugium_words::dashboard::ORIGIN.to_owned()
    } else {
        refugium_words::dashboard::epoch_2(epoch_numeral(n))
    }
}

/// The epoch's accessible name (UI §5.4): "Origin epoch", "Epoch 3".
pub fn epoch_a11y(n: u64) -> String {
    if n == 0 {
        refugium_words::dashboard::ORIGIN_EPOCH.to_owned()
    } else {
        refugium_words::dashboard::epoch_3(n)
    }
}

/// The epoch where a command or kit note is shown: "Epoch III (mr epoch 3)"
/// (UI §5.4).
pub fn epoch_command(n: u64) -> String {
    refugium_words::dashboard::mr_epoch(epoch_title(n), n)
}
