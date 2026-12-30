//! SP-11's acknowledgement block of Refresh the wait (T-AC-17 to T-AC-28, T-AC-35 to T-AC-42):
//! the texts of an open epoch (a typed sentence) and of an epoch inside the lead (one tick box),
//! by the wallet's dates. Pure; Move forward never has one.

use crate::balance::FirstEpoch;
use crate::dashboard::format::{self, Dating, Tip, epoch_title};
use crate::epoch::Kind;
use crate::send::fallback::Ack;
use crate::wallet::label::{Dates, Floor, classes, days_to_date, read_label};

/// The block's texts and what it asks the holder to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockText {
    /// T-AC-17, T-AC-26, T-AC-36 or T-AC-40; none when the label has no date to name.
    pub heading: Option<String>,
    /// T-AC-18, T-AC-35, T-AC-39, T-AC-27, T-AC-37 or T-AC-41; none with no date to name.
    pub body: Option<String>,
    /// T-AC-19, when d(k) is an epoch (Move forward has a target).
    pub move_hint: Option<String>,
    /// T-AC-20, with it.
    pub move_button: Option<String>,
    /// The typed sentence, or the tick box (T-AC-28, T-AC-38, T-AC-42).
    pub ack: Ack,
}

/// The block of Refresh the wait on wallet (k, `e`) of refuge `refuge` with receive `label`, for
/// `kind` at the tip (`blocks`, `mediantime`) with `d` = d(k); `None` when the epoch takes deposits
/// (or is later), when its kind cannot be told, or for a calendar floor still
/// ahead with no other heir's own block or date.
pub fn block_text(
    kind: Option<Kind>,
    e: u64,
    label: &str,
    d: &FirstEpoch,
    blocks: u64,
    mediantime: u64,
) -> Option<BlockText> {
    let open = match kind? {
        Kind::Open => true,
        Kind::InsideLead => false,
        Kind::TakesDeposits | Kind::Later => return None,
    };
    let r = read_label(label)?;
    let e_title = epoch_title(e);
    let tip = Tip {
        height: i64::try_from(blocks).unwrap_or(i64::MAX),
        time: i64::try_from(mediantime).unwrap_or(i64::MAX),
    };
    let when = |h: i64| format::when(h, Dating::Live(tip));
    let block = format::block;
    let dates = classes(&r).dates;
    // Another heir's own block or date, with no wait, opens these coins whatever the floor holds.
    if matches!(&r.floor, Floor::Calendar(_)) && !open && dates == Dates::None {
        return None;
    }
    // A block or date that comes after another heir's wait is not the refreshed coins' first opening.
    if !r.independent_path_open(blocks, mediantime)
        && (open || dates == Dates::None || r.wait_ends_first(blocks, mediantime))
    {
        return Some(BlockText {
            heading: Some(refugium_words::variants::review_the_spending_conditions_for(&e_title)),
            body: Some(if open && dates == Dates::None && r.is_wait {
                format!(
                    "{} {}",
                    r.spending_conditions(),
                    refugium_words::variants::REFRESH_UNCONFIRMED
                )
            } else {
                r.spending_conditions()
            }),
            move_hint: None,
            move_button: None,
            ack: Ack::Tick(refugium_words::variants::I_HAVE_REVIEWED_WHEN_MY_HEIRS.to_owned()),
        });
    }
    let wait = r.wait_words.clone().unwrap_or_default();
    let (heading, body, ack) = if open {
        let body = match &dates {
            Dates::Epoch(h) => Some(refugium_words::variants::opened_to_your_heirs_at_a(
                block(*h),
                &e_title,
            )),
            Dates::Calendar(date) => Some(refugium_words::variants::opened_to_your_heirs_on_a(
                &e_title, date,
            )),
            Dates::Both(h, date) => Some(if u64::try_from(*h).is_ok_and(|h| h <= blocks) {
                refugium_words::variants::opened_to_your_heirs_at_or(block(*h), &e_title, date)
            } else {
                refugium_words::variants::opened_to_your_heirs_on_a_2(&e_title, date)
            }),
            Dates::None => None,
        };
        (
            Some(refugium_words::variants::YOUR_HEIRS_CAN_SPEND_THESE_COINS.to_owned()),
            body,
            Ack::Sentence,
        )
    } else {
        match &dates {
            Dates::Epoch(h) => match days_to_date(*h, blocks) {
                Some(days) => (
                    Some(refugium_words::variants::opens_to_your_heirs_at_before(
                        when(*h),
                        &e_title,
                    )),
                    Some(refugium_words::variants::opens_to_your_heirs_at_from(
                        when(*h),
                        block(*h),
                        &e_title,
                        &days,
                        &wait,
                    )),
                    Ack::Tick(refugium_words::variants::i_know_my_heir_can_spend(
                        block(*h),
                        &days,
                    )),
                ),
                None => (None, None, Ack::Sentence),
            },
            Dates::Calendar(date) => (
                Some(refugium_words::variants::opens_to_your_heirs_on_before(
                    &e_title, date,
                )),
                Some(refugium_words::variants::opens_to_your_heirs_on_whatever(
                    &e_title, date, &wait,
                )),
                Ack::Tick(refugium_words::variants::i_know_my_heir_can_spend_2(date)),
            ),
            Dates::Both(h, date) => (
                Some(refugium_words::variants::opens_to_your_heirs_at_or(
                    when(*h),
                    &e_title,
                    date,
                )),
                Some(refugium_words::variants::opens_to_your_heirs_at_or_2(
                    when(*h),
                    &e_title,
                    date,
                    &wait,
                )),
                Ack::Tick(refugium_words::variants::i_know_my_heir_can_spend_3(
                    block(*h),
                    date,
                )),
            ),
            Dates::None => (None, None, Ack::Sentence),
        }
    };
    let (move_hint, move_button) = match d {
        FirstEpoch::Epoch(x) => {
            let d_title = epoch_title(*x);
            (
                Some(refugium_words::variants::to_keep_these_coins_closed_to(
                    &d_title,
                )),
                Some(refugium_words::variants::move_forward_to_instead(&d_title)),
            )
        }
        _ => (None, None),
    };
    Some(BlockText {
        heading,
        body,
        move_hint,
        move_button,
        ack,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// rw#238 s1 I-2: on the lock's own UTC day the Refresh block keeps mr's `Kind::Open` verdict
    /// (typed sentence), not the soft review tick.
    #[test]
    fn block_text_counts_the_locks_own_day_as_reached() {
        let label = "member (0, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 from 2026-12-04; shape 0 (id 01020304)";
        let b = block_text(
            Some(Kind::Open),
            2,
            label,
            &FirstEpoch::Epoch(5),
            300_000,
            1_796_385_600, // 2026-12-04 12:00 UTC
        )
        .expect("a block");
        assert_eq!(b.ack, Ack::Sentence);
        let before = block_text(
            Some(Kind::Open),
            2,
            label,
            &FirstEpoch::Epoch(5),
            300_000,
            1_796_385_600 - 86_400,
        )
        .expect("a block");
        assert!(matches!(before.ack, Ack::Tick(_)), "{:?}", before.ack);
    }
}
