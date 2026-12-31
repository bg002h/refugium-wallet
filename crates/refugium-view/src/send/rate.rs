//! The fee rate a built PSBT really pays (architect send-actual-fee-rate, Brian 2026-11-20:
//! "show actual fee rate too", show only): the fee divided by the virtual size of the
//! transaction signed by its cheapest eligible path, including an heir path when unlocked. Core sizes a fund for the
//! largest satisfaction, so the paid rate can differ from the typed one. `analyzepsbt` is not
//! used: it also sizes timelocked paths.

use std::str::FromStr;

use miniscript::plan::Assets;
use miniscript::policy::Liftable;
use miniscript::{DefiniteDescriptorKey, Descriptor, DescriptorPublicKey};

use super::texts::FeeRateShown;

/// The length of a Bitcoin compact-size integer for `n`.
fn varint(n: usize) -> u64 {
    match n {
        0..=252 => 1,
        253..=0xffff => 3,
        _ => 5,
    }
}

/// The witness weight one input adds, signed by its cheapest path that can sign at `lock_height`
/// and at BIP68 age `rest` (blocks or 512-second units) (0 and `None`: an any-time path): the plan's stack
/// (72-byte signatures, the stack's item count included) plus the witness script's length prefix
/// and bytes. This counts only native WSH. Other forms can have a scriptSig
/// or a different witness layout. Return `None` for a non-WSH descriptor.
pub(crate) fn input_weight(desc: &str, lock_height: u32, rest: Option<u32>) -> Option<u64> {
    let d = Descriptor::<DefiniteDescriptorKey>::from_str(desc).ok()?;
    if !matches!(d, Descriptor::Wsh(_)) {
        return None;
    }
    input_weight_of(d, lock_height, rest)
}

fn input_weight_of(
    d: Descriptor<DefiniteDescriptorKey>,
    lock_height: u32,
    rest: Option<u32>,
) -> Option<u64> {
    let ws = d.explicit_script().ok()?;
    let keys: Vec<_> = d
        .iter_pk()
        .map(DefiniteDescriptorKey::into_descriptor_public_key)
        .collect();
    let mut assets = Assets::new().add(keys);
    if lock_height > 0 {
        assets = assets.after(miniscript::bitcoin::absolute::LockTime::from_consensus(
            lock_height,
        ));
    }
    if let Some(w) = rest {
        let age = miniscript::bitcoin::relative::LockTime::from_consensus(w).ok()?;
        assets = assets.older(age);
    }
    let plan = d.into_plan(&assets).ok()?;
    let ws_len = ws.len();
    let stack = u64::try_from(plan.witness_size()).ok()?;
    stack
        .checked_add(varint(ws_len))?
        .checked_add(u64::try_from(ws_len).ok()?)
}

/// The virtual size of the signed transaction: `tx_weight` (the unsigned weight) + 2 (marker and
/// flag) + every input's witness, divided by 4 and rounded up. `None` when an input has no
/// readable native WSH `desc` or no eligible path. The builder also withholds the rate when
/// the descriptor does not produce the input coin’s script.
pub(crate) fn vsize(
    tx_weight: u64,
    descs: &[Option<&str>],
    lock_height: u32,
    rest: Option<u32>,
) -> Option<u64> {
    let mut weight = tx_weight.checked_add(2)?;
    for d in descs {
        weight = weight.checked_add(input_weight((*d)?, lock_height, rest)?)?;
    }
    Some(weight.div_ceil(4)).filter(|v| *v > 0)
}

/// The rate in thousandths of a sat/vB, rounded down.
pub(crate) fn rate_milli(fee_sats: u64, vsize: u64) -> Option<u64> {
    let r = u128::from(fee_sats).checked_mul(1000)? / u128::from(vsize.max(1));
    u64::try_from(r).ok()
}

/// What the fee line shows: the range when the label has two or more any-time parts, or the
/// PSBT's `locktime` is a lock height or its sequence a waiting time (`lock_set`: an heir's path can
/// sign too), and the
/// rate is above the typed one (which part signs decides the paid rate; no path pays less than
/// typed), one value for a known single path or equal rates. Without a readable
/// any-time path (`any_time_parts == 0`) the fee remains visible and this returns `None`.
pub(crate) fn shown(
    fee_sats: u64,
    vsize: Option<u64>,
    typed: u64,
    any_time_parts: usize,
    lock_set: bool,
) -> Option<FeeRateShown> {
    if any_time_parts == 0 {
        return None;
    }
    let rate = rate_milli(fee_sats, vsize?)?;
    Some(if (any_time_parts >= 2 || lock_set) && rate > typed {
        FeeRateShown::Range { typed, paid: rate }
    } else {
        FeeRateShown::One(rate)
    })
}

/// Sweep previews assume today's paths. The key path uses a single
/// 65-byte signature, its length and the stack count. A script path also
/// includes the tapscript and the entire control block, each length-prefixed.
/// A key-only estimate is a floor, never permission to spend by that key.
fn taproot_estimate(tr: &miniscript::descriptor::Tr<DefiniteDescriptorKey>) -> Option<u64> {
    let mut largest = 231;
    for leaf in tr.leaves() {
        let script = leaf.miniscript();
        if !super::taproot::open(&script.lift().ok()?, 0, 0) {
            continue;
        }
        let bytes = script.script_size();
        let proof = 33 + 32 * usize::from(leaf.depth());
        let items = script
            .max_satisfaction_witness_elements()
            .ok()?
            .checked_add(1)?;
        let satisfaction = u64::try_from(script.max_satisfaction_size().ok()?).ok()?;
        let weight = 164
            + varint(items)
            + satisfaction
            + varint(bytes)
            + u64::try_from(bytes).ok()?
            + varint(proof)
            + u64::try_from(proof).ok()?;
        largest = largest.max(weight);
    }
    Some(largest)
}

/// The estimated virtual size of a sweep of `inputs` outputs of the wallet `desc` (ranged or not,
/// derived at index 0) into one output of the same script kind, each input sized at its
/// largest satisfaction, as Core funds it (it must also have a path that spends at any time):
/// version, locktime, the two counts, the output, the marker and flag, and per input 41
/// non-witness bytes plus its witness, the witness's item count included. Step 1's fee estimate; `None` when `desc` does not parse
/// or a WSH wallet has no immediate path. For Taproot, an empty set of open leaves
/// uses the key-path floor. Actual funding still requires an open path from mr.
pub(crate) fn estimate_vsize(inputs: usize, desc: &str) -> Option<u64> {
    let d = Descriptor::<DescriptorPublicKey>::from_str(desc).ok()?;
    let d = if d.has_wildcard() {
        d.derive_at_index(0).ok()?
    } else {
        d.into_definite().ok()?
    };
    let spk = u64::try_from(d.script_pubkey().len()).ok()?;
    let n = u64::try_from(inputs).ok().filter(|n| *n > 0)?;
    let per = if let Descriptor::Tr(tr) = &d {
        taproot_estimate(tr)?
    } else {
        input_weight_of(d.clone(), 0, None)?;
        d.max_weight_to_satisfy()
            .ok()?
            .to_wu()
            .checked_add(41 * 4 + 1)?
    };
    let fixed = (4 + 4 + varint(inputs) + 1 + 8 + varint(usize::try_from(spk).ok()?) + spk)
        .checked_mul(4)?
        .checked_add(2)?;
    let weight = fixed.checked_add(per.checked_mul(n)?)?;
    Some(weight.div_ceil(4))
}

/// The fee in satoshis of `vsize` at `rate_milli` (thousandths of a sat/vB), rounded up.
pub(crate) fn estimate_fee(rate_milli: u64, vsize: u64) -> Option<u64> {
    let f = (u128::from(rate_milli) * u128::from(vsize)).div_ceil(1000);
    u64::try_from(f).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bitcoin::hashes::Hash;

    const G: &str = "0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798";
    const G2: &str = "02c6047f9441ed7d6d3045406e95c07cd85c778e4b8cef3ca7abac09b95c709ee5";
    const G3: &str = "02f9308a019258c31049344f85f89d5229b531c845836f99b08601f113bce036f9";

    fn desc() -> String {
        format!("wsh(or_d(pk({G}),and_v(v:pk({G2}),older(1))))")
    }

    #[test]
    fn paid_rate_needs_native_wsh_on_every_input() {
        let wsh = desc();
        assert!(vsize(500, &[Some(&wsh)], 0, None).is_some());
        assert!(vsize(500, &[Some(&wsh), Some(&wsh)], 0, None).is_some());
        for other in [
            format!("sh({wsh})"),
            format!("sh(pk({G}))"),
            format!("pkh({G})"),
            format!("wpkh({G})"),
        ] {
            assert!(Descriptor::<DefiniteDescriptorKey>::from_str(&other).is_ok());
            assert_eq!(
                vsize(500, &[Some(&wsh), Some(&other)], 0, None),
                None,
                "{other}"
            );
        }
    }

    /// Once the heir's height is the locktime, her one signature can be the cheapest path.
    #[test]
    fn paid_rate_counts_the_heirs_path_at_its_height() {
        let d = format!("wsh(or_d(multi(2,{G},{G2}),and_v(v:pkh({G3}),after(101))))");
        let any_time = vsize(500, &[Some(&d)], 0, None).unwrap();
        assert_eq!(vsize(500, &[Some(&d)], 100, None), Some(any_time));
        assert!(vsize(500, &[Some(&d)], 101, None).unwrap() < any_time);
    }

    #[test]
    fn paid_rate_counts_distinct_inputs_in_either_order() {
        let locked = format!("wsh(or_d(multi(2,{G},{G2}),and_v(v:pkh({G3}),after(101))))");
        let simple = format!("wsh(pk({G}))");
        let both = [Some(locked.as_str()), Some(simple.as_str())];
        let reversed = [both[1], both[0]];
        // The witness sum is commutative. Only the first descriptor gains a path at 101.
        let before = vsize(800, &both, 100, None).expect("before");
        let after = vsize(800, &both, 101, None).expect("after");
        assert!(after < before);
        assert_eq!(vsize(800, &reversed, 100, None), Some(before));
        assert_eq!(vsize(800, &reversed, 101, None), Some(after));
    }

    /// Once the money has rested, the waiting heir's one signature can be the cheapest path.
    #[test]
    fn paid_rate_counts_the_waiting_heirs_path_at_its_age() {
        let d = format!("wsh(or_d(multi(2,{G},{G2}),and_v(v:pkh({G3}),older(144))))");
        let any_time = vsize(500, &[Some(&d)], 0, None).unwrap();
        assert_eq!(vsize(500, &[Some(&d)], 0, Some(143)), Some(any_time));
        assert!(vsize(500, &[Some(&d)], 0, Some(144)).unwrap() < any_time);
    }

    #[test]
    fn paid_rate_needs_path_information() {
        assert_eq!(shown(300, Some(100), 2000, 0, false), None);
        assert_eq!(
            shown(300, Some(100), 2000, 1, false),
            Some(FeeRateShown::One(3000))
        );
        assert_eq!(
            shown(300, Some(100), 2000, 2, false),
            Some(FeeRateShown::Range {
                typed: 2000,
                paid: 3000
            })
        );
    }

    /// The step 1 fee estimate: a one-input sweep of a P2WSH wallet is about 100 to 140 vB,
    /// grows with the inputs, and a descriptor that does not parse has none.
    #[test]
    fn confirm_fee_estimate_vsize() {
        let one = estimate_vsize(1, &desc()).unwrap();
        let three = estimate_vsize(3, &desc()).unwrap();
        assert!((100..=140).contains(&one), "{one}");
        assert!(three > one);
        assert_eq!(estimate_vsize(0, &desc()), None);
        assert_eq!(estimate_vsize(1, "wsh(k0e0)#aaaaaaaa"), None);
        // 1.5 sat/vB is 1500 thousandths; rounded up.
        assert_eq!(estimate_fee(1500, 101), Some(152));
        assert_eq!(estimate_fee(1000, 100), Some(100));
    }

    /// S2 plants a2, a3: the estimate is exact for a known descriptor, rounded UP to a whole vB,
    /// and each extra input adds its own bytes.
    #[test]
    fn confirm_fee_estimate_vsize_exact() {
        let v: Vec<u64> = (1..=4)
            .map(|n| estimate_vsize(n, &desc()).unwrap())
            .collect();
        assert_eq!(v, [133, 211, 290, 369]);
    }

    /// Step 1's estimate is not below the size Core funds at (its largest satisfaction).
    #[test]
    fn confirm_fee_estimate_not_below_core_sizing() {
        const G3: &str = "02f9308a019258c31049344f85f89d5229b531c845836f99b08601f113bce036f9";
        const G4: &str = "02e493dbf1c10d80f3581e4904930b1404cc6c13900ee0758474fa94abe8c4cd13";
        let c = format!("wsh(or_i(pk({G}),and_v(v:multi(2,{G2},{G3},{G4}),older(52560))))");
        let d = Descriptor::<DefiniteDescriptorKey>::from_str(&c).unwrap();
        let max = d.max_weight_to_satisfy().unwrap().to_wu();
        for n in [1usize, 3] {
            let fixed = (4 + 4 + varint(n) + 1 + 8 + 1 + 34) * 4 + 2;
            let core = (fixed + (41 * 4 + max) * n as u64).div_ceil(4);
            let est = estimate_vsize(n, &c).unwrap();
            assert!(est >= core, "n={n}: {est} < {core}");
        }
    }

    /// cx1205 rwb-3a: the estimate is not below the virtual size of a real serialized
    /// transaction whose inputs carry the worst-case witness of this descriptor.
    #[test]
    fn cx1205_rwb3_estimate_not_below_serialized() {
        use bitcoin::{Amount, OutPoint, ScriptBuf, Sequence, Transaction, TxIn, TxOut, Witness};
        let c = desc();
        let d = Descriptor::<DefiniteDescriptorKey>::from_str(&c).unwrap();
        let ws = d.explicit_script().unwrap();
        let spk = d.script_pubkey();
        let mut wit = Witness::new();
        wit.push([1u8; 72]); // the second branch's signature (71 DER + sighash)
        wit.push([]); // the first branch's dissatisfaction
        wit.push(ws.as_bytes());
        for n in 1..=4usize {
            let tx = Transaction {
                version: bitcoin::transaction::Version::TWO,
                lock_time: bitcoin::absolute::LockTime::ZERO,
                input: (0..n)
                    .map(|i| TxIn {
                        previous_output: OutPoint::new(
                            bitcoin::Txid::from_byte_array([i as u8; 32]),
                            0,
                        ),
                        script_sig: ScriptBuf::new(),
                        sequence: Sequence::ENABLE_RBF_NO_LOCKTIME,
                        witness: wit.clone(),
                    })
                    .collect(),
                output: vec![TxOut {
                    value: Amount::from_sat(1),
                    script_pubkey: spk.clone(),
                }],
            };
            let real = tx.vsize() as u64;
            let est = estimate_vsize(n, &c).unwrap();
            assert!(est >= real, "n={n}: estimate {est} < serialized {real}");
        }
    }
}

#[cfg(test)]
mod taproot_tests {
    use super::*;

    // Core listunspent descriptors, regtest, public test vectors from SPEC_taproot_send §5.
    // File order: p1, p2, p3, ik, ma, so, od, tw, ko. Fixed sweep overhead is 214 WU
    // (version, counts, one 43-byte output, locktime, marker and flag).
    const COINS: &str = include_str!("../../tests/support/taproot-coins.txt");

    #[test]
    fn ts_estimate_not_below_mrs() {
        let rows: Vec<_> = COINS.lines().collect();
        let expected = [
            (332, 332),
            (538, 473),
            (677, 612),
            (231, 231),
            (469, 469),
            (437, 437),
            (342, 341),
            (364, 364),
            (231, 231),
        ];
        assert_eq!(rows.len(), expected.len());
        for (desc, (wu, mr)) in rows.iter().zip(expected) {
            // Four inputs make an error of even one WU per input observable.
            for n in [1, 4] {
                let want = (214_u64 + n as u64 * wu).div_ceil(4);
                let got = estimate_vsize(n, desc);
                assert_eq!(got, Some(want), "{desc}");
                assert!(want >= (214_u64 + n as u64 * mr).div_ceil(4));
            }
        }
    }
    #[test]
    fn ts_open_leaves() {
        let count = |s: &str, h, w| {
            let Descriptor::Tr(tr) = Descriptor::<DefiniteDescriptorKey>::from_str(s).unwrap()
            else {
                panic!("expected tr")
            };
            tr.leaves()
                .filter(|leaf| {
                    super::super::taproot::open(&leaf.miniscript().lift().unwrap(), h, w)
                })
                .count()
        };
        let cases = [
            [1, 2, 1],
            [1, 2, 1],
            [1, 2, 2],
            [0, 1, 0],
            [1, 2, 1],
            [1, 1, 1],
            [1, 1, 1],
            [2, 3, 2],
            [0, 0, 0],
        ];
        for (s, [today, date, rest]) in COINS.lines().zip(cases) {
            for (h, w, n) in [
                (0, 0, today),
                (299, 0, today),
                (300, 0, date),
                (0, 19, today),
                (0, 20, rest),
            ] {
                assert_eq!(count(s, h, w), n, "{s}, height {h}, wait {w}");
            }
        }
        let first = COINS.lines().next().unwrap().split('#').next().unwrap();
        for condition in [
            "after(1700000000)".to_owned(),
            "older(4194305)".to_owned(),
            format!("sha256({})", "01".repeat(32)),
        ] {
            let s = first.replace("after(300)", &condition);
            assert_ne!(s, first);
            assert_eq!(count(&s, u32::MAX, u32::MAX), 1);
        }
    }
}
