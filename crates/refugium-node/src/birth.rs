//! MOH R4 (RW-7): H(t), the highest block whose median time is before `t`,
//! found by binary search with Core `getblockhash` and `getblockheader`.
use crate::core::{Core, Failure};
use serde_json::{Value, json};

/// H(t) over a median-time reader: the highest height in `0..=tip` whose
/// median time is before `t` (a tie at `t` is not before it); 0 when not even
/// block 0's is. A block's median time never falls below its parent's, so the
/// blocks before `t` are a prefix of the chain.
pub fn h_of_t(
    median: &mut dyn FnMut(u64) -> Result<u64, Failure>,
    tip: u64,
    t: u64,
) -> Result<u64, Failure> {
    if median(0)? >= t {
        return Ok(0);
    }
    let (mut lo, mut hi) = (0, tip);
    while lo < hi {
        let mid = lo + (hi - lo).div_ceil(2);
        if median(mid)? < t {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    Ok(lo)
}

/// The median time of the block at `height`, from `getblockhash` then `getblockheader`.
pub fn median_time_at(core: &mut dyn Core, height: u64) -> Result<u64, Failure> {
    let unreadable = || Failure::Rpc {
        code: -32700,
        message: "unreadable block reply".into(),
    };
    let read = |raw: Box<serde_json::value::RawValue>| {
        serde_json::from_str::<Value>(raw.get()).map_err(|_| unreadable())
    };
    let hash = read(core.getblockhash(vec![json!(height)])?)?;
    let header = read(core.getblockheader(vec![hash])?)?;
    header
        .get("mediantime")
        .and_then(Value::as_u64)
        .ok_or_else(unreadable)
}
