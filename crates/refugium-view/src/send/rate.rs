//! The fee rate a built PSBT really pays (architect send-actual-fee-rate, Brian 2026-11-20:
//! "show actual fee rate too", show only): the fee divided by the virtual size of the
//! transaction signed by its cheapest path that spends at any time. Core sizes a fund for the
//! largest satisfaction, so the paid rate can differ from the typed one. `analyzepsbt` is not
//! used: it also sizes timelocked paths.

use std::str::FromStr;

use miniscript::plan::Assets;
use miniscript::{DefiniteDescriptorKey, Descriptor};

use super::texts::FeeRateShown;

/// The length of a Bitcoin compact-size integer for `n`.
fn varint(n: usize) -> u64 {
    match n {
        0..=252 => 1,
        253..=0xffff => 3,
        _ => 5,
    }
}

/// The witness weight one input adds, signed by its cheapest any-time path: the plan's stack
/// (72-byte signatures, the stack's item count included) plus the witness script's length prefix
/// and bytes. `None` when `desc` does not parse, has no witness script, or no path spends at
/// any time with its keys.
pub(crate) fn input_weight(desc: &str) -> Option<u64> {
    let d = Descriptor::<DefiniteDescriptorKey>::from_str(desc).ok()?;
    let ws = d.explicit_script().ok()?;
    let keys: Vec<_> = d
        .iter_pk()
        .map(DefiniteDescriptorKey::into_descriptor_public_key)
        .collect();
    let plan = d.into_plan(&Assets::new().add(keys)).ok()?;
    let ws_len = ws.len();
    let stack = u64::try_from(plan.witness_size()).ok()?;
    stack
        .checked_add(varint(ws_len))?
        .checked_add(u64::try_from(ws_len).ok()?)
}

/// The virtual size of the signed transaction: `tx_weight` (the unsigned weight) + 2 (marker and
/// flag) + every input's witness, divided by 4 and rounded up. `None` when an input has no
/// readable `desc` or no any-time path.
pub(crate) fn vsize(tx_weight: u64, descs: &[Option<&str>]) -> Option<u64> {
    let mut weight = tx_weight.checked_add(2)?;
    for d in descs {
        weight = weight.checked_add(input_weight((*d)?)?)?;
    }
    Some(weight.div_ceil(4)).filter(|v| *v > 0)
}

/// The rate in thousandths of a sat/vB, rounded down.
pub(crate) fn rate_milli(fee_sats: u64, vsize: u64) -> Option<u64> {
    let r = u128::from(fee_sats).checked_mul(1000)? / u128::from(vsize.max(1));
    u64::try_from(r).ok()
}

/// What the fee line shows: the range when the label has two or more any-time parts and the
/// rate is above the typed one (which part signs decides the paid rate; no path pays less than
/// typed), one value otherwise.
pub(crate) fn shown(
    fee_sats: u64,
    vsize: Option<u64>,
    typed: u64,
    any_time_parts: usize,
) -> Option<FeeRateShown> {
    let rate = rate_milli(fee_sats, vsize?)?;
    Some(if any_time_parts >= 2 && rate > typed {
        FeeRateShown::Range { typed, paid: rate }
    } else {
        FeeRateShown::One(rate)
    })
}
