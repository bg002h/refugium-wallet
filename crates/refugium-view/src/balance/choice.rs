//! Which watched wallets may receive. The suggested wallet is only a default.
use super::{FirstEpoch, title};
use crate::epoch::{EpochValues, Kind, kind_of};
use mr_codec::api::WatchDescriptor;

/// The same slot-zero receive labels as wallet_descriptor, in epoch order.
/// Iterate the export once, including sparse exports, never a range up to a label value.
pub fn choosable(descs: &[WatchDescriptor], v: &EpochValues, k: usize) -> Vec<u64> {
    if matches!(v.d.get(k), None | Some(FirstEpoch::Refused(_))) {
        return Vec::new();
    }
    let limit = v.limit.get(k).copied().flatten();
    let mut listed: Vec<_> = descs
        .iter()
        .filter(|w| !w.change && title::shape_of(&w.label) == Some(k))
        .filter_map(|w| match title::member_of(&w.label) {
            Some((e, 0)) if limit.is_none_or(|last| e <= last) => Some(e),
            _ => None,
        })
        .collect();
    listed.sort_unstable();
    listed.dedup();
    listed
}

/// The holder must explicitly accept a near or passed deadline.
pub fn needs_tick(kind: Kind) -> bool {
    matches!(kind, Kind::Open | Kind::InsideLead)
}

/// A deposit answer already settles the kind at and above it, even if the zero-lead call failed.
pub fn receive_kind(e: u64, d: &FirstEpoch, o: &FirstEpoch) -> Option<Kind> {
    match d {
        FirstEpoch::Epoch(x) if e == *x => Some(Kind::TakesDeposits),
        FirstEpoch::Epoch(x) if e > *x => Some(Kind::Later),
        _ => kind_of(e, d, o),
    }
}

/// Never suggest a wallet missing from the choices.
pub fn suggested(listed: &[u64], d: &FirstEpoch) -> Option<u64> {
    match d {
        FirstEpoch::Epoch(x) if listed.contains(x) => Some(*x),
        _ => None,
    }
}
