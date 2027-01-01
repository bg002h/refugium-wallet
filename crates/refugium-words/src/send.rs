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

/// When two listed members have the same wallet title.
pub const EVERYTHING_MEMBER_LABEL: &str = "Send everything from this member";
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

/// No input weight available before a payment or sweep.
pub fn no_weight(message: &str) -> String {
    let text =
        "The size of a payment from this wallet could not be worked out, so no PSBT was built.";
    if message.is_empty() {
        text.to_owned()
    } else {
        format!("{text} mr says: {message}")
    }
}

/// From: a greyed member whose label has no ` any time` part.
pub const NO_ANYTIME_TEXT: &str = "No spending path of these coins spends at any time; this version builds PSBTs for that path only.";

/// Pay to's refusal text.
pub const PAY_TO_REFUSED_TEXT: &str = "Bitcoin Core does not accept this as a signet address.";

/// Pay to's refusal text for an address of another network, `name` this window's.
pub fn not_an_address_of(name: impl std::fmt::Display) -> String {
    format!("This is not a {name} address. Ask the person who gave it to you for a {name} address.")
}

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

// Words of refugium-view `send/fallback.rs` (Studio P0, B-18).
pub const TO_BUILD_WITH_THIS_CHANGE_TYPE: &str = "To build with this change, type this sentence:";
pub const I_KNOW_MY_HEIR_CAN_SPEND: &str = "I know my heir can spend this immediately";
pub const TYPE_THE_SENTENCE_ABOVE_LETTER_CASE: &str =
    "Type the sentence above. Letter case and extra spaces do not matter.";
pub const THE_SENTENCE_MATCHES: &str = "The sentence matches.";
pub const BUILD_TURNS_ON_WHEN_THE_SENTENCE: &str = "Build turns on when the sentence matches.";
pub const BUILD_TURNS_ON_WHEN_THE_BOX: &str = "Build turns on when the box is ticked.";
pub fn no_epoch_of_takes_deposits_now(
    refuge: impl std::fmt::Display,
    e_title: impl std::fmt::Display,
) -> String {
    format!("No epoch of {refuge} takes deposits now, so the change goes back to {e_title}")
}
pub fn holds_this_payments_change_it_opens(
    e_title: impl std::fmt::Display,
    wait: impl std::fmt::Display,
    date: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} holds this payment's change: it opens to your heirs {wait} after it confirms or on {date}, whichever comes later."
    )
}
pub fn holds_this_payments_change_confirmed_in(
    p1: impl std::fmt::Display,
    e_title: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} holds this payment's change: confirmed in the next block, it opens to your heirs at {}.",
        p1
    )
}
pub fn opened_to_your_heirs_at_your(
    p1: impl std::fmt::Display,
    e_title: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} opened to your heirs at {}: your heirs can spend this payment's change at once.",
        p1
    )
}
pub fn opened_to_your_heirs_on_your(
    e_title: impl std::fmt::Display,
    d: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} opened to your heirs on {d}: your heirs can spend this payment's change at once."
    )
}
pub fn opened_to_your_heirs_at_or_2(
    p1: impl std::fmt::Display,
    e_title: impl std::fmt::Display,
    d: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} opened to your heirs at {} or on {d}, whichever came first: your heirs can spend this payment's change at once.",
        p1
    )
}
pub fn opened_to_your_heirs_on_your_2(
    e_title: impl std::fmt::Display,
    d: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} opened to your heirs on {d}: your heirs can spend this payment's change at once."
    )
}
pub fn opens_to_your_heirs_at_from_2(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    e_title: impl std::fmt::Display,
    days: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} opens to your heirs at {}, {days} from now: from {} your heirs can spend this payment's change.",
        p1, p2
    )
}
pub fn i_know_my_heir_can_spend_4(
    p1: impl std::fmt::Display,
    days: impl std::fmt::Display,
) -> String {
    format!(
        "I know my heir can spend this from {}, {days} from now.",
        p1
    )
}
pub fn opens_to_your_heirs_on_from(
    e_title: impl std::fmt::Display,
    d: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} opens to your heirs on {d}: from that date your heirs can spend this payment's change."
    )
}
pub fn i_know_my_heir_can_spend_5(d: impl std::fmt::Display) -> String {
    format!("I know my heir can spend this from {d}.")
}
pub fn opens_to_your_heirs_at_or_3(
    p1: impl std::fmt::Display,
    e_title: impl std::fmt::Display,
    d: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} opens to your heirs at {} or on {d}, whichever comes first: from then your heirs can spend this payment's change.",
        p1
    )
}
pub fn i_know_my_heir_can_spend_6(p1: impl std::fmt::Display, d: impl std::fmt::Display) -> String {
    format!(
        "I know my heir can spend this from {} or {d}, whichever comes first.",
        p1
    )
}

/// Under Pay to: an address Bitcoin Core accepts whose type this version does not know.
pub const PAY_TO_UNKNOWN_TYPE: &str =
    "This version does not know this address type. Use a newer version.";

// Words of refugium-view `send/mod.rs` (Studio P0, B-18).
pub fn bitcoin_core_does_not_accept_this(p1: impl std::fmt::Display) -> String {
    format!("Bitcoin Core does not accept this as a {} address.", p1)
}

// Words of refugium-view `send/texts.rs` (Studio P0, B-18).
pub fn main_wallet(p1: impl std::fmt::Display, wallet: impl std::fmt::Display) -> String {
    format!("{wallet}, Main wallet: {}", p1)
}
pub fn variant_s_in_this_epoch_stays(
    p1: impl std::fmt::Display,
    variant: impl std::fmt::Display,
) -> String {
    format!(
        "Variant {variant}'s {} in this epoch stays where it is.",
        p1
    )
}
pub fn amount_digits_with_as_the_decimal(p1: impl std::fmt::Display) -> String {
    format!(
        "Amount: digits with \".\" as the decimal point, more than 0, at most {}, with at most 8 \
         decimals.",
        p1
    )
}
pub fn not_signed_this_psbt_can_be(p1: impl std::fmt::Display) -> String {
    format!(
        "Not signed. This PSBT can be signed only by a path that spends at any time: {}. Refugium Wallet cannot sign or broadcast in this version.",
        p1
    )
}
pub fn not_signed_this_psbt_can_be_2(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
) -> String {
    format!(
        "Not signed. This PSBT can be signed by a path that spends at any time: {}, or by the heir's path, whose lock at {} is reached. Refugium Wallet cannot sign or broadcast in this version.",
        p1, p2
    )
}
pub fn if_you_are_the_heir_whose_lock(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    block: impl std::fmt::Display,
    everything: &str,
) -> String {
    format!(
        "If you are the heir whose lock at {} is reached: you cannot spend the change, {}, alone before {block}. To keep it within your reach, do not save this PSBT: put an address of a new wallet that is only yours in Pay to, tick \"{everything}\" and build again.",
        p1, p2
    )
}
pub fn fee_2(p1: impl std::fmt::Display) -> String {
    format!("Fee: {}", p1)
}
pub fn fee_sat_vb(p1: impl std::fmt::Display, p2: impl std::fmt::Display) -> String {
    format!("Fee: {} ({} sat/vB)", p1, p2)
}
pub fn fee_to_sat_vb_by_the(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    p3: impl std::fmt::Display,
) -> String {
    format!(
        "Fee: {} ({} to {} sat/vB, by the path that signs)",
        p1, p2, p3
    )
}
pub fn inputs_2(p1: impl std::fmt::Display, count: impl std::fmt::Display) -> String {
    format!("Inputs: {count}, {}", p1)
}

/// T-RP-01: the question under From, in a wallet with an heir whose money must rest.
pub const WHO_WILL_SIGN: &str = "Who will sign?";

/// T-RP-02: today's payment.
pub fn those_who_can_spend_at_any_time(parts: impl std::fmt::Display) -> String {
    format!("Those who can spend at any time: {parts}")
}

/// T-RP-03: today's payment once an heir's date is reached.
pub fn those_who_can_spend_or_the_heir(
    parts: impl std::fmt::Display,
    block: impl std::fmt::Display,
) -> String {
    format!(
        "Those who can spend at any time: {parts}, or the heir whose lock at {block} is reached"
    )
}

/// T-RP-04: the heir whose money must rest `wait`.
pub fn an_heir_whose_money_must_rest(wait: impl std::fmt::Display) -> String {
    format!("An heir whose money must rest {wait}, alone")
}

/// T-RP-05.
pub fn rested_long_enough(
    count: impl std::fmt::Display,
    all: impl std::fmt::Display,
    sum: impl std::fmt::Display,
) -> String {
    format!("Rested long enough: {count} of {all} sums, {sum}.")
}

/// T-RP-06.
pub fn no_sum_has_rested(when: impl std::fmt::Display) -> String {
    format!("No sum has rested long enough yet. The first one can be paid from {when}.")
}

/// T-RP-07.
pub fn rests_until(sum: impl std::fmt::Display, when: impl std::fmt::Display) -> String {
    format!("{sum} rests until {when}.")
}

/// T-RP-08.
pub fn more_sums_rest_longer(
    count: impl std::fmt::Display,
    sum: impl std::fmt::Display,
    when: impl std::fmt::Display,
) -> String {
    format!("{count} more sums, {sum} together, rest longer. The last one rests until {when}.")
}

/// T-RP-09: the tick box in place of [`EVERYTHING_LABEL`].
pub const EVERYTHING_RESTED_LABEL: &str = "Send everything that has rested";

/// T-RP-10: one heir of its list.
pub fn by_an_heir_whose_money_must_rest(wait: impl std::fmt::Display) -> String {
    format!("by an heir whose money must rest {wait}, alone")
}

/// T-RP-10b: one group of its list, after the heirs.
pub fn by_several_together_after_the_money(wait: impl std::fmt::Display) -> String {
    format!("by several keys together, after the money has rested {wait}")
}

/// T-RP-10.
pub fn not_signed_this_psbt_can_be_3(
    rests: impl std::fmt::Display,
    parts: impl std::fmt::Display,
) -> String {
    format!(
        "Not signed. This PSBT can be signed {rests}, or by a path that spends at any time: {parts}. Refugium Wallet cannot sign or broadcast in this version."
    )
}

/// T-RP-11: the change of an heir whose money must rest `wait`.
pub fn if_you_sign_as_the_heir_whose_money(
    wait: impl std::fmt::Display,
    change: impl std::fmt::Display,
) -> String {
    format!(
        "If you sign as the heir whose money must rest {wait}: the change, {change}, starts to rest again when this payment confirms. You cannot spend it alone for {wait} from then. To keep it within your reach, do not save this PSBT: put an address of a new wallet that is only yours in Pay to, tick \"{EVERYTHING_RESTED_LABEL}\" and build again."
    )
}

/// T-RP-11b: [`if_you_sign_as_the_heir_whose_money`] when more than one waiting time can sign.
pub fn if_you_sign_as_an_heir_whose_money(
    waits: impl std::fmt::Display,
    change: impl std::fmt::Display,
) -> String {
    format!(
        "If you sign as an heir whose money must rest {waits}: the change, {change}, starts to rest again when this payment confirms. You cannot spend it alone until it has rested that long again. To keep it within your reach, do not save this PSBT: put an address of a new wallet that is only yours in Pay to, tick \"{EVERYTHING_RESTED_LABEL}\" and build again."
    )
}

/// T-RP-12: under today's payment, in a wallet with an heir whose money must rest.
pub const RESTING_HEIR_CANNOT_SIGN: &str = "Whoever can spend only after the money has rested cannot sign this PSBT. If that is you, do not save it: find the line with your waiting time under \"Who will sign?\". If you can choose it, choose it and build again. If it is off, the line says why.";

/// T-RP-13.
pub const NO_CONFIRMED_MONEY_NOW: &str =
    "This wallet holds no confirmed money now. Nothing was built.";

/// T-RP-14.
pub fn bitcoin_core_undid_blocks(when: impl std::fmt::Display) -> String {
    format!(
        "Bitcoin Core undid blocks after this PSBT was built: not every sum it spends has rested long enough now. Bitcoin Core refuses this payment before {when}. After that the same PSBT works."
    )
}

/// Above the Review of a payment signed at a reached height that lies ahead again.
pub fn bitcoin_core_undid_the_reached_block(
    block: impl std::fmt::Display,
    when: impl std::fmt::Display,
) -> String {
    format!(
        "Bitcoin Core undid blocks after this PSBT was built: {block} is not reached any more. Bitcoin Core refuses this payment before {when}. After that the same PSBT works."
    )
}

/// T-RP-15: in place of [`ISMINE_TEXT`] for an heir whose money must rest.
pub const ISMINE_RESTED_TEXT: &str = "This address belongs to this Refugium. Money you pay there follows the rules of the wallet it goes to: a waiting time there starts from the beginning, and a date there that has not come still holds. To have the money for yourself, pay an address of a new wallet that is only yours.";

/// T-RP-16: the save dialog's default file name.
pub fn unsigned_rested_blocks_psbt(blocks: impl std::fmt::Display) -> String {
    format!("unsigned-rested-{blocks}-blocks.psbt")
}

/// T-PW-07.
pub const MISSING_TIMES: &str = "Refugium Wallet could not read when these coins came in, so it cannot tell which have rested. Press Recheck balance on the wallet screen to read again.";
/// T-PW-01.
pub const PW_01: &str =
    r#"Those who can spend at any time: {parts}, or those whose date has come: {locks}"#;
/// T-PW-05.
pub const PW_05: &str = r#"The date has not come yet. Nothing can be paid before {lock}, and each sum must also have rested {wait}."#;
/// T-PW-06.
pub const PW_06: &str = r#"A date has come: {locks}. Not yet: {locks}. If yours is not yet, this choice is not for you."#;
/// T-PW-08.
pub const PW_08: &str =
    r#"by an heir whose money must rest {wait} and whose date, {locks}, has come, alone"#;
/// T-PW-09.
pub const PW_09: &str = r#"by several keys together, after the money has rested {wait} and their date, {locks}, has come"#;
/// T-PW-10.
pub const PW_10: &str = r#"Not signed. This PSBT can be signed by a path that spends at any time: {parts}, or by those whose date has come: {locks}. Refugium Wallet cannot sign or broadcast in this version."#;
/// T-PW-11.
pub const PW_11: &str = r#"If several keys sign after the money has rested {wait}: the change, {change}, starts to rest again when this payment confirms. You cannot spend it that way before it has rested that long again. To keep it within your reach, do not save this PSBT: put an address of the new wallet in Pay to, tick "Send everything that has rested" and build again."#;
/// T-PW-12.
pub const PW_12: &str = r#"If you sign because your date has come: you cannot spend the change, {change}, that way before {lock}. To keep it within your reach, do not save this PSBT: put an address of a new wallet that is only yours in Pay to, tick "{everything}" and build again."#;
pub const WHICHEVER_DATE: &str = ", whichever is your date";
pub const PW_02: &str = "An heir whose money must rest {w} and whose date must have come, alone";
pub const PW_03: &str = "Several keys together, once the money has rested {w}";
pub const PW_04: &str =
    "Several keys together, once the money has rested {w} and their date has come";
pub const NO_SUCH_LINE: &str = " If there is no such line, this version cannot build your payment.";
pub fn about_days(n: impl std::fmt::Display) -> String {
    let n = n.to_string();
    if n == "1" {
        "about 1 day".to_owned()
    } else {
        format!("about {n} days")
    }
}

/// T-LW-40.
pub const LW_40: &str = "Those whose block has come";

/// T-LW-41.
pub const LW_41: &str = "Those whose date has come";

/// T-LW-42.
pub const LW_42: &str = "One key alone, once the money has rested {wait}";

/// T-LW-43.
pub const LW_43: &str = "One key alone, once the money has rested {wait} and its date has come";

/// T-LW-44.
pub const LW_44: &str = "All blocks have come: {locks}.";

/// T-LW-45.
pub const LW_45: &str = "Nothing can be paid this way before {lock}.";

/// T-LW-46.
pub const LW_46: &str = "Not signed. This PSBT can be signed only {list}. Refugium Wallet cannot sign or broadcast in this version.";

/// T-LW-47.
pub const LW_47: &str = "by those whose lock has come: {locks}";

/// T-LW-48.
pub const LW_48: &str = "by one key alone whose money must rest {wait}";

/// T-LW-49.
pub const LW_49: &str =
    "by one key alone whose money must rest {wait} and whose date, {locks}, has come";

/// T-LW-50.
pub const LW_50: &str = "The change, {change}, starts to rest again when this payment confirms: nobody can spend it that way before it has rested {wait} again.";

/// T-LW-51.
pub const LW_51: &str = "These coins can be spent now, but this version cannot build the payment.";

/// T-LW-52.
pub const LW_52: &str = "The change, {change}, goes back into this wallet. It is not locked again: those whose lock has come and who need no rest ({locks}) can spend it as soon as this payment confirms.";

/// T-LW-53.
pub const LW_53: &str = " On a way to spend that asks for a rest, it starts to rest again.";

/// T-LW-54.
pub const LW_54: &str = " What has come stays open ({locks}): only the rest starts again.";

/// T-LW-55.
pub const LW_55: &str = " Those whose lock has come and who need no rest ({locks}) can spend it as soon as this payment confirms.";

/// T-LW-56.
pub const LW_56: &str = " To keep it within reach, do not save this PSBT: put an address of a new wallet in Pay to, tick \"Send everything that has rested\" and build again.";

/// T-LW-69.
pub const LW_69: &str = "All dates have come: {locks}.";
