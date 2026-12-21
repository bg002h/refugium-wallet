//! Words moved out of `refugium-view`'s `send/texts.rs` (SP-2.2: the items that follow the move rule).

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

/// Review: the fee warning.
pub const FEE_WARNING_TEXT: &str = "The fee is more than a tenth of the amount.";

/// In place of a Review whose coins Balance's latest read no longer shows
/// as confirmed (architect xr-send-stale-review-s1).
pub const COINS_GONE_TEXT: &str = "Balance's latest read no longer shows every coin this PSBT \
spends as confirmed. If this PSBT was signed and sent, that payment spent them: do not build it again. Otherwise this PSBT, and any copy saved, is refused by Bitcoin Core; build a new one.";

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
