//! The wallet screen's variant notice and "Move them into this wallet" (canvas S-8, design/
//! SPEC_variants_move_in.md): a variant is mr member (e, s), s above 0, of refuge k. This module
//! holds the notice model (VM-3, VM-4), the button and its off reasons (VM-5), the moved coins'
//! opening and the acknowledgement block (VM-2, VM-6 items 1 and 8) and every text of VM-11. The
//! action model ([`crate::action`]) draws step 1 and runs Continue's Build job from it.
//!
//! SKELETON (plan step S2): every function body is `todo!()`.
#![allow(unused_variables, dead_code, clippy::too_many_arguments)]

use refugium_node::node::Node;

use crate::balance::{BalanceModel, FirstEpoch};
use crate::epoch::Kind;
use crate::restore::RestoreModel;
use crate::wallet::{Coin, Reading};

/// T-VM-06: the button, the crumb part and step 1's title.
pub const BUTTON_LABEL: &str = "Move them into this wallet";
/// T-VM-19d: the lead's ending, later.
pub const END_LATER: &str = ": they open to your heirs later than they do now.";
/// T-VM-19e: the lead's ending, every coin sooner.
pub const END_SOONER: &str = ": they open to your heirs sooner than they do now.";
/// T-VM-22: box line 4.
pub const BOX_LINE_NOTHING_MOVES: &str =
    "Nothing moves until the signed transaction is sent and confirms.";
/// T-VM-24: the Into head.
pub const INTO_HEAD: &str = "Into";
/// T-VM-25: the Into refuge line.
pub const INTO_REFUGE: &str = "Main wallet";
/// T-VM-26: the After head.
pub const AFTER_HEAD: &str = "After, in the Main wallet";
/// T-VM-28: Details row 3's label.
pub const ARRIVES_LABEL: &str = "Arrives in the Main wallet";
/// T-VM-29: Details row 4's label.
pub const NEW_WAIT_LABEL: &str = "Their new wait ends";
/// T-VM-33: beside Continue, fee too high.
pub const REASON_FEE: &str = "Continue turns on when the fee is below the amount.";
/// T-VM-35: under the buttons, the PSBT check failed.
pub const PSBT_CHECK_FAILED: &str = "Bitcoin Core built a transaction that does not match what this screen shows, so Refugium did not keep it. Nothing was saved.";
/// T-VM-40: the field label of the open, sooner, unknown-opening and cannot-tell blocks.
pub const SENTENCE_LABEL: &str = "To move them anyway, type this sentence:";
/// T-VM-54: the cannot-tell block's body.
pub const CANNOT_TELL_BODY: &str = "This wallet's locks do not give Refugium a block height or a date for when its coins open to your heirs, so it cannot tell whether this move opens these coins sooner. Take it that your heirs may be able to spend them as soon as the move confirms.";
/// T-VM-55: the cannot-tell block's tick box.
pub const CANNOT_TELL_TICK: &str =
    "I know my heir may be able to spend this as soon as the move confirms.";
/// T-VM-56: the After caption when the moved coins' opening cannot be told.
pub const CANNOT_TELL_AFTER: &str = "Refugium cannot tell when these coins open to your heirs.";

/// The button of one notice (VM-5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantButton {
    /// T-VM-06.
    pub label: &'static str,
    /// On, or off (drawn at 0.5).
    pub enabled: bool,
    /// Its off reason beside it, when it has a text (the order-3 reason is mr's panel alone).
    pub reason: Option<String>,
    /// mr's panel shows under the actions card (d(k) refused, or o(k) refused while e < d(k)).
    pub panel: bool,
}

/// What the button is decided from (VM-5).
#[derive(Clone, Debug)]
pub struct ButtonInput<'a> {
    /// `<R>`.
    pub refuge: &'a str,
    /// Epoch e of wallet (k, e).
    pub e: u64,
    /// The variant's slot s.
    pub slot: u64,
    /// The running job's line, while a job runs (order 1).
    pub job_line: Option<&'a str>,
    /// d(k).
    pub d: &'a FirstEpoch,
    /// o(k).
    pub o: &'a FirstEpoch,
    /// Whether the variant has a confirmed counted output (order 4).
    pub confirmed_coins: bool,
    /// The variant's receive descriptor (orders 5 and 6).
    pub descriptor: &'a str,
    /// V's label read.
    pub reading: Option<&'a Reading>,
    /// Whether the kept export lists wallet (k, e)'s receive descriptor (order 7).
    pub target_listed: bool,
}

/// The button: on, or off with the reason of the first row of VM-5 that applies.
pub fn button(input: &ButtonInput<'_>) -> VariantButton {
    todo!()
}

/// One variant's notice (VM-4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantNotice {
    /// The variant's slot s (1 or more).
    pub slot: u64,
    /// T-VM-07.
    pub heading: String,
    /// T-VM-08 to T-VM-14.
    pub body: String,
    /// T-VM-15, when the variant has unconfirmed counted outputs and confirmed ones too.
    pub unconfirmed: Option<String>,
    /// The label the "Show details" fold holds (case (d) of the body).
    pub details: Option<String>,
    /// T-VM-06 and its off reason.
    pub button: VariantButton,
}

/// The wallet screen's variant part: the header's epoch line and the notices.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VariantNotices {
    /// T-VM-04 or T-VM-05, beside "This wallet <total>".
    pub header_line: Option<String>,
    /// One per variant with coins, by s.
    pub notices: Vec<VariantNotice>,
}

impl BalanceModel {
    /// The variant notices of wallet (k, e) of refuge `refuge` from the latest read with amounts;
    /// `None` without one (the panel's text stands, SP-6).
    pub fn variant_notices(
        &self,
        restore: &RestoreModel,
        node: &Node,
        k: usize,
        e: u64,
        refuge: &str,
    ) -> Option<VariantNotices> {
        todo!()
    }
}

/// The moved coins' opening (VM-2): K1 to K4.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Opening {
    /// No calendar date: height `h`.
    K1 { h: u64 },
    /// A calendar date and a height: `h` or the date, whichever comes first.
    K2 { h: u64, date: String },
    /// A calendar date, no height.
    K3 { date: String },
    /// Cannot be told.
    K4,
}

/// Which acknowledgement block step 1 asks for (VM-6 item 8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AckKind {
    /// No block.
    None,
    /// Epoch e open: the typed sentence.
    Open,
    /// Epoch e inside the lead: one tick box (K4: the cannot-tell tick).
    InsideLead,
    /// An epoch that takes deposits or later, the move opens a coin sooner: sentence and tick.
    Sooner {
        /// Every coin sooner (T-VM-19e), else some (T-VM-19h).
        all: bool,
    },
    /// An epoch that takes deposits or later, `hv`, `hy` unknown or K2 or K3: sentence and tick.
    Unknown,
    /// An epoch that takes deposits or later, K4: sentence and the cannot-tell tick.
    CannotTell,
}

/// What the opening and the block are decided from.
#[derive(Clone, Debug)]
pub(crate) struct AckInput<'a> {
    /// The kind of wallet (k, e) (VM-2).
    pub kind: Option<Kind>,
    /// Epoch e.
    pub e: u64,
    /// Wallet (k, e)'s receive label.
    pub m_label: &'a str,
    /// The variant's receive label.
    pub v_label: &'a str,
    /// The tip.
    pub blocks: u64,
    /// The tip's median time.
    pub mediantime: u64,
    /// The variant's counted outputs: (satoshis, confirmations).
    pub coins: &'a [Coin],
}

/// The values of the moved coins' opening for a tip (VM-2).
#[derive(Clone, Debug)]
pub(crate) struct Heights {
    /// `hv`: V's opening for the oldest confirmed output.
    pub hv: Option<u64>,
    /// `hy`: V's opening for the youngest confirmed output.
    pub hy: Option<u64>,
    /// `h`: the After height.
    pub h: Option<u64>,
    /// The moved coins' opening.
    pub opening: Opening,
}

/// `hv`, `hy`, `h` and the opening.
pub(crate) fn heights(i: &AckInput<'_>) -> Heights {
    todo!()
}

/// The block of VM-6 item 8 that applies.
pub(crate) fn ack_kind(i: &AckInput<'_>) -> AckKind {
    todo!()
}
