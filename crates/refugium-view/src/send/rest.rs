//! An heir whose money must rest (`SPEC_heir_send_restore.md` sections 3 and 5): which waiting
//! times a wallet has for one key alone, which of its coins have rested, and what Send says about
//! them. Read from the descriptors, never from a label or the word heir. Pure.

use std::collections::BTreeMap;
use std::str::FromStr;

use miniscript::policy::{Liftable, Semantic};
use miniscript::{Descriptor, DescriptorPublicKey, ForEachKey, RelLockTime};

use super::texts;
use crate::balance::sbtc;
use crate::dashboard::format::{Dating, Tip, wait_text, when};

type Policy = Semantic<DescriptorPublicKey>;

/// The opening blocks named one by one; what comes after them is one line (T-RP-08).
const NAMED: usize = 10;

/// `lock` as a count of blocks, 1 to 65535; `None` for a wait in time units.
fn blocks(lock: &RelLockTime) -> Option<u32> {
    let n = lock.to_consensus_u32();
    (1..=0xffff).contains(&n).then_some(n)
}

/// Whether the keys `who` satisfy `p` at `age` blocks, with every absolute lock, every wait in
/// time units and every hash counted as closed.
fn opens(p: &Policy, who: &dyn Fn(&DescriptorPublicKey) -> bool, age: u32) -> bool {
    match p {
        Semantic::Trivial => true,
        Semantic::Key(k) => who(k),
        Semantic::Older(l) => blocks(l).is_some_and(|w| w <= age),
        Semantic::Thresh(t) => t.iter().filter(|s| opens(s, who, age)).count() >= t.k(),
        _ => false,
    }
}

/// Every wait of `p` in blocks, smallest first, each once.
fn waits(p: &Policy) -> Vec<u32> {
    fn walk(p: &Policy, out: &mut Vec<u32>) {
        match p {
            Semantic::Older(l) => out.extend(blocks(l)),
            Semantic::Thresh(t) => t.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(p, &mut out);
    out.sort_unstable();
    out.dedup();
    out
}

/// The rest paths of one descriptor (spec 3.1, conditions 1 to 4).
fn waits_of(desc: &str) -> Option<Vec<u32>> {
    if !desc.starts_with("wsh(") {
        return None;
    }
    let d = Descriptor::<DescriptorPublicKey>::from_str(desc).ok()?;
    let policy = d.lift().ok()?;
    if !opens(&policy, &|_| true, 0) {
        return None;
    }
    let ages = waits(&policy);
    let mut found = Vec::new();
    d.for_each_key(|k| {
        let alone = |age| opens(&policy, &|x| x == k, age);
        if !alone(0) {
            found.extend(ages.iter().copied().find(|w| alone(*w)));
        }
        true
    });
    found.sort_unstable();
    found.dedup();
    Some(found)
}

/// The waiting times W, in blocks and smallest first, after which one key alone spends the wallet
/// of the descriptors `descs` (spec 3.1). Empty when it has none, when a descriptor cannot be
/// read, and when two of them differ.
pub(crate) fn rest_waits(descs: &[String]) -> Vec<u32> {
    let mut sets = descs.iter().map(|d| waits_of(d));
    let Some(Some(first)) = sets.next() else {
        return Vec::new();
    };
    if sets.all(|s| s.as_ref() == Some(&first)) {
        first
    } else {
        Vec::new()
    }
}

/// A confirmed coin: its amount in satoshis and its confirmations.
pub(crate) type Coin = (u64, u64);

/// Whether a coin of `confirmations` has rested `wait` blocks: the next block can hold its payment.
pub(crate) fn rested(confirmations: u64, wait: u32) -> bool {
    confirmations >= u64::from(wait)
}

/// The first block a payment of a coin can be in after it has rested `wait` blocks: the block that
/// confirmed it, plus the wait.
pub(crate) fn opening(tip: u64, confirmations: u64, wait: u32) -> u64 {
    (tip + 1 + u64::from(wait)).saturating_sub(confirmations)
}

/// `block` with its dates, estimated from the tip (`blocks`, `mediantime`).
pub(crate) fn when_at(block: u64, blocks: u64, mediantime: u64) -> String {
    let int = |n: u64| i64::try_from(n).unwrap_or(i64::MAX);
    let tip = Tip {
        height: int(blocks),
        time: int(mediantime),
    };
    when(int(block), Dating::Live(tip))
}

/// What a rest choice of `wait` blocks has at one read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Rested {
    /// The rested coins' sum, in satoshis.
    pub(crate) sum: u64,
    /// T-RP-06 while no coin has rested.
    pub(crate) none: Option<String>,
    /// The lines under the choice (spec 3.2).
    pub(crate) lines: Vec<String>,
}

/// T-RP-06 of `coins`, of which none has rested; `None` with no coin at all.
pub(crate) fn none_rested(coins: &[Coin], wait: u32, tip: u64, mediantime: u64) -> Option<String> {
    let first = coins.iter().map(|c| opening(tip, c.1, wait)).min()?;
    Some(texts::no_sum_has_rested(when_at(first, tip, mediantime)))
}

impl Rested {
    /// Of the confirmed `coins` at the tip (`tip`, `mediantime`).
    pub(crate) fn of(coins: &[Coin], wait: u32, tip: u64, mediantime: u64) -> Rested {
        let (old, young): (Vec<Coin>, Vec<Coin>) =
            coins.iter().copied().partition(|c| rested(c.1, wait));
        let add = |sum: u64, c: &Coin| sum.saturating_add(c.0);
        let sum = old.iter().fold(0, add);
        let none = if old.is_empty() {
            none_rested(&young, wait, tip, mediantime)
        } else {
            None
        };
        let mut lines = vec![
            none.clone()
                .unwrap_or_else(|| texts::rested_long_enough(old.len(), coins.len(), sbtc(sum))),
        ];
        // The sums of one opening block added up, and how many there are.
        let mut ahead: BTreeMap<u64, (usize, u64)> = BTreeMap::new();
        for c in &young {
            let at = ahead.entry(opening(tip, c.1, wait)).or_default();
            *at = (at.0 + 1, add(at.1, c));
        }
        let when = |h: u64| when_at(h, tip, mediantime);
        let named = if ahead.len() == NAMED + 1 {
            NAMED + 1
        } else {
            NAMED
        };
        lines.extend(
            ahead
                .iter()
                .take(named)
                .map(|(h, (_, sats))| texts::rests_until(sbtc(*sats), when(*h))),
        );
        let rest: Vec<_> = ahead.iter().skip(named).collect();
        if let Some((last, _)) = rest.last() {
            let count: usize = rest.iter().map(|(_, (n, _))| n).sum();
            let sats = rest
                .iter()
                .fold(0u64, |s, (_, (_, v))| s.saturating_add(*v));
            lines.push(texts::more_sums_rest_longer(
                count,
                sbtc(sats),
                when(**last),
            ));
        }
        Rested { sum, none, lines }
    }
}

/// The waiting times that can sign a PSBT of sequence `wait`: a sequence opens every shorter wait.
fn signing(waits: &[u32], wait: u32) -> impl Iterator<Item = String> + '_ {
    waits
        .iter()
        .copied()
        .filter(move |w| *w <= wait)
        .map(wait_text)
}

/// T-RP-10, `parts` as in [`texts::not_signed`].
pub(crate) fn not_signed(waits: &[u32], wait: u32, parts: &[String]) -> String {
    let rests: Vec<String> = signing(waits, wait)
        .map(texts::by_an_heir_whose_money_must_rest)
        .collect();
    texts::not_signed_this_psbt_can_be_3(rests.join(", or "), parts.join(" or "))
}

/// T-RP-11, or T-RP-11b when more than one waiting time can sign.
pub(crate) fn change_line(waits: &[u32], wait: u32, change: u64) -> String {
    let all: Vec<String> = signing(waits, wait).collect();
    match &all[..] {
        [one] => texts::if_you_sign_as_the_heir_whose_money(one, sbtc(change)),
        _ => texts::if_you_sign_as_an_heir_whose_money(all.join(", or "), sbtc(change)),
    }
}

#[cfg(test)]
mod tests {
    use super::rest_waits;

    // The public keys of the secrets 1 to 7.
    const K: [&str; 7] = [
        "0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798",
        "02c6047f9441ed7d6d3045406e95c07cd85c778e4b8cef3ca7abac09b95c709ee5",
        "02f9308a019258c31049344f85f89d5229b531c845836f99b08601f113bce036f9",
        "02e493dbf1c10d80f3581e4904930b1404cc6c13900ee0758474fa94abe8c4cd13",
        "022f8bde4d1a07209355b4a7250a5c5128e88b84bddc619ab7cba8d569b240efe4",
        "03fff97bd5755eeea420453a14355235d382f6472f8568a18b2f057a1460297556",
        "025cbdf0646e5db4eaa398f365f2ea7a0e3d419b7e0330e39ce92bddedcac4f9bc",
    ];

    fn waits(desc: &str) -> Vec<u32> {
        use miniscript::{Descriptor, DescriptorPublicKey};
        assert!(
            desc.parse::<Descriptor<DescriptorPublicKey>>().is_ok(),
            "{desc}"
        );
        rest_waits(&[desc.to_owned()])
    }

    /// `@i` is key i of [`K`].
    fn d(template: &str) -> String {
        (0..K.len()).fold(template.to_owned(), |t, i| {
            t.replace(&format!("@{i}"), K[i])
        })
    }

    fn solo(path: &str) -> String {
        d(&format!("wsh(or_d(pk(@0),{path}))"))
    }

    fn estate(wait: u32, height: u32) -> String {
        d(&format!(
            "wsh(or_d(thresh(3,pk(@0),s:pk(@1),s:pk(@2),s:pk(@3),s:pk(@4)),or_i(and_v(v:pkh(@5),older({wait})),and_v(v:pkh(@6),after({height})))))"
        ))
    }

    #[test]
    fn rp_rest_paths() {
        // The tests' Estate in two epochs (the date moves, the wait does not), and the real one.
        assert_eq!(waits(&estate(144, 1_260_000)), [144]);
        assert_eq!(waits(&estate(144, 1_312_560)), [144]);
        assert_eq!(waits(&estate(65_535, 1_260_000)), [65_535]);
        // One owner, and 2-of-3, with a date heir only.
        assert!(waits(&solo("and_v(v:pkh(@1),after(100))")).is_empty());
        assert!(
            waits(&d(
                "wsh(or_d(thresh(2,pk(@0),s:pk(@1),s:pk(@2)),and_v(v:pkh(@3),after(100))))"
            ))
            .is_empty()
        );
        // A wait and a height on one path; a wait in time units; a group of two heirs.
        assert!(waits(&solo("and_v(v:pkh(@1),and_v(v:older(9),after(100)))")).is_empty());
        assert!(waits(&solo("and_v(v:pkh(@1),older(4194305))")).is_empty());
        assert!(waits(&solo("and_v(v:multi(2,@1,@2),older(9))")).is_empty());
        // More than the 16 bits a sequence counts blocks in: Bitcoin Core reads another number.
        assert!(waits(&solo("and_v(v:pkh(@1),older(65536))")).is_empty());
        // No path spends at any time.
        assert!(waits(&d("wsh(and_v(v:pk(@0),older(9)))")).is_empty());
        assert!(
            waits(&d(
                "wsh(or_i(and_v(v:pk(@0),after(100)),and_v(v:pkh(@1),older(9))))"
            ))
            .is_empty()
        );
        // Taproot.
        let x = |i: usize| K[i][2..].to_owned();
        let tr = format!("tr({},and_v(v:pk({}),older(9)))", x(0), x(1));
        assert!(waits(&tr).is_empty());
        // Two heirs with two waits; one heir with both: the first is hers.
        let two = |second: &str| {
            solo(&format!(
                "or_i(and_v(v:pkh(@1),older(9)),and_v(v:pkh({second}),older(20)))"
            ))
        };
        assert_eq!(waits(&two("@2")), [9, 20]);
        assert_eq!(waits(&d(&two("@2").replace(K[2], "@1"))), [9]);
        // A co-signer's own key after a wait counts, a key that spends at any time alone does not.
        assert_eq!(
            waits(&d(
                "wsh(or_d(thresh(2,pk(@0),s:pk(@1),s:pk(@2)),and_v(v:pkh(@0),older(9))))"
            )),
            [9]
        );
        // The set must be the same in every descriptor of the wallet, and each must be readable.
        let w = |w: u32| estate(w, 100);
        assert_eq!(rest_waits(&[w(9), w(9)]), [9]);
        assert!(rest_waits(&[w(9), w(20)]).is_empty());
        assert!(rest_waits(&[w(9), "unreadable".to_owned()]).is_empty());
        assert!(rest_waits(&[]).is_empty());
    }
}
