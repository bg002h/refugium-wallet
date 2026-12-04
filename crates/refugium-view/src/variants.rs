//! The wallet screen's variant notice and "Move them into this wallet" (canvas S-8, design/
//! SPEC_variants_move_in.md): a variant is mr member (e, s), s above 0, of refuge k. This module
//! holds the notice model (VM-3, VM-4), the button and its off reasons (VM-5), the moved coins'
//! opening and the acknowledgement block (VM-2, VM-6 items 1 and 8) and every text of VM-11. The
//! action model ([`crate::action`]) draws step 1 and runs Continue's Build job from it.

use mr_codec::api::WatchDescriptor;
use refugium_node::node::Node;

use crate::balance::{BalanceModel, FirstEpoch, sbtc};
use crate::dashboard::format::{self, Dating, Tip, epoch_title};
use crate::epoch::Kind;
use crate::restore::RestoreModel;
use crate::wallet::{
    Coin, Lock, PartKind, Reading, days_to_date, read_label, wallet_descriptor, wallet_open_height,
};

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
/// T-VM-20: box line 1.
pub(crate) fn box_line_1(vshort: &str) -> String {
    format!(
        "When you continue, Refugium saves this transaction as an unsigned PSBT file. This computer's wallet needs {vshort}'s descriptor to spend these coins: Refugium added it from your seed phrases and Refugium plate when it set up this wallet. Sign the PSBT on your signer and send it with your own tools: Refugium Wallet cannot sign or broadcast in this version."
    )
}

/// T-VM-21: box line 2.
pub(crate) fn box_line_2(vshort: &str) -> String {
    format!("Your signer needs {vshort}'s policy registered before it signs this.")
}

/// T-VM-53: cannot-tell block heading.
pub const CANNOT_TELL_HEAD: &str = "Review when your heirs could spend coins moved into <E>";
/// T-VM-27's lead: "Coins moved, from " and `<VNAME>` follow.
pub const MOVED_LABEL: &str = "Coins moved, from ";
/// T-VM-29: Details row 4's label.
pub const NEW_WAIT_LABEL: &str = "Their new wait ends";
/// T-VM-33: beside Continue, fee too high.
pub(crate) const REASON_FEE: &str = "Continue turns on when the fee is below the amount.";
/// T-VM-35: under the buttons, the PSBT check failed.
pub const PSBT_CHECK_FAILED: &str = "Bitcoin Core built a transaction that does not match what this screen shows, so Refugium did not keep it. Nothing was saved.";
/// T-VM-34: under the buttons, nothing to move at Continue.
pub(crate) fn empty_set_text(slot: u64) -> String {
    format!(
        "{} holds no confirmed coins to move now. Press Recheck balance on the wallet screen to read again.",
        vshort(slot)
    )
}
/// T-VM-40: the field label of the open, sooner, unknown-opening and cannot-tell blocks.
pub const SENTENCE_LABEL: &str = "To move them anyway, type this sentence:";
/// Confirmation for a move that might bring heir access forward.
pub const TIMING_SENTENCE: &str = "I have reviewed when my heirs could spend the moved coins";
/// T-VM-54: the cannot-tell block's body.
pub const CANNOT_TELL_BODY: &str = "Refugium cannot determine the exact opening from these locks. Moving the coins could give your heirs access sooner.";
/// T-VM-55: the cannot-tell block's tick box.
pub const CANNOT_TELL_TICK: &str = "I understand this move could give my heirs access sooner.";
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
    /// V's label (order 6: a part ending " any time").
    pub label: &'a str,
    /// Whether the kept export lists wallet (k, e)'s receive descriptor (order 7).
    pub target_listed: bool,
}

/// The button: on, or off with the reason of the first row of VM-5 that applies.
pub fn button(input: &ButtonInput<'_>) -> VariantButton {
    let off = |reason: Option<String>, panel: bool| VariantButton {
        label: BUTTON_LABEL,
        enabled: false,
        reason,
        panel,
    };
    if let Some(line) = input.job_line {
        return off(Some(line.to_owned()), false);
    }
    if matches!(input.d, FirstEpoch::Refused(_)) {
        return off(Some(crate::wallet::texts::d_unknown(input.refuge)), true);
    }
    if matches!(input.o, FirstEpoch::Refused(_))
        && matches!(input.d, FirstEpoch::Epoch(x) if input.e < *x)
    {
        return off(None, true);
    }
    if !input.confirmed_coins {
        return off(
            Some(format!(
                "{} holds no confirmed coins to move yet.",
                vshort(input.slot)
            )),
            false,
        );
    }
    if input.descriptor.starts_with("tr(") {
        return off(Some(crate::send::texts::TAPROOT_TEXT.to_owned()), false);
    }
    let any_time = !crate::send::any_time_parts(input.label).is_empty();
    if !input.descriptor.starts_with("wsh(") || !any_time {
        return off(Some(crate::send::texts::NO_ANYTIME_TEXT.to_owned()), false);
    }
    if !input.target_listed {
        let name = crate::balance::wallet_name(input.refuge, input.e);
        return off(Some(crate::balance::no_member_for(&name)), false);
    }
    VariantButton {
        label: BUTTON_LABEL,
        enabled: true,
        reason: None,
        panel: false,
    }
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

/// One variant's counted outputs by kind.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Tally {
    /// Every counted output.
    pub all: u64,
    /// The confirmed ones.
    pub confirmed: u64,
    /// The unconfirmed ones.
    pub unconfirmed: u64,
    /// The confirmations of the oldest confirmed output.
    pub oldest: Option<u64>,
    /// The confirmations of the youngest confirmed output.
    pub youngest: Option<u64>,
    /// How many outputs.
    pub count: usize,
}

pub(crate) fn tally(coins: &[Coin]) -> Tally {
    let mut t = Tally::default();
    for c in coins {
        t.count += 1;
        t.all = t.all.saturating_add(c.sats);
        if c.confirmations >= 1 {
            t.confirmed = t.confirmed.saturating_add(c.sats);
            t.oldest = Some(t.oldest.map_or(c.confirmations, |o| o.max(c.confirmations)));
            t.youngest = Some(
                t.youngest
                    .map_or(c.confirmations, |o| o.min(c.confirmations)),
            );
        } else {
            t.unconfirmed = t.unconfirmed.saturating_add(c.sats);
        }
    }
    t
}

/// Whether some part of `r` has a `from <YYYY-MM-DD>` lock.
pub(crate) fn has_from_date(r: &Reading) -> bool {
    r.parts
        .iter()
        .any(|p| p.locks.iter().any(|l| matches!(l, Lock::FromDate(_))))
}

/// A no-wait variant: every part of its reading has kind `Open` (VM-2).
pub(crate) fn no_wait(r: &Reading) -> bool {
    r.parts.iter().all(|p| p.kind == PartKind::Open)
}

/// `<VSHORT>`.
pub(crate) fn vshort(slot: u64) -> String {
    format!("Variant {slot}")
}

/// A wait of `n` blocks as T-VM-01 writes it: "26,280-block wait (164 to 201 days)".
fn block_wait(n: u64) -> String {
    wait_words(n)
        .replacen(" blocks (", "-block wait (", 1)
        .replacen(" block (", "-block wait (", 1)
}

/// `wait_text(n)`, "26,280 blocks (164 to 201 days)".
pub(crate) fn wait_words(n: u64) -> String {
    format::wait_text(u32::try_from(n).unwrap_or(u32::MAX))
}

/// `<VNAME>`: T-VM-01 when the wait is a block count, T-VM-02 for a no-wait variant, else T-VM-03.
pub(crate) fn vname(slot: u64, r: Option<&Reading>) -> String {
    match r {
        Some(r) if r.wait_blocks.is_some() => format!(
            "Variant {slot}, {}",
            block_wait(r.wait_blocks.unwrap_or_default())
        ),
        Some(r) if no_wait(r) => format!("Variant {slot}, no wait"),
        _ => vshort(slot),
    }
}

/// `<WHEN h>`: `format::block(h)`, then ", " and `about_when(h, tip)` when that answers.
pub(crate) fn when_h(h: u64, blocks: u64, mediantime: u64) -> String {
    let tip = Tip {
        height: i64::try_from(blocks).unwrap_or(i64::MAX),
        time: i64::try_from(mediantime).unwrap_or(i64::MAX),
    };
    let hi = i64::try_from(h).unwrap_or(i64::MAX);
    match format::about_when(hi, Dating::Live(tip)) {
        Some(a) => format!("{}, {a}", format::block(hi)),
        None => format::block(hi),
    }
}

/// A coin of `c` confirmations opens, by V's reading (`hv` or `hy`): none when V's reading is not
/// read, has a `from <YYYY-MM-DD>` lock, or the coin is not confirmed (VM-2).
pub(crate) fn open_of(r: Option<&Reading>, blocks: u64, c: Option<u64>) -> Option<u64> {
    let r = r?;
    if has_from_date(r) {
        return None;
    }
    c?;
    wallet_open_height(r, blocks, c)
}

const PRE_WAIT: &str = "A variant is a copy of this wallet with a different wait. ";
const POST: &str = "A future version shows each variant as its own wallet.";

fn counts(e: &str, sum: &str) -> String {
    format!("The dashboard counts them in {e}'s {sum}. {POST}")
}

/// T-VM-15.
pub(crate) fn unconfirmed_line(unconfirmed: u64, slot: u64) -> String {
    format!(
        "{} in {} is not confirmed yet and stays there. Once it confirms, move it too.",
        sbtc(unconfirmed),
        vshort(slot)
    )
}

/// The members of wallet (k, e) in the latest read: each as its index in the read and its slot.
fn places(descs: &[WatchDescriptor], k: usize, e: u64) -> Vec<(usize, u64)> {
    let (labels, _) = crate::balance::read::members(descs);
    labels
        .iter()
        .enumerate()
        .filter(|(i, l)| !labels[..*i].contains(l))
        .filter_map(|(i, l)| {
            let (k2, e2, s) = crate::balance::grid_place(l)?;
            (k2 == k && e2 == e).then_some((i, u64::try_from(s).ok()?))
        })
        .collect()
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
        let c = self.latest_counted(restore, node)?;
        let kept = restore.kept(node)?;
        let blocks = c.epochs.blocks;
        let mediantime = c.epochs.mediantime;
        let at = places(&kept.descriptors, k, e);
        let coins_of = |i: usize| c.coins.get(i).map(Vec::as_slice).unwrap_or_default();
        let sum_all: u64 = at
            .iter()
            .map(|(i, _)| tally(coins_of(*i)).all)
            .fold(0, u64::saturating_add);
        let e_title = epoch_title(e);
        let sum = sbtc(sum_all);
        let target = wallet_descriptor(&kept.descriptors, k, e);
        let m_coins = at
            .iter()
            .find(|(_, s)| *s == 0)
            .map(|(i, _)| coins_of(*i))
            .unwrap_or_default();
        let m_reading = target.and_then(|w| read_label(&w.label));
        let mt = tally(m_coins);
        let hm = open_of(m_reading.as_ref(), blocks, mt.oldest);
        let mut vs: Vec<(usize, u64)> = at.iter().copied().filter(|(_, s)| *s >= 1).collect();
        vs.sort_by_key(|(_, s)| *s);
        let mut notices = Vec::new();
        for (i, slot) in vs {
            let coins = coins_of(i);
            let t = tally(coins);
            if t.all == 0 {
                continue;
            }
            let Some(label) = crate::balance::read::members(&kept.descriptors)
                .0
                .get(i)
                .cloned()
            else {
                continue;
            };
            let v_reading = read_label(&label);
            let hv = open_of(v_reading.as_ref(), blocks, t.oldest);
            let name = vname(slot, v_reading.as_ref());
            let heading = format!(
                "This epoch also holds {} in {name}, which this version does not show",
                sbtc(t.all)
            );
            let nv = v_reading.as_ref().and_then(|r| r.wait_blocks);
            let nm = m_reading.as_ref().and_then(|r| r.wait_blocks);
            let open_now = v_reading.as_ref().is_some_and(no_wait);
            let mut details = None;
            let body = if open_now {
                format!(
                    "{PRE_WAIT}This one has no wait: your heirs can spend its coins now. {}",
                    counts(&e_title, &sum)
                )
            } else if hv.is_some_and(|h| h <= blocks) {
                format!(
                    "{PRE_WAIT}This one's wait has ended: your heirs can spend its coins now. {}",
                    counts(&e_title, &sum)
                )
            } else if t.confirmed == 0 {
                format!(
                    "{PRE_WAIT}Its coins are not confirmed yet. {}",
                    counts(&e_title, &sum)
                )
            } else if let (Some(nv), Some(nm), Some(hv)) = (nv, nm, hv)
                && nv != nm
                && hv > blocks
            {
                // T-VM-11 only when no coin of wallet (k, e) opens at or before `hv` and it holds
                // one; T-VM-12 (it holds none) and T-VM-13 (one opens first) leave the clause out.
                let before_here = mt.count > 0
                    && hm.is_none_or(|h| h > hv)
                    && !m_reading.as_ref().is_some_and(has_from_date);
                let clause = if before_here {
                    ", before any coins here"
                } else {
                    ""
                };
                format!(
                    "{PRE_WAIT}This one waits {}, not {}: its coins have {} left and open to your heirs at {}{clause}. {}",
                    wait_words(nv),
                    wait_words(nm),
                    wait_words(hv - blocks),
                    when_h(hv, blocks, mediantime),
                    counts(&e_title, &sum)
                )
            } else {
                details = Some(label.clone());
                format!(
                    "A variant is a copy of this wallet with other locks, so its coins may open to your heirs at another time than the coins here. {}",
                    counts(&e_title, &sum)
                )
            };
            notices.push(VariantNotice {
                slot,
                heading,
                body,
                unconfirmed: (t.unconfirmed > 0 && t.confirmed > 0)
                    .then(|| unconfirmed_line(t.unconfirmed, slot)),
                details,
                button: button(&ButtonInput {
                    refuge,
                    e,
                    slot,
                    job_line: node.job_line(),
                    d: c.epochs.d.get(k).unwrap_or(&FirstEpoch::None),
                    o: c.epochs.o.get(k).unwrap_or(&FirstEpoch::None),
                    confirmed_coins: t.confirmed > 0,
                    descriptor: kept
                        .descriptors
                        .iter()
                        .find(|w| !w.change && w.label == label)
                        .map_or("", |w| w.descriptor.as_str()),
                    label: &label,
                    target_listed: target.is_some(),
                }),
            });
        }
        let header_line = match notices.len() {
            0 => None,
            1 => Some(format!("{sum} in {e_title} with a variant")),
            _ => Some(format!("{sum} in {e_title} with variants")),
        };
        Some(VariantNotices {
            header_line,
            notices,
        })
    }
}

/// The kind of wallet (k, e) for the move-in (VM-2): SP-2's kind, except that o(k) refused while
/// e is below d(k) leaves it unknown (VM-5 order 3), so no block is drawn.
pub fn move_in_kind(e: u64, d: &FirstEpoch, o: &FirstEpoch) -> Option<Kind> {
    if matches!(o, FirstEpoch::Refused(_)) && matches!(d, FirstEpoch::Epoch(x) if e < *x) {
        return None;
    }
    crate::epoch::kind_of(e, d, o)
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
    /// An expired epoch whose new coins still have spending conditions.
    ReviewLocks,
    /// Epoch e inside the lead: one tick box (K4: the cannot-tell tick).
    InsideLead,
    /// An epoch that takes deposits or later, the move opens a coin sooner: sentence and tick.
    Sooner {
        /// Every coin sooner (T-VM-19e), else some (T-VM-19h).
        all: bool,
    },
    /// An epoch that takes deposits or later, the moved coins' opening is `hy` itself (T-VM-19i):
    /// no block.
    Same,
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
    /// Wallet (k, e)'s receive label.
    pub m_label: &'a str,
    /// The variant's receive label.
    pub v_label: &'a str,
    /// The tip.
    pub blocks: u64,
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

/// The moved coins' opening for wallet (k, e)'s reading `m` and the After height `h` (VM-2).
pub(crate) fn opening_of(m: Option<&Reading>, h: Option<u64>) -> Opening {
    let Some(m) = m else {
        return Opening::K4;
    };
    let floored_date = m.parts.iter().any(|p| {
        p.kind == PartKind::Floored && p.locks.iter().any(|l| matches!(l, Lock::FromDate(_)))
    });
    if m.seconds_wait || floored_date {
        return Opening::K4;
    }
    match (&m.calendar_date, h) {
        (None, None) => Opening::K4,
        (None, Some(h)) => Opening::K1 { h },
        (Some(date), Some(h)) => Opening::K2 {
            h,
            date: date.clone(),
        },
        (Some(date), None) => Opening::K3 { date: date.clone() },
    }
}

/// `hv`, `hy`, `h` and the opening.
pub(crate) fn heights(i: &AckInput<'_>) -> Heights {
    let v = read_label(i.v_label);
    let m = read_label(i.m_label);
    let t = tally(i.coins);
    let h = m.as_ref().and_then(|r| r.coin_open_height(i.blocks + 1));
    Heights {
        hv: open_of(v.as_ref(), i.blocks, t.oldest),
        hy: open_of(v.as_ref(), i.blocks, t.youngest),
        h,
        opening: opening_of(m.as_ref(), h),
    }
}

/// The block of VM-6 item 8 that applies.
pub(crate) fn ack_kind(i: &AckInput<'_>) -> AckKind {
    let Some(kind) = i.kind else {
        return AckKind::None;
    };
    match kind {
        Kind::Open
            if read_label(i.m_label).is_some_and(|r| {
                r.independent_path_open(i.blocks, i.mediantime) || no_wait(&r)
            }) =>
        {
            AckKind::Open
        }
        Kind::Open => AckKind::ReviewLocks,
        Kind::InsideLead => AckKind::InsideLead,
        Kind::TakesDeposits | Kind::Later => {
            let hs = heights(i);
            if read_label(i.v_label).as_ref().is_some_and(no_wait) {
                return AckKind::None;
            }
            match (&hs.opening, hs.hv, hs.hy) {
                (Opening::K1 { h }, _, Some(hy)) if *h == hy => AckKind::Same,
                (Opening::K1 { h }, _, Some(hy)) if *h > hy => AckKind::None,
                (Opening::K4, _, _) => AckKind::CannotTell,
                (Opening::K1 { h }, Some(hv), Some(hy)) => {
                    if *h <= hv {
                        AckKind::Sooner { all: true }
                    } else if *h < hy {
                        AckKind::Sooner { all: false }
                    } else {
                        AckKind::None
                    }
                }
                _ => AckKind::Unknown,
            }
        }
    }
}

/// `<AFTER WHEN>`: the form of the moved coins' opening after "open to your heirs" (VM-2); none
/// for K4.
pub(crate) fn after_when(o: &Opening, blocks: u64) -> Option<String> {
    let h_text = |h: u64| {
        let base = format::block(i64::try_from(h).unwrap_or(i64::MAX));
        match days_to_date(i64::try_from(h).unwrap_or(i64::MAX), blocks) {
            Some(d) => format!("at {base}, {d} from now"),
            None => format!("at {base}"),
        }
    };
    match o {
        Opening::K1 { h } => Some(h_text(*h)),
        Opening::K2 { h, date } => Some(format!(
            "{}, or on {date}, whichever comes first",
            h_text(*h)
        )),
        Opening::K3 { date } => Some(format!("on {date}")),
        Opening::K4 => None,
    }
}

/// What the lead (VM-6 item 1) is drawn from.
pub(crate) struct LeadIn<'a> {
    pub kind: Option<Kind>,
    pub e: u64,
    pub slot: u64,
    pub vconf: u64,
    pub v_reading: Option<&'a Reading>,
    pub m_reading: Option<&'a Reading>,
    pub heights: &'a Heights,
    pub ack: &'a AckKind,
    pub blocks: u64,
    pub mediantime: u64,
}

/// Step 1's lead (T-VM-19 and its endings).
pub(crate) fn lead_text(i: &LeadIn<'_>) -> String {
    let e_title = epoch_title(i.e);
    let head = format!(
        "The {} in {} moves into this Main wallet.",
        sbtc(i.vconf),
        vname(i.slot, i.v_reading)
    );
    if *i.ack == AckKind::ReviewLocks {
        let conditions = i
            .m_reading
            .map_or_else(|| CANNOT_TELL_AFTER.to_owned(), |r| r.spending_conditions());
        return format!("{head} {conditions}");
    }
    if *i.ack == AckKind::Open {
        return format!(
            "{head} {e_title} has opened to your heirs, so they can spend these coins as soon as the move confirms."
        );
    }
    let first = match i.m_reading.and_then(|r| r.wait_blocks.map(|n| (r, n))) {
        Some((r, n)) if r.epoch_date.is_some() || r.calendar_date.is_some() => format!(
            "{head} After it, those coins wait this wallet's {}, or until {e_title}'s date if that comes first",
            wait_words(n)
        ),
        Some((_, n)) => format!(
            "{head} After it, those coins wait this wallet's {}",
            wait_words(n)
        ),
        None => format!("{head} After it, those coins open to your heirs with this wallet's coins"),
    };
    let ending = match i.kind {
        None => ".".to_owned(),
        Some(Kind::Open) => ".".to_owned(),
        Some(Kind::InsideLead) => match after_when(&i.heights.opening, i.blocks) {
            Some(a) => format!(": they open to your heirs {a}."),
            None => ".".to_owned(),
        },
        Some(Kind::TakesDeposits | Kind::Later) => match i.ack {
            AckKind::None => END_LATER.to_owned(),
            AckKind::Same => match i.heights.h {
                Some(h) => format!(
                    ": they open to your heirs no sooner than they do now, at {}.",
                    when_h(h, i.blocks, i.mediantime)
                ),
                None => ".".to_owned(),
            },
            AckKind::Sooner { all: true } => END_SOONER.to_owned(),
            AckKind::Sooner { all: false } => match i.heights.h {
                Some(h) => format!(
                    ": some of them open to your heirs sooner than they do now, at {}.",
                    when_h(h, i.blocks, i.mediantime)
                ),
                None => ".".to_owned(),
            },
            _ => ".".to_owned(),
        },
    };
    format!("{first}{ending}")
}

/// What step 1 is drawn from, taken from the latest read with amounts.
pub(crate) struct MoveFacts {
    pub v_label: String,
    pub v_descriptor: String,
    pub m_label: String,
    /// V's counted outputs, both chains.
    pub v_coins: Vec<Coin>,
    /// Each counted output's (txid, vout), parallel to `v_coins`.
    pub v_outpoints: Vec<Option<(String, u64)>>,
    pub m_coins: Vec<Coin>,
    pub blocks: u64,
    pub mediantime: u64,
    pub d: FirstEpoch,
    pub o: FirstEpoch,
    /// Whether another variant of wallet (k, e) holds counted outputs.
    pub other_variant_coins: bool,
    /// V's receive and change descriptors.
    pub from: Vec<String>,
}

pub(crate) fn move_facts(
    balance: &BalanceModel,
    restore: &RestoreModel,
    node: &Node,
    k: usize,
    e: u64,
    slot: u64,
) -> Option<MoveFacts> {
    let c = balance.latest_counted(restore, node)?;
    let kept = restore.kept(node)?;
    let m_desc = wallet_descriptor(&kept.descriptors, k, e)?;
    let (labels, of) = crate::balance::read::members(&kept.descriptors);
    let at = places(&kept.descriptors, k, e);
    let vi = at.iter().find(|(_, s)| *s == slot && slot >= 1)?.0;
    let mi = at.iter().find(|(_, s)| *s == 0)?.0;
    let v_label = labels.get(vi)?.clone();
    let v_desc = kept
        .descriptors
        .iter()
        .find(|w| !w.change && w.label == v_label)?;
    Some(MoveFacts {
        v_label,
        v_descriptor: v_desc.descriptor.clone(),
        m_label: m_desc.label.clone(),
        v_coins: c.coins.get(vi)?.clone(),
        v_outpoints: c.coin_outpoints.get(vi).cloned().unwrap_or_default(),
        m_coins: c.coins.get(mi)?.clone(),
        blocks: c.epochs.blocks,
        mediantime: c.epochs.mediantime,
        d: c.epochs.d.get(k)?.clone(),
        o: c.epochs.o.get(k)?.clone(),
        other_variant_coins: at
            .iter()
            .any(|(i, s)| *s >= 1 && *s != slot && c.coins.get(*i).is_some_and(|x| !x.is_empty())),
        from: kept
            .descriptors
            .iter()
            .filter(|w| of.get(&w.descriptor) == Some(&vi))
            .map(|w| w.descriptor.clone())
            .collect(),
    })
}

/// The slots (1 or more) of wallet (k, e)'s variants that hold counted outputs, ascending (the Refresh lead names
/// their coins as not part of it, H3).
pub(crate) fn variant_slots_with_coins(
    balance: &BalanceModel,
    restore: &RestoreModel,
    node: &Node,
    k: usize,
    e: u64,
) -> Vec<u64> {
    let (Some(c), Some(kept)) = (balance.latest_counted(restore, node), restore.kept(node)) else {
        return Vec::new();
    };
    let mut slots: Vec<u64> = places(&kept.descriptors, k, e)
        .into_iter()
        .filter(|(i, s)| *s >= 1 && c.coins.get(*i).is_some_and(|x| !x.is_empty()))
        .map(|(_, s)| s)
        .collect();
    slots.sort_unstable();
    slots
}

/// What the move-in's acknowledgement block asks (VM-6 item 8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MoveBlock {
    pub heading: String,
    pub body: Vec<String>,
    /// The typed sentence is asked (T-VM-40, T-AC-22).
    pub sentence: bool,
    /// The tick box's label (T-VM-43 or T-VM-55), when one is asked.
    pub tick: Option<String>,
}

/// What the block is drawn from.
pub(crate) struct BlockIn<'a> {
    pub ack: &'a AckKind,
    pub e: u64,
    pub slot: u64,
    pub m_reading: Option<&'a Reading>,
    pub heights: &'a Heights,
    pub blocks: u64,
    pub mediantime: u64,
}

/// T-VM-43 / T-VM-55: the tick box's label by the moved coins' opening.
fn tick_label(o: &Opening, blocks: u64) -> String {
    let block = |h: u64| format::block(i64::try_from(h).unwrap_or(i64::MAX));
    match o {
        Opening::K1 { h } => match days_to_date(i64::try_from(*h).unwrap_or(i64::MAX), blocks) {
            Some(d) => format!(
                "I know my heir can spend this from {}, {d} from now.",
                block(*h)
            ),
            None => format!("I know my heir can spend this from {}.", block(*h)),
        },
        Opening::K2 { h, date } => format!(
            "I know my heir can spend this from {} or {date}, whichever comes first.",
            block(*h)
        ),
        Opening::K3 { date } => format!("I know my heir can spend this from {date}."),
        Opening::K4 => CANNOT_TELL_TICK.to_owned(),
    }
}

/// T-VM-45's `<OPENS>`.
fn opens_text(i: &BlockIn<'_>) -> Option<String> {
    let (hv, hy) = (i.heights.hv?, i.heights.hy?);
    let w = |h| when_h(h, i.blocks, i.mediantime);
    Some(if hv == hy {
        format!("these coins open to your heirs at {}", w(hv))
    } else {
        format!(
            "your oldest coin opens to your heirs at {} and your newest at {}",
            w(hv),
            w(hy)
        )
    })
}

/// The block of VM-6 item 8, or none.
pub(crate) fn move_block(i: &BlockIn<'_>) -> Option<MoveBlock> {
    let e_title = epoch_title(i.e);
    let vs = vshort(i.slot);
    let hs = i.heights;
    let after = after_when(&hs.opening, i.blocks);
    let tick = tick_label(&hs.opening, i.blocks);
    let w = |h: u64| when_h(h, i.blocks, i.mediantime);
    let block = |h: i64| format::block(h);
    let dates = i.m_reading.map(|r| crate::wallet::label::classes(r).dates);
    let hv_above = |floor: u64| hs.hv.filter(|hv| *hv > floor);
    if hs.opening == Opening::K4
        && !matches!(i.ack, AckKind::None | AckKind::Open | AckKind::ReviewLocks)
    {
        return Some(MoveBlock {
            heading: CANNOT_TELL_HEAD.replace("<E>", &e_title),
            body: vec![CANNOT_TELL_BODY.to_owned()],
            sentence: *i.ack != AckKind::InsideLead,
            tick: Some(CANNOT_TELL_TICK.to_owned()),
        });
    }
    match i.ack {
        AckKind::None | AckKind::Same => None,
        AckKind::ReviewLocks => Some(MoveBlock {
            heading: format!("Review the spending conditions for {e_title}"),
            body: vec![after.map_or_else(
                || {
                    i.m_reading
                        .map_or_else(|| CANNOT_TELL_AFTER.to_owned(), |r| r.spending_conditions())
                },
                |when| format!("The moved coins open to your heirs {when}."),
            )],
            sentence: false,
            tick: Some("I have reviewed when my heirs can spend the moved coins.".to_owned()),
        }),
        AckKind::Open => {
            let bracket = hv_above(i.blocks)
                .map(|hv| format!(", while in {vs} they open at {}", w(hv)))
                .unwrap_or_default();
            let when = match &dates {
                Some(crate::wallet::label::Dates::Epoch(h)) => Some(format!("at {}", block(*h))),
                Some(crate::wallet::label::Dates::Calendar(d)) => Some(format!("on {d}")),
                Some(crate::wallet::label::Dates::Both(h, d)) => {
                    Some(if u64::try_from(*h).is_ok_and(|h| h <= i.blocks) {
                        format!("at {} or on {d}, whichever came first", block(*h))
                    } else {
                        format!("on {d}")
                    })
                }
                _ => None,
            };
            let body = match when {
                Some(wh) => format!(
                    "{e_title} opened to your heirs {wh}. Moved into this wallet, these coins are under that date: your heirs can spend them as soon as the move confirms{bracket}."
                ),
                None => format!(
                    "Moved into this wallet, your heirs can spend these coins as soon as the move confirms{bracket}."
                ),
            };
            Some(MoveBlock {
                heading: format!(
                    "{e_title} has opened to your heirs: they can spend these coins as soon as this move confirms"
                ),
                body: vec![body],
                sentence: true,
                tick: None,
            })
        }
        AckKind::InsideLead => {
            let after = after?;
            let es = match &dates {
                Some(crate::wallet::label::Dates::Epoch(h)) => {
                    days_to_date(*h, i.blocks).map(|d| {
                        format!(
                            "{e_title} opens to your heirs at {}, {d} from now, whatever the wait.",
                            when_h(u64::try_from(*h).unwrap_or(0), i.blocks, i.mediantime)
                        )
                    })
                }
                Some(crate::wallet::label::Dates::Calendar(d)) => Some(format!(
                    "{e_title} opens to your heirs on {d}, whatever the wait."
                )),
                Some(crate::wallet::label::Dates::Both(h, d)) => Some(format!(
                    "{e_title} opens to your heirs at {} or on {d}, whichever comes first, whatever the wait.",
                    when_h(u64::try_from(*h).unwrap_or(0), i.blocks, i.mediantime)
                )),
                _ => None,
            };
            let bracket = match (hs.hv, hs.h) {
                (Some(hv), Some(h)) if hv > h => {
                    format!(", sooner than in {vs}, at {}", w(hv))
                }
                _ => String::new(),
            };
            let tail =
                format!("Moved into this wallet, these coins open to your heirs {after}{bracket}.");
            Some(MoveBlock {
                heading: format!(
                    "These coins open to your heirs {after}, once moved into {e_title}"
                ),
                body: vec![match es {
                    Some(es) => format!("{es} {tail}"),
                    None => tail,
                }],
                sentence: false,
                tick: Some(tick),
            })
        }
        AckKind::Sooner { .. } => {
            let h = hs.h?;
            let hd = block(i64::try_from(h).unwrap_or(i64::MAX));
            let days = days_to_date(i64::try_from(h).unwrap_or(i64::MAX), i.blocks)
                .map(|d| format!(", {d} from now"))
                .unwrap_or_default();
            Some(MoveBlock {
                heading: format!(
                    "These coins open to your heirs sooner once moved into {e_title}: from {hd}{days}"
                ),
                body: vec![format!(
                    "In {vs} {}. Moved into this wallet, they all open to your heirs at {}, so some or all of them open sooner than they do now.",
                    opens_text(i)?,
                    w(h)
                )],
                sentence: true,
                tick: Some(tick),
            })
        }
        AckKind::Unknown => {
            let after = after?;
            let body = if hs.hv.is_none() || hs.hy.is_none() {
                format!(
                    "Refugium cannot tell when the coins in {vs} open to your heirs, so it cannot tell whether this move opens them sooner. Moved into this wallet, these coins open to your heirs {after}."
                )
            } else {
                format!(
                    "Refugium cannot turn {e_title}'s date into a block height, so it cannot tell whether this move opens these coins sooner. In {vs} {}. Moved into this wallet, these coins open to your heirs {after}.",
                    opens_text(i)?
                )
            };
            Some(MoveBlock {
                heading: format!(
                    "Moved into {e_title}, these coins open to your heirs {after}, which may be sooner than they do now"
                ),
                body: vec![body],
                sentence: true,
                tick: Some(tick),
            })
        }
        AckKind::CannotTell => Some(MoveBlock {
            heading: CANNOT_TELL_HEAD.replace("<E>", &e_title),
            body: vec![CANNOT_TELL_BODY.to_owned()],
            sentence: true,
            tick: Some(CANNOT_TELL_TICK.to_owned()),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// rw#238 s1 I-2: `Kind::Open` is mr's exact verdict (the lock time is under the tip's median
    /// time past), so on the lock's own UTC day the wallet must not downgrade it to a review.
    #[test]
    fn ack_kind_counts_the_locks_own_day_as_reached() {
        let label = "member (0, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 from 2026-12-04; shape 0 (id 01020304)";
        let i = AckInput {
            kind: Some(Kind::Open),
            m_label: label,
            v_label: label,
            blocks: 300_000,
            mediantime: 1_796_385_600, // 2026-12-04 12:00 UTC
            coins: &[],
        };
        assert_eq!(ack_kind(&i), AckKind::Open);
        let day_before = AckInput {
            mediantime: 1_796_385_600 - 86_400,
            ..i
        };
        assert_eq!(ack_kind(&day_before), AckKind::ReviewLocks);
    }
}
