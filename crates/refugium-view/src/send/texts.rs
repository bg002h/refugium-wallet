//! The round's Send texts, verbatim from UI spec §12.3 (and the Review's
//! line forms of D23-7 STOP 2, ratified by the Brian 2026-10-21 ratification
//! batch; the save dialog's words are
//! D23-3 STOP 7's, in [`crate::create`]).

use super::amounts::fee_string;
use crate::balance::sbtc;

/// The button on the Balance screen and its screen's title.
pub const SEND_LABEL: &str = "Send";
/// The fields (§12.3 "Fields").
pub const FROM_LABEL: &str = "From";
/// Pay to.
pub const PAY_TO_LABEL: &str = "Pay to";
/// Amount.
pub const AMOUNT_LABEL: &str = "Amount";
/// T-SD-02: the lead.
pub const LEAD_TEXT: &str = "Refugium builds the transaction and saves it as an unsigned PSBT file. Sign it on your signer and send it with your own tools: Refugium Wallet cannot sign or broadcast in this version.";
/// T-SD-04: under the From card.
pub const FROM_NOTE: &str =
    "Send spends only from this wallet. To send from another one, open it from the dashboard.";
/// Fee rate.
pub const FEE_LABEL: &str = "Fee rate";
/// Amount's other choice.
pub const EVERYTHING_LABEL: &str = "Send everything from this wallet";
/// Build's button.
pub const BUILD_LABEL: &str = "Build PSBT";
/// While a Build runs.
pub const BUILDING_TEXT: &str = "Building…";
/// Save's button.
pub const SAVE_LABEL: &str = "Save unsigned PSBT…";
/// The save dialog's default file name (§12.3 Save, PMD-4).
pub const SAVE_DEFAULT_NAME: &str = "unsigned.psbt";

/// From, when no member is listed.
pub const FROM_NONE_TEXT: &str = "No refuge has confirmed funds yet.";
/// From: a greyed `tr(` member (MD23-17).
pub const TAPROOT_TEXT: &str = "This version cannot build a PSBT for a taproot refuge: Bitcoin \
Core would under-count its size and fee, and mr's library gives no input weight to correct it.";
/// From: a greyed member whose label has no ` any time` part.
pub const NO_ANYTIME_TEXT: &str = "No spending path of these coins spends at any time; this version builds PSBTs for that path only.";
/// Pay to's refusal text.
pub const PAY_TO_REFUSED_TEXT: &str = "Bitcoin Core does not accept this as a signet address.";
/// Fee rate's refusal text.
pub const FEE_REFUSED_TEXT: &str =
    "Fee rate: from 1 to 1000 sat/vB, digits with \".\" as the decimal point, at most 3 decimals.";
/// The own-address warning.
pub const ISMINE_TEXT: &str = "This address belongs to this Refugium.";
/// Review: the change output's mark (canvas Q10, board R1 f2): "Change, <R>, <E>".
pub fn change_mark(wallet: &str) -> String {
    format!("Change, {wallet}")
}
/// Review: the fee warning.
pub const FEE_WARNING_TEXT: &str = "The fee is more than a tenth of the amount.";
/// After Save.
pub const SAME_COINS_TEXT: &str = "A PSBT you build before this one confirms spends the same coins: only one of them can confirm.";

/// In place of a Review whose coins Balance's latest read no longer shows
/// as confirmed (architect xr-send-stale-review-s1).
pub const COINS_GONE_TEXT: &str = "Balance's latest read no longer shows every coin this PSBT \
spends as confirmed. If this PSBT was signed and sent, that payment spent them: do not build it again. Otherwise this PSBT, and any copy saved, is refused by Bitcoin Core; build a new one.";

/// T-SD-03: the From card's line; `wallet` is `<W>`.
pub fn from_line(wallet: &str, confirmed: u64) -> String {
    format!("{wallet}, Main wallet: {}", sbtc(confirmed))
}

/// T-SD-05: a hidden variant member's coins that stay.
pub fn stays_line(variant: usize, sats: u64) -> String {
    format!(
        "Variant {variant}'s {} in this epoch stays where it is.",
        sbtc(sats)
    )
}

/// Amount's refusal text, `sum` in satoshis (From's confirmed sum, or the
/// sum Build's `listunspent` found).
pub fn amount_refused(sum: u64) -> String {
    format!(
        "Amount: digits with \".\" as the decimal point, more than 0, at most {}, with at most 8 \
         decimals.",
        sbtc(sum)
    )
}

/// Review's last line: the From member's label parts that end ` any time`,
/// verbatim, joined by " or ".
pub fn not_signed(parts: &[String]) -> String {
    format!(
        "Not signed. This PSBT can be signed only by a path that spends at any time: {}. Refugium Wallet cannot sign or broadcast in this version.",
        parts.join(" or ")
    )
}

/// Review's last line when the PSBT's `locktime` is the reached lock height `h` of an owner-heir
/// From member (H1): the any-time parts as in [`not_signed`], then the heir's path.
pub fn not_signed_at(parts: &[String], h: u32) -> String {
    format!(
        "Not signed. This PSBT can be signed by a path that spends at any time: {}, or by the heir's path, whose lock at {} is reached. Refugium Wallet cannot sign or broadcast in this version.",
        parts.join(" or "),
        crate::dashboard::format::block(i64::from(h))
    )
}

/// The save dialog's heading (canvas Q11, board R1 f3 and D6 f2).
pub const SAVE_HEADING: &str = "Save unsigned PSBT";
/// Under the Send form and its Review (canvas Q11, board R1 f1 and f2).
pub const FORM_FOOTER: &str = "Nothing moves until the PSBT is signed and sent.";
/// Under the Send form after a save (canvas Q11, board R1 f4).
pub const SAVED_FOOTER: &str = "The PSBT is saved. Nothing moves until it is signed and sent.";

/// After Save.
pub fn saved_to(path: &str) -> String {
    format!("Saved to {path}.")
}

/// Review: one output (D23-7 STOP 2, ratified, Brian 2026-10-21 ratification
/// batch): its address and amount,
/// the change marked.
pub fn output_line(address: &str, sats: u64, change: Option<&str>) -> String {
    if let Some(wallet) = change {
        format!("{address}: {} ({})", sbtc(sats), change_mark(wallet))
    } else {
        format!("{address}: {}", sbtc(sats))
    }
}

/// Review: the fee (D23-7 STOP 2, ratified, Brian 2026-10-21 ratification
/// batch).
pub fn fee_line(sats: u64, rate: Option<FeeRateShown>) -> String {
    match rate {
        None => format!("Fee: {}", sbtc(sats)),
        Some(FeeRateShown::One(r)) => format!("Fee: {} ({} sat/vB)", sbtc(sats), fee_string(r)),
        Some(FeeRateShown::Range { typed, paid }) => format!(
            "Fee: {} ({} to {} sat/vB, by the path that signs)",
            sbtc(sats),
            fee_string(typed),
            fee_string(paid)
        ),
    }
}

/// The fee rate Review shows beside the fee (architect send-actual-fee-rate, Brian 2026-11-20),
/// in thousandths of a sat/vB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeeRateShown {
    /// One value: the rate the transaction pays when signed by its cheapest any-time path.
    One(u64),
    /// The typed rate to the cheapest path's, when the label has several any-time paths.
    Range {
        /// The typed Fee rate.
        typed: u64,
        /// The rate paid when signed by the cheapest any-time path.
        paid: u64,
    },
}

/// Review: the inputs' count and sum (D23-7 STOP 2, ratified, Brian
/// 2026-10-21 ratification batch).
pub fn inputs_line(count: usize, sats: u64) -> String {
    format!("Inputs: {count}, {}", sbtc(sats))
}
