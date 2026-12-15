//! MOH R4 (RW-7): H(t), the highest block whose median time is before `t`,
//! found by binary search with Core `getblockhash` and `getblockheader`.
use crate::core::{Core, Failure};

/// H(t) over a median-time reader: the highest height in `0..=tip` whose
/// median time is before `t`; 0 when not even block 0's is.
pub fn h_of_t(
    median: &mut dyn FnMut(u64) -> Result<u64, Failure>,
    tip: u64,
    t: u64,
) -> Result<u64, Failure> {
    let _ = (median, tip, t);
    todo!("W8 GREEN")
}

/// The median time of the block at `height`, from `getblockhash` then `getblockheader`.
pub fn median_time_at(core: &mut dyn Core, height: u64) -> Result<u64, Failure> {
    let _ = (core, height);
    todo!("W8 GREEN")
}
