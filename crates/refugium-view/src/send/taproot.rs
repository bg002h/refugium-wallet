//! Taproot leaf eligibility at the exact locktime and sequence of a payment.

use super::build::Unspent;
use crate::balance::{
    AddressApi,
    title::{member_of, shape_of},
};
use miniscript::bitcoin::{
    Psbt, Script, ScriptBuf,
    key::UntweakedPublicKey,
    psbt::Input,
    taproot::{ControlBlock, LeafVersion, TapNodeHash},
};
use miniscript::{
    DefiniteDescriptorKey, Descriptor, MiniscriptKey,
    policy::{Liftable, Semantic},
};
use mr_codec::{
    api::{Network, WatchDescriptor},
    paths::LockKind,
};
use std::collections::BTreeMap;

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

/// A payment may use any open path. Fund for the heaviest, show the rate
/// for the lightest, and allow no open leaves only for a real key path.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Weights {
    pub(crate) largest: u64,
    smallest: u64,
    key_path: bool,
}

pub(crate) fn weights(
    api: &dyn AddressApi,
    card: &[String],
    descs: &[WatchDescriptor],
    from: &[String],
    network: Network,
    h: u32,
    w: u32,
) -> Result<Option<Weights>, String> {
    if !from.iter().any(|s| s.starts_with("tr(")) {
        return Ok(None);
    }
    if !from.iter().all(|s| s.starts_with("tr(")) {
        return Err(String::new());
    }
    let mut source = descs
        .iter()
        .filter(|d| !d.change && from.contains(&d.descriptor));
    let label = &source.next().ok_or_else(String::new)?.label;
    if source.next().is_some() {
        return Err(String::new());
    }
    let shape = shape_of(label).ok_or_else(String::new)?;
    let (epoch, slot) = member_of(label).ok_or_else(String::new)?;
    let paths = api.input_weights(card.to_vec(), shape, epoch, slot, network)?;
    let mut sizes: Option<Weights> = None;
    for p in paths {
        if !p.path.locks.iter().all(|l| match l.kind {
            LockKind::Height => (0..=i64::from(h)).contains(&l.value),
            LockKind::Blocks => (1..=i64::from(w)).contains(&l.value),
            LockKind::Seconds | LockKind::Time => false,
        }) {
            continue;
        }
        let n = p.weight_wu;
        if n <= 164 {
            return Err(String::new());
        }
        let size = sizes.get_or_insert(Weights {
            largest: n,
            smallest: n,
            key_path: false,
        });
        size.largest = size.largest.max(n);
        size.smallest = size.smallest.min(n);
        size.key_path |= p.path.key_path;
    }
    sizes.map(Some).ok_or_else(String::new)
}

type Leaves = BTreeMap<ControlBlock, (ScriptBuf, LeafVersion)>;
/// A coin's internal key and merkle root (none for a key alone).
type Root = (UntweakedPublicKey, Option<TapNodeHash>);

/// Bind each leaf to this coin, including the control block. Core's order
/// need not match the card's. Never infer membership from a leaf index.
fn leaves(desc: Option<&str>, spk: &Script, h: u32, w: u32) -> Option<(Leaves, Leaves, Root)> {
    let d = desc?.parse::<Descriptor<DefiniteDescriptorKey>>().ok()?;
    let Descriptor::Tr(tr) = &d else { return None };
    if d.script_pubkey().as_script() != spk {
        return None;
    }
    let mut allowed = Leaves::new();
    let mut closed = Leaves::new();
    let info = tr.spend_info();
    for leaf in info.leaves() {
        let set = if open(&leaf.miniscript().lift().ok()?, h, w) {
            &mut allowed
        } else {
            &mut closed
        };
        set.insert(
            leaf.control_block().clone(),
            (leaf.script().to_owned(), leaf.leaf_version()),
        );
    }
    Some((allowed, closed, (info.internal_key(), info.merkle_root())))
}

impl Weights {
    pub(super) fn vsize(self, base: u64, n: usize) -> Option<u64> {
        let witness = self
            .smallest
            .checked_sub(164)?
            .checked_mul(n.try_into().ok()?)?;
        Some(base.checked_add(2)?.checked_add(witness)?.div_ceil(4))
    }
    pub(super) fn trim(self, p: &mut Psbt, coins: &[&Unspent], h: u32, w: u32) -> Option<()> {
        for (txin, input) in p.unsigned_tx.input.iter().zip(&mut p.inputs) {
            let at = txin.previous_output;
            let txid = at.txid.to_string();
            let coin = coins
                .iter()
                .find(|c| c.txid == txid && c.vout == u64::from(at.vout))?;
            let (allowed, closed, _) = leaves(coin.desc.as_deref(), &coin.spk, h, w)?;
            // Remove only a known closed script with its exact proof and version.
            // An unexpected entry, even with a familiar script, must fail the check.
            input.tap_scripts.retain(|k, v| closed.get(k) != Some(v));
            if input.tap_scripts != allowed || (allowed.is_empty() && !self.key_path) {
                return None;
            }
        }
        Some(())
    }
    pub(super) fn agrees(
        self,
        i: &Input,
        desc: Option<&str>,
        spk: &Script,
        h: u32,
        w: u32,
    ) -> bool {
        // A signer takes the internal key and the merkle root from the PSBT (BIP 371): with
        // another one its key path signature is for another output key, and Core refuses it.
        leaves(desc, spk, h, w).is_some_and(|(allowed, _, (key, root))| {
            (self.key_path || !allowed.is_empty())
                && i.tap_scripts == allowed
                && i.tap_internal_key == Some(key)
                && i.tap_merkle_root == root
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::send::{rate, texts};
    use base64::Engine;

    fn fixture(s: &str) -> (Psbt, Unspent) {
        let (desc, data) = s.split_once('\n').unwrap();
        let p = Psbt::deserialize(
            &base64::engine::general_purpose::STANDARD
                .decode(data.trim())
                .unwrap(),
        )
        .unwrap();
        let at = p.unsigned_tx.input[0].previous_output;
        let coin = Unspent {
            txid: at.txid.to_string(),
            vout: at.vout.into(),
            desc: Some(desc.into()),
            spk: p.inputs[0]
                .witness_utxo
                .as_ref()
                .unwrap()
                .script_pubkey
                .clone(),
            sats: 100_000_000,
            parents: vec![],
            confirmations: 25,
        };
        (p, coin)
    }
    const P1: &str = include_str!("../../tests/support/p1.fixture");
    const IK: &str = include_str!("../../tests/support/ik.fixture");
    const TODAY: Weights = Weights {
        largest: 332,
        smallest: 332,
        key_path: false,
    };
    #[test]
    fn ts_weight_given() {
        use super::super::build::funding_input;
        use crate::balance::RealAddressApi;
        use serde_json::json;
        let (_, mut coin) = fixture(P1);
        coin.vout = 0;
        let card: Vec<_> = include_str!("../../tests/support/p3.card")
            .lines()
            .map(str::to_owned)
            .collect();
        let d = WatchDescriptor {
            label: "member (0, 0) [card 0011aabb]; shape 0 (id 01020300)".into(),
            descriptor: "tr(p3)".into(),
            change: false,
            discovery: false,
        };
        let mut missing = d.clone();
        missing.label = "member (0, 0) [card 0011aabb]".into();
        assert!(
            weights(
                &RealAddressApi,
                &card,
                &[missing],
                std::slice::from_ref(&d.descriptor),
                Network::Regtest,
                0,
                0
            )
            .is_err()
        );
        for rest in [None, Some(20)] {
            let w = weights(
                &RealAddressApi,
                &card,
                std::slice::from_ref(&d),
                std::slice::from_ref(&d.descriptor),
                Network::Regtest,
                0,
                rest.unwrap_or(0),
            )
            .unwrap();
            let mut want = json!({"txid":coin.txid,"vout":0,"weight":612});
            if rest.is_some() {
                want["sequence"] = json!(20);
            }
            assert_eq!(funding_input(&coin, rest, w), want);
        }
        let w = weights(
            &RealAddressApi,
            &[],
            &[],
            &["wsh(pk(k))".into()],
            Network::Regtest,
            0,
            0,
        )
        .unwrap();
        assert_eq!(
            funding_input(&coin, None, w),
            json!({"txid":coin.txid,"vout":0})
        );
    }

    #[test]
    fn ts_trim_keeps_the_rest() {
        let (mut p, c) = fixture(P1);
        let mut expected = p.clone();
        assert_eq!(p.inputs[0].tap_scripts.len(), 2);
        expected.inputs[0]
            .tap_scripts
            .retain(|_, (s, _)| s.len() == 34);
        TODAY.trim(&mut p, &[&c], 0, 0).unwrap();
        assert_eq!(p.inputs[0].tap_scripts.len(), 1);
        assert_eq!(p, expected);
        assert_eq!(p.serialize(), expected.serialize());
    }
    #[test]
    fn ts_check_leaves() {
        let (mut p, c) = fixture(P1);
        let (mut k, other) = fixture(IK);
        let check = |p: &Psbt, d: Option<&str>| TODAY.agrees(&p.inputs[0], d, &c.spk, 0, 0);
        let d = c.desc.as_deref();
        assert!(!check(&p, d));
        TODAY.trim(&mut p, &[&c], 0, 0).unwrap();
        assert!(check(&p, d));
        assert!(!check(&p, None));
        assert!(!check(&p, other.desc.as_deref()));
        let mut bad = p.clone();
        bad.inputs[0].tap_scripts.clear();
        assert!(!check(&bad, d));
        // Another internal key or merkle root makes a control block or a tweak the network
        // refuses: BIP 371 signers take both from the PSBT.
        let mut bad = p.clone();
        bad.inputs[0].tap_internal_key = k.inputs[0].tap_internal_key;
        assert_ne!(bad.inputs[0].tap_internal_key, p.inputs[0].tap_internal_key);
        assert!(!check(&bad, d), "internal key changed");
        bad.inputs[0].tap_internal_key = None;
        assert!(!check(&bad, d), "internal key gone");
        let mut bad = p.clone();
        bad.inputs[0].tap_merkle_root = k.inputs[0].tap_merkle_root;
        assert_ne!(bad.inputs[0].tap_merkle_root, p.inputs[0].tap_merkle_root);
        assert!(!check(&bad, d), "merkle root changed");
        bad.inputs[0].tap_merkle_root = None;
        assert!(!check(&bad, d), "merkle root gone");
        let leaf = p.inputs[0].tap_scripts.values_mut().next().unwrap();
        let mut raw = leaf.0.to_bytes();
        raw[1] ^= 1;
        leaf.0 = raw.into();
        assert!(!check(&p, d));
        let usable = Weights {
            largest: 231,
            smallest: 231,
            key_path: true,
        };
        usable.trim(&mut k, &[&other], 0, 0).unwrap();
        assert!(k.inputs[0].tap_scripts.is_empty());
        assert!(usable.agrees(&k.inputs[0], other.desc.as_deref(), &other.spk, 0, 0));
        assert!(!TODAY.agrees(&k.inputs[0], other.desc.as_deref(), &other.spk, 0, 0));
        // Core's own descriptor and PSBT agree, but they are not this coin's.
        assert!(!usable.agrees(&k.inputs[0], other.desc.as_deref(), &c.spk, 0, 0));
    }
    #[test]
    fn ts_fee_lines() {
        // (smallest open input, fee for one and four inputs, upper rates in milli-sat/vB)
        let cases = [
            (332, 1680, 3740, 10000, 10000),
            (332, 1690, 3780, 10059, 10106),
            (473, 2030, 5150, 10000, 10000),
            (336, 2030, 5150, 12011, 13624),
            (612, 2380, 6540, 10000, 10000),
            (368, 2380, 6540, 13446, 15951),
            (367, 2380, 6540, 13446, 15990),
            (231, 1430, 2730, 10000, 10000),
            (231, 1610, 3460, 11258, 12673),
            (469, 2020, 5110, 10000, 10000),
            (336, 2020, 5110, 11952, 13518),
            (231, 1940, 4790, 13566, 17545),
            (341, 1700, 3830, 10000, 10000),
            (341, 1700, 3840, 10000, 10026),
            (332, 1760, 4060, 10476, 10855),
            (332, 1770, 4100, 10535, 10962),
            (231, 1430, 2730, 10000, 10000),
        ];
        for (smallest, one, four, a, b) in cases {
            let weights = Weights {
                smallest,
                largest: smallest,
                key_path: smallest == 231,
            };
            for (n, base, fee, paid) in [(1, 500, one, a), (4, 820, four, b)] {
                let shown = rate::shown(fee, weights.vsize(base, n), 10000, 2, false);
                let suffix = if paid == 10000 {
                    "10.000 sat/vB".into()
                } else {
                    format!(
                        "10.000 to {}.{:03} sat/vB, by the path that signs",
                        paid / 1000,
                        paid % 1000
                    )
                };
                assert_eq!(
                    texts::fee_line(fee, shown),
                    format!("Fee: 0.{fee:08} sBTC ({suffix})")
                );
            }
        }
    }
}
