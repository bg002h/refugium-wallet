//! The epoch rule of the screens plan (SP-2): the deposit epoch d(k), the first unopened epoch
//! o(k), the kind of each epoch and the values a Recheck balance read holds. Pure: the kinds are
//! decided from o and d only, the GUI never compares heights itself.

use crate::balance::FirstEpoch;

/// The lead L in days (SP-2: the UI spec's default lead, no editor in v1).
pub const LEAD_DAYS: u32 = 180;

/// What an epoch is (SP-2 "Each epoch's kind").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// e below o(k): a deadline the tip has passed.
    Open,
    /// o(k) at most e, e below d(k).
    InsideLead,
    /// e is d(k).
    TakesDeposits,
    /// e above d(k).
    Later,
}

/// The kind of epoch `e` from refuge k's `d` and `o`; `None` when `d` is refused (the kind
/// cannot be told).
pub fn kind_of(e: u64, d: &FirstEpoch, o: &FirstEpoch) -> Option<Kind> {
    let before = |at: &FirstEpoch| matches!(at, FirstEpoch::Epoch(x) if e < *x);
    let open = !matches!(o, FirstEpoch::Epoch(_)) || before(o);
    match d {
        FirstEpoch::Refused(_) => None,
        _ if open => Some(Kind::Open),
        FirstEpoch::None => Some(Kind::InsideLead),
        FirstEpoch::Epoch(x) if e < *x => Some(Kind::InsideLead),
        FirstEpoch::Epoch(x) if e == *x => Some(Kind::TakesDeposits),
        FirstEpoch::Epoch(_) => Some(Kind::Later),
    }
}

/// The values and tip of one Recheck balance read (SP-7): per refuge, in shape order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EpochValues {
    /// The read's `getblockchaininfo` `blocks`.
    pub blocks: u64,
    /// The read's `mediantime`.
    pub mediantime: u64,
    /// d(k), the first receivable epoch at the lead.
    pub d: Vec<FirstEpoch>,
    /// o(k), the first unopened epoch (`min_lead` 0).
    pub o: Vec<FirstEpoch>,
    /// The last epoch mr hands out of refuge k (`mr_codec::guard::e_hi` at the tip less 180 days,
    /// the range `beyond_horizon_verdict` allows); `None` for no limit or a card that cannot be read
    /// (W-E6).
    pub limit: Vec<Option<u64>>,
    /// Per refuge, the time deadline function's anchor and delta (mr `Evaluator::anchor(Time)`,
    /// the header's `delta_seconds`; mr spec §5 `D_k(e) = A_k + e·Δ_k`); `None` with no time axis
    /// or a card that cannot be read.
    pub time_axis: Vec<Option<(i64, i64)>>,
}

impl EpochValues {
    /// The kind of wallet (k, e); `None` when d(k) is refused or k is unknown.
    pub fn kind(&self, k: usize, e: u64) -> Option<Kind> {
        kind_of(e, self.d.get(k)?, self.o.get(k)?)
    }

    /// Whether wallet (k, e)'s calendar date is passed (SP-2 Unordered locks): refuge k's time
    /// deadline D_time(e), slot 0's earliest time lock (mr spec §5), is below the read's
    /// `mediantime`, as mr's o(k) and Core (BIP 113) count it. True with no time axis (no label of
    /// such a card has a calendar date, and the kind decides); false when D_time(e) overflows.
    pub fn date_passed(&self, k: usize, e: u64) -> bool {
        let Some(Some((a, d))) = self.time_axis.get(k) else {
            return true;
        };
        let mtp = i64::try_from(self.mediantime).unwrap_or(i64::MAX);
        i64::try_from(e)
            .ok()
            .and_then(|e| e.checked_mul(*d))
            .and_then(|x| x.checked_add(*a))
            .is_some_and(|t| t < mtp)
    }
}
