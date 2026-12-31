//! An heir whose money must rest (`SPEC_heir_send_restore` sections 3 and 5): which waiting
//! times a wallet has for one key alone, which of its coins have rested, and what Send says about
//! them. Read from the descriptors, never from a label or the word heir. Pure.

use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use miniscript::policy::{Liftable, Semantic};
use miniscript::{Descriptor, DescriptorPublicKey, ForEachKey, RelLockTime};

use super::{texts, timing};
use crate::balance::sbtc;
use crate::dashboard::format::{Dating, Tip, when};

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
    if !desc.starts_with("wsh(") && !desc.starts_with("tr(") {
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

/// What a set of keys can make of a part of a policy when a coin's age goes from under `w` to `w`.
#[derive(Clone, Copy, Debug, Default)]
struct Turns {
    /// It stays closed.
    shut: bool,
    /// It opens at `w`.
    opens: bool,
    /// It was open before.
    open: bool,
}

/// What the sets of the keys `who` can make of `p` at the wait `w`, closed locks as in [`opens`].
fn turns(p: &Policy, who: &dyn Fn(&DescriptorPublicKey) -> bool, w: u32) -> Turns {
    let shut = Turns {
        shut: true,
        ..Turns::default()
    };
    let open = Turns {
        open: true,
        ..Turns::default()
    };
    match p {
        Semantic::Trivial => open,
        Semantic::Key(k) => Turns {
            open: who(k),
            ..shut
        },
        Semantic::Older(l) => match blocks(l) {
            Some(n) if n < w => open,
            Some(n) if n == w => Turns {
                opens: true,
                ..Turns::default()
            },
            _ => shut,
        },
        Semantic::Thresh(t) => {
            // How many parts are open before `w`, and how many at it.
            let mut counts = BTreeSet::from([(0, 0)]);
            for s in t.iter() {
                let s = turns(s, who, w);
                counts = counts
                    .iter()
                    .flat_map(|(a, b)| {
                        [
                            s.shut.then_some((*a, *b)),
                            s.opens.then_some((*a, b + 1)),
                            s.open.then_some((a + 1, b + 1)),
                        ]
                    })
                    .flatten()
                    .collect();
            }
            let k = t.k();
            Turns {
                shut: counts.iter().any(|(_, b)| *b < k),
                opens: counts.iter().any(|(a, b)| *a < k && *b >= k),
                open: counts.iter().any(|(a, _)| *a >= k),
            }
        }
        _ => shut,
    }
}

/// The waiting times in blocks, smallest first, after which several keys together spend the wallet
/// of `descs`, when none of them can alone: no choice in Send, but a sequence opens them too.
pub(crate) fn group_waits(descs: &[String]) -> Vec<u32> {
    let mut found = Vec::new();
    for d in descs {
        let Ok(d) = Descriptor::<DescriptorPublicKey>::from_str(d) else {
            continue;
        };
        let Ok(policy) = d.lift() else {
            continue;
        };
        found.extend(waits(&policy).into_iter().filter(|w| {
            let not_alone = |k: &DescriptorPublicKey| !opens(&policy, &|x| x == k, *w);
            turns(&policy, &not_alone, *w).opens
        }));
    }
    found.sort_unstable();
    found.dedup();
    found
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
        let lines = vec![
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
        Self::summarize(ahead, when, lines, sum, none)
    }
    pub(crate) fn off(line: String) -> Self {
        Self {
            sum: 0,
            none: Some(line.clone()),
            lines: vec![line],
        }
    }
    pub(crate) fn by_time(
        coins: &[Coin],
        wait: u32,
        tip: u64,
        median: u64,
        times: &timing::Times,
    ) -> Self {
        let mut ahead = BTreeMap::<u64, (usize, u64)>::new();
        let mut sum = 0u64;
        let mut count = 0;
        for &(sats, conf) in coins {
            let Some(time) = timing::opens_at(times, tip, conf, wait) else {
                return Self::off(texts::MISSING_TIMES.to_owned());
            };
            if time <= median {
                sum = sum.saturating_add(sats);
                count += 1;
            } else {
                let entry = ahead.entry(timing::midnight(time)).or_default();
                entry.0 += 1;
                entry.1 = entry.1.saturating_add(sats);
            }
        }
        let none = if count == 0 {
            ahead
                .keys()
                .next()
                .map(|t| texts::no_sum_has_rested(timing::calendar(*t)))
        } else {
            None
        };
        let lines = vec![
            none.clone()
                .unwrap_or_else(|| texts::rested_long_enough(count, coins.len(), sbtc(sum))),
        ];
        Self::summarize(ahead, timing::calendar, lines, sum, none)
    }
    fn summarize(
        ahead: BTreeMap<u64, (usize, u64)>,
        when: impl Fn(u64) -> String,
        mut lines: Vec<String>,
        sum: u64,
        none: Option<String>,
    ) -> Self {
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
        .map(timing::wait_text)
}

/// T-RP-10 of the heirs' `waits` and the `groups` of [`group_waits`], `parts` as in
/// [`texts::not_signed`].
pub(crate) fn not_signed(waits: &[u32], groups: &[u32], wait: u32, parts: &[String]) -> String {
    let rests: Vec<String> = signing(waits, wait)
        .map(texts::by_an_heir_whose_money_must_rest)
        .chain(signing(groups, wait).map(texts::by_several_together_after_the_money))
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

    fn schedule(body: &str) -> super::super::schedule::Schedule {
        let desc = d(&format!("wsh(or_d(thresh(2,pk(@0),s:pk(@1)),{body}))"));
        desc.parse::<miniscript::Descriptor<miniscript::DescriptorPublicKey>>()
            .unwrap();
        super::super::schedule::of(&[desc])
    }
    fn labels(body: &str) -> Vec<String> {
        schedule(body)
            .answers
            .iter()
            .map(|(c, _)| c.label())
            .collect()
    }
    #[test]
    fn pw_answers_alone() {
        assert_eq!(
            labels("and_v(v:pkh(@2),older(4254304))"),
            ["An heir whose money must rest about 356 days, alone"]
        );
    }
    #[test]
    fn pw_answers_alone_and_date() {
        let a = "and_v(v:pkh(@2),and_v(v:older(52560),after(1260000)))";
        assert_eq!(
            labels(a),
            [
                "An heir whose money must rest 52,560 blocks (328 to 402 days) and whose date must have come, alone"
            ]
        );
        assert_eq!(schedule(a).answers[0].1, [1260000]);
        assert!(schedule(a).today.is_empty());
    }
    #[test]
    fn pw_answers_together() {
        assert_eq!(
            labels("and_v(v:and_v(v:pkh(@2),pkh(@3)),older(52560))"),
            ["Several together, once the money has rested 52,560 blocks (328 to 402 days)"]
        );
    }
    #[test]
    fn pw_answers_together_and_date() {
        assert_eq!(
            labels("and_v(v:and_v(v:pkh(@2),pkh(@3)),and_v(v:older(52560),after(1260000)))"),
            [
                "Several together, once the money has rested 52,560 blocks (328 to 402 days) and their date has come"
            ]
        );
    }
    #[test]
    fn pw_answers_fewer_keys() {
        let a = d("wsh(thresh(3,pk(@0),s:pk(@1),s:pk(@2),sln:older(52560)))");
        let s = super::super::schedule::of(&[a]);
        assert_eq!(s.answers.len(), 1);
        assert!(s.answers[0].0.together);
    }
    #[test]
    fn pw_answers_in_order() {
        assert_eq!(
            labels(
                "or_i(and_v(v:pkh(@2),older(52560)),or_i(and_v(v:pkh(@3),older(4254304)),and_v(v:and_v(v:pkh(@4),pkh(@5)),older(52560))))"
            ),
            [
                "An heir whose money must rest about 356 days, alone",
                "An heir whose money must rest 52,560 blocks (328 to 402 days), alone",
                "Several together, once the money has rested 52,560 blocks (328 to 402 days)"
            ]
        );
    }
    /// Every waiting path without an answer of its own is said (T-RP-12's last sentence), also
    /// where another path of the same wait has one, and in a taproot wallet.
    #[test]
    fn pw_a_wait_without_an_answer_is_said() {
        let of = |t: &str| super::super::schedule::of(&[d(t)]);
        let dated = "or_i(and_v(v:pkh(@2),and_v(v:older(9),after(150))),and_v(v:pkh(@3),after(2000000000)))";
        for (t, answers, hidden) in [
            (
                format!("wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(9)),{dated})))"),
                1,
                true,
            ),
            (format!("wsh(or_d(pk(@0),{dated}))"), 0, true),
            (
                "wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(9)),or_i(and_v(v:pkh(@2),after(150)),and_v(v:pkh(@3),after(2000000000))))))".to_owned(),
                1,
                false,
            ),
            (
                "wsh(or_d(pk(@0),and_v(v:pkh(@1),older(9))))".to_owned(),
                1,
                false,
            ),
            // Blocks and days are two clocks: @1's 9 blocks do not stand for the pair's days.
            (
                "wsh(or_d(pk(@0),and_v(v:pkh(@1),or_i(older(9),and_v(v:pkh(@2),older(4254304))))))".to_owned(),
                2,
                false,
            ),
            ("tr(@0,and_v(v:pk(@1),older(9)))".to_owned(), 1, false),
            (
                "tr(@0,and_v(v:multi_a(2,@1,@2),older(9)))".to_owned(),
                0,
                true,
            ),
            ("tr(@0,and_v(v:pk(@1),older(4254304)))".to_owned(), 0, true),
            ("tr(@0,and_v(v:pk(@1),after(150)))".to_owned(), 0, false),
        ] {
            let s = of(&t);
            assert_eq!((s.answers.len(), s.hidden), (answers, hidden), "{t}");
        }
    }
    #[test]
    fn pw_no_answer() {
        let s = schedule("or_i(and_v(v:pkh(@2),older(4254210)),and_v(v:pkh(@3),older(4254211)))");
        assert!(s.answers.is_empty() && s.hidden);
        assert!(
            super::super::schedule::of(&[d("wsh(and_v(v:pk(@0),older(9)))")])
                .answers
                .is_empty()
        );
        assert!(
            super::super::schedule::of(&[d("tr(@0,and_v(v:pk(@1),older(4254304)))")])
                .answers
                .is_empty()
        );
    }
    #[test]
    fn pw_today_two_dates() {
        let s = schedule("or_i(and_v(v:pkh(@2),after(1260000)),and_v(v:pkh(@3),after(1300000)))");
        assert_eq!(s.today, [1260000, 1300000]);
    }
    #[test]
    fn pw_wait_beside_two_kinds_of_date() {
        for w in [52560, 4254304] {
            let s = schedule(&format!(
                "or_i(and_v(v:pkh(@2),older({w})),or_i(and_v(v:pkh(@3),after(1260000)),and_v(v:pkh(@4),after(2000000000))))"
            ));
            assert_eq!(s.answers.len(), 1);
            assert_eq!(s.answers[0].0.sequence, w);
            assert!(s.today.is_empty());
        }
    }

    #[test]
    fn ts_rest_answers() {
        let p3 = include_str!("../../tests/support/taproot-coins.txt")
            .lines()
            .nth(2)
            .unwrap();
        let tr = waits(p3);
        let wsh = waits(&estate(20, 300));
        assert_eq!(tr, [20]);
        assert_eq!(tr, wsh);
        assert_eq!(
            super::not_signed(&tr, &[], 20, &["3-of-5".into()]),
            super::not_signed(&wsh, &[], 20, &["3-of-5".into()])
        );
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
        assert_eq!(waits(&tr), vec![9]);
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
        // A group is no choice, but it is named: its own wait, and only when nobody in it is alone.
        let groups = |t: &str| super::group_waits(&[d(t)]);
        let beside = |group: &str| {
            format!("wsh(or_i(pk(@0),or_i(and_v(v:pkh(@1),older(20)),and_v({group},older(9)))))")
        };
        assert_eq!(groups(&beside("v:multi(2,@2,@3,@4)")), [9]);
        assert_eq!(waits(&d(&beside("v:multi(2,@2,@3,@4)"))), [20]);
        assert!(groups(&beside("v:pkh(@2)")).is_empty());
        assert!(groups(&beside("v:multi(1,@2,@3)")).is_empty());
        assert!(groups(&two("@2")).is_empty());
        assert_eq!(
            groups(
                "wsh(or_i(thresh(3,pk(@0),s:pk(@1),s:pk(@2),sln:older(9)),and_v(v:pkh(@3),older(20))))"
            ),
            [9]
        );
        // Two waits in one path: the longer counts.
        assert_eq!(
            groups("wsh(or_i(pk(@0),and_v(v:multi(2,@2,@3),and_v(v:older(9),older(20)))))"),
            [20]
        );
        // The same count in units of 512 seconds: a wait in blocks does not open it.
        assert!(
            groups("wsh(or_i(pk(@0),or_i(and_v(v:pkh(@1),older(20)),and_v(v:multi(2,@2,@3),older(4194313)))))")
                .is_empty()
        );
        let owner = ["Owner".to_owned()];
        assert_eq!(
            super::not_signed(&[20], &[9, 21], 20, &owner),
            format!(
                "Not signed. This PSBT can be signed by an heir whose money must rest {}, alone, or by several together, after the money has rested {}, or by a path that spends at any time: Owner. Refugium Wallet cannot sign or broadcast in this version.",
                super::timing::wait_text(20),
                super::timing::wait_text(9)
            )
        );
        // The set must be the same in every descriptor of the wallet, and each must be readable.
        let w = |w: u32| estate(w, 100);
        assert_eq!(rest_waits(&[w(9), w(9)]), [9]);
        assert!(rest_waits(&[w(9), w(20)]).is_empty());
        assert!(rest_waits(&[w(9), "unreadable".to_owned()]).is_empty());
        assert!(rest_waits(&[]).is_empty());
    }
}

#[cfg(test)]
mod day_tests {
    use super::*;
    fn at(when: u64, coins: &[Coin]) -> Rested {
        let times = [
            (8, Some(("a".into(), 1800000000))),
            (9, Some(("b".into(), 1800000600))),
        ]
        .into();
        Rested::by_time(coins, 4254304, 10, when, &times)
    }
    #[test]
    fn pw_day_wait_has_rested() {
        let before = at(1830719999, &[(100, 2)]);
        assert_eq!(
            before.none.as_deref(),
            Some(
                "No sum has rested long enough yet. The first one can be paid from 6 January 2028."
            )
        );
        let now = at(1830720000, &[(100, 2)]);
        assert_eq!(now.sum, 100);
        assert!(now.lines[0].starts_with("Rested long enough: 1 of 1 sums,"));
    }
    #[test]
    fn pw_one_line_a_day() {
        let r = at(1800100000, &[(100, 2), (200, 1)]);
        assert_eq!(r.lines.len(), 2);
        assert!(r.lines.iter().all(|l| l.contains("6 January 2028")));
        assert!(r.lines[1].contains(&sbtc(300)));
    }
}
