//! The round's Send texts, verbatim from UI spec §12.3 (and the Review's
//! line forms of D23-7 STOP 2, ratified by the Brian 2026-10-21 ratification
//! batch; the save dialog's words are
//! D23-3 STOP 7's, in [`crate::create`]).

pub use refugium_words::send::*;

use super::amounts::fee_string;
use crate::balance::sbtc;

/// The button on the Balance screen and its screen's title.
pub const SEND_LABEL: &str = "Send";
/// The save dialog's default file name (§12.3 Save, PMD-4).
pub const SAVE_DEFAULT_NAME: &str = "unsigned.psbt";

/// Review: the change output's mark (canvas Q10, board R1 f2): "Change, <R>, <E>".
pub fn change_mark(wallet: &str) -> String {
    format!("Change, {wallet}")
}
/// After Save.
pub const SAME_COINS_TEXT: &str = "A PSBT you build before this one confirms spends the same coins: only one of them can confirm.";

/// T-SD-03: the From card's line; `wallet` is `<W>`.
pub fn from_line(wallet: &str, confirmed: u64) -> String {
    refugium_words::send::main_wallet(sbtc(confirmed), wallet)
}

/// T-SD-05: a hidden variant member's coins that stay.
pub fn stays_line(variant: usize, sats: u64) -> String {
    refugium_words::send::variant_s_in_this_epoch_stays(sbtc(sats), variant)
}

/// Amount's refusal text, `sum` in satoshis (From's confirmed sum, or the
/// sum Build's `listunspent` found).
pub fn amount_refused(sum: u64) -> String {
    refugium_words::send::amount_digits_with_as_the_decimal(sbtc(sum))
}

/// Review's last line: the From member's label parts that end ` any time`,
/// verbatim, joined by " or ".
pub fn not_signed(parts: &[String]) -> String {
    refugium_words::send::not_signed_this_psbt_can_be(parts.join(" or "))
}

/// Review's last line when the PSBT's `locktime` is the reached lock height `h` of a
/// From member with an heir path: the any-time parts as in [`not_signed`], then the heir's path.
pub fn not_signed_at(parts: &[String], h: u32) -> String {
    refugium_words::send::not_signed_this_psbt_can_be_2(
        parts.join(" or "),
        crate::dashboard::format::block(i64::from(h)),
    )
}

/// Review: a payment the heir can sign whose change she cannot spend alone yet; `h` is the reached
/// lock height it is signed at (it says which heir, where a wallet has two), `block` the height ahead
/// with its dates. Send cannot tell who will sign, so the line says "if".
pub fn heir_change_line(h: u32, change: u64, block: &str, everything: &str) -> String {
    refugium_words::send::if_you_are_the_heir_whose_lock(
        crate::dashboard::format::block(i64::from(h)),
        sbtc(change),
        block,
        everything,
    )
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
        None => refugium_words::send::fee_2(sbtc(sats)),
        Some(FeeRateShown::One(r)) => refugium_words::send::fee_sat_vb(sbtc(sats), fee_string(r)),
        Some(FeeRateShown::Range { typed, paid }) => refugium_words::send::fee_to_sat_vb_by_the(
            sbtc(sats),
            fee_string(typed),
            fee_string(paid),
        ),
    }
}

/// The fee rate Review shows beside the fee (architect send-actual-fee-rate, Brian 2026-11-20),
/// in thousandths of a sat/vB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeeRateShown {
    /// One value: the rate the transaction pays when signed by its cheapest eligible path.
    One(u64),
    /// The typed rate to the cheapest path's, when more than one path can sign.
    Range {
        /// The typed Fee rate.
        typed: u64,
        /// The rate paid when signed by the cheapest eligible path.
        paid: u64,
    },
}

/// Review: the inputs' count and sum (D23-7 STOP 2, ratified, Brian
/// 2026-10-21 ratification batch).
pub fn inputs_line(count: usize, sats: u64) -> String {
    refugium_words::send::inputs_2(sbtc(sats), count)
}
