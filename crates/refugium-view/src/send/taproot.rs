//! Taproot leaf eligibility at the exact locktime and sequence of a payment.

use miniscript::{MiniscriptKey, policy::Semantic};

/// A signer may supply any key here. Neither calendar time nor possession
/// of a hash preimage is implied by choosing a height or a block wait.
pub(super) fn open<K: MiniscriptKey>(policy: &Semantic<K>, height: u32, wait: u32) -> bool {
    match policy {
        Semantic::Trivial | Semantic::Key(_) => true,
        Semantic::After(lock) => lock.is_block_height() && lock.to_consensus_u32() <= height,
        Semantic::Older(lock) => {
            let n = lock.to_consensus_u32();
            (1..=0xffff).contains(&n) && n <= wait
        }
        Semantic::Thresh(t) => t.iter().filter(|part| open(part, height, wait)).count() >= t.k(),
        _ => false,
    }
}
