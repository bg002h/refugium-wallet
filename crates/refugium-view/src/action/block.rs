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
/// (or is later), when its kind cannot be told, or for a calendar floor still ahead.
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
    if matches!(&r.floor, Floor::Calendar(_)) && !open {
        return None;
    }
    let dates = classes(&r).dates;
    if !r.independent_path_open(blocks, mediantime) && (open || dates == Dates::None) {
        return Some(BlockText {
            heading: Some(format!("Review the spending conditions for {e_title}")),
            body: Some(r.spending_conditions()),
            move_hint: None,
            move_button: None,
            ack: Ack::Tick(
                "I have reviewed when my heirs can spend the refreshed coins.".to_owned(),
            ),
        });
    }
    let wait = r.wait_words.clone().unwrap_or_default();
    let (heading, body, ack) = if open {
        let body = match &dates {
            Dates::Epoch(h) => Some(format!(
                "{e_title} opened to your heirs at {}. A refresh keeps the coins in {e_title}: it starts each coin's wait again, but your heirs can still spend them at once, before and after the refresh confirms.",
                block(*h)
            )),
            Dates::Calendar(date) => Some(format!(
                "{e_title} opened to your heirs on {date}. A refresh keeps the coins in {e_title}: it starts each coin's wait again, but your heirs can still spend them at once, before and after the refresh confirms."
            )),
            Dates::Both(h, date) => Some(if u64::try_from(*h).is_ok_and(|h| h <= blocks) {
                format!(
                    "{e_title} opened to your heirs at {} or on {date}, whichever came first. A refresh keeps the coins in {e_title}: it starts each coin's wait again, but your heirs can still spend them at once, before and after the refresh confirms.",
                    block(*h)
                )
            } else {
                format!(
                    "{e_title} opened to your heirs on {date}. A refresh keeps the coins in {e_title}: it starts each coin's wait again, but your heirs can still spend them at once, before and after the refresh confirms."
                )
            }),
            Dates::None => None,
        };
        (
            Some(
                "Your heirs can spend these coins now, and this refresh does not change that"
                    .to_owned(),
            ),
            body,
            Ack::Sentence,
        )
    } else {
        match &dates {
            Dates::Epoch(h) => match days_to_date(*h, blocks) {
                Some(days) => (
                    Some(format!(
                        "{e_title} opens to your heirs at {}, before this new wait ends",
                        when(*h)
                    )),
                    Some(format!(
                        "{e_title} opens to your heirs at {}, {days} from now, whatever the wait. A refresh starts each coin's wait of {wait} again, but from {} your heirs can spend these coins, before that wait ends.",
                        when(*h),
                        block(*h)
                    )),
                    Ack::Tick(format!(
                        "I know my heir can spend this from {}, {days} from now.",
                        block(*h)
                    )),
                ),
                None => (None, None, Ack::Sentence),
            },
            Dates::Calendar(date) => (
                Some(format!(
                    "{e_title} opens to your heirs on {date}, before this new wait ends"
                )),
                Some(format!(
                    "{e_title} opens to your heirs on {date}, whatever the wait. A refresh starts each coin's wait of {wait} again, but from that date your heirs can spend these coins, before that wait ends."
                )),
                Ack::Tick(format!("I know my heir can spend this from {date}.")),
            ),
            Dates::Both(h, date) => (
                Some(format!(
                    "{e_title} opens to your heirs at {} or on {date}, whichever comes first, before this new wait ends",
                    when(*h)
                )),
                Some(format!(
                    "{e_title} opens to your heirs at {} or on {date}, whichever comes first, whatever the wait. A refresh starts each coin's wait of {wait} again, but from then your heirs can spend these coins, before that wait ends.",
                    when(*h)
                )),
                Ack::Tick(format!(
                    "I know my heir can spend this from {} or {date}, whichever comes first.",
                    block(*h)
                )),
            ),
            Dates::None => (None, None, Ack::Sentence),
        }
    };
    let (move_hint, move_button) = match d {
        FirstEpoch::Epoch(x) => {
            let d_title = epoch_title(*x);
            (
                Some(format!(
                    "To keep these coins closed to your heirs for a full wait, move them forward to {d_title}, the epoch that takes deposits now."
                )),
                Some(format!("Move forward to {d_title} instead")),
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
