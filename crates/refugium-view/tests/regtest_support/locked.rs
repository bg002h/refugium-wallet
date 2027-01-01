//! Compare the first offer with independent signed transaction admission on an isolated chain.
use super::*;

fn mtp(f: &Fx) -> u64 {
    let v: Value = serde_json::from_str(&f.r.cli(&["getblockchaininfo"])).unwrap();
    v["mediantime"].as_u64().unwrap()
}
fn clock(f: &Fx, t: u64) {
    f.r.cli(&["setmocktime", &t.to_string()]);
    f.mine(6);
    assert_eq!(mtp(f), t);
}
fn offered(f: &mut Fx) -> bool {
    f.read();
    let v = f.view(&SendModel::new());
    let item = v.from.iter().find(|i| i.label.starts_with(ALL)).unwrap();
    item.selectable
}
fn run_case(row: usize, id: &str, h: u64, w: u64, offset: u64, units: u64, change: bool) {
    let midnight = (unix() / 86400 + 2) * 86400;
    let raw = midnight + offset;
    let timed = (1 << 22) + units;
    let (shape, seats, sign, seq, lock, delta) = match row {
        0 => (
            format!(
                "or_i(and_v(v:pkh(@0),after({h})),and_v(v:pkh(@1),after({})))",
                h + 100
            ),
            2,
            vec![0],
            0,
            h,
            Delta::Blocks(DELTA),
        ),
        1 => (
            format!("and_v(v:pkh(@0),after({raw}))"),
            1,
            vec![0],
            0,
            raw,
            Delta::Seconds(31536000),
        ),
        2 => (
            format!(
                "or_i(and_v(v:pkh(@0),older({w})),and_v(v:pkh(@1),older({})))",
                w + 10
            ),
            2,
            vec![0],
            w,
            0,
            Delta::None,
        ),
        3 => (
            format!("and_v(v:pkh(@0),and_v(v:older({w}),after({h})))"),
            1,
            vec![0],
            w,
            h,
            Delta::Blocks(DELTA),
        ),
        4 => (
            format!("and_v(v:multi(2,@0,@1),after({h}))"),
            2,
            vec![0, 1],
            0,
            h,
            Delta::Blocks(DELTA),
        ),
        5 => (
            format!("or_i(and_v(v:pkh(@0),after({h})),and_v(v:pkh(@1),after({raw})))"),
            2,
            vec![0],
            0,
            h,
            Delta::Both(DELTA, 31536000),
        ),
        6 => (
            format!("or_i(and_v(v:pkh(@0),older({w})),and_v(v:pkh(@1),after({h})))"),
            2,
            vec![0],
            w,
            0,
            Delta::Blocks(DELTA),
        ),
        _ => (
            format!("and_v(v:pkh(@0),older({timed}))"),
            1,
            vec![0],
            timed,
            0,
            Delta::None,
        ),
    };
    eprintln!("{id} row {row} wsh({shape})");
    let Some(mut f) = Fx::new(id, &format!("wsh({shape})"), seats, delta) else {
        return;
    };
    let parent = mtp(&f);
    f.fund("0.00100000");
    let block = f.tip();
    let by_time = row == 1 || row == 7;
    let first = match row {
        1 => raw + 1,
        7 => parent + units * 512,
        _ => lock.max(block + seq.saturating_sub(1)),
    };
    let expected = if row == 1 {
        raw.div_ceil(86400) * 86400 + 1
    } else {
        first
    };
    let mut checkpoints = vec![];
    for at in [first - 1, first, expected - 1, expected] {
        if checkpoints.last().is_some_and(|(t, _, _)| *t >= at) {
            continue;
        }
        if by_time {
            clock(&f, at)
        } else {
            f.mine_to(at);
            assert_eq!(f.tip(), at)
        }
        let on = offered(&mut f);
        assert_eq!(on, at >= expected, "{id} offered at {at}");
        checkpoints.push((at, f.r.cli(&["getbestblockhash"]), on));
    }
    let (mut send, v) = f.send_as(ALL, usize::from(row == 6), change.then_some("0.00050000"));
    let review = v.review.unwrap_or_else(|| panic!("{id} {:?}", v.result));
    let psbt = f.save(&mut send, id);
    f.signer_for(&sign, "holder", 2);
    let hex = f
        .signed_by("holder", &psbt)
        .unwrap_or_else(|| panic!("{id}: holder did not sign the saved payment"));
    let tx: bitcoin::Transaction = bitcoin::consensus::encode::deserialize_hex(&hex).unwrap();
    assert_eq!(u64::from(tx.lock_time.to_consensus_u32()), lock);
    if seq > 0 {
        assert_eq!(u64::from(tx.input[0].sequence.0), seq)
    }
    assert_eq!(
        review.fee,
        100000 - tx.output.iter().map(|o| o.value.to_sat()).sum::<u64>()
    );
    let mut accepted = None;
    let mut invalid = Vec::new();
    for (at, hash, _) in checkpoints.iter().rev() {
        while f.r.cli(&["getbestblockhash"]) != *hash {
            let tip = f.r.cli(&["getbestblockhash"]);
            assert!(invalid.len() < 24);
            f.r.cli(&["invalidateblock", &tip]);
            invalid.push(tip);
        }
        let refusal = f.refused(&hex);
        if *at >= first {
            assert_eq!(refusal, None);
            accepted = Some(*at)
        } else {
            assert_eq!(
                refusal.as_deref(),
                Some(if lock == 0 {
                    "non-BIP68-final"
                } else {
                    "non-final"
                })
            );
        }
    }
    for hash in invalid.iter().rev() {
        f.r.cli(&["reconsiderblock", hash]);
    }
    let accepted = accepted.unwrap();
    let offer = checkpoints.iter().find(|(_, _, on)| *on).unwrap().0;
    eprintln!(
        "{id} Core={accepted} Send={offer} unit={}",
        if by_time { "MTP" } else { "height" }
    );
    assert_eq!(offer.checked_sub(accepted), Some(expected - first));
    if !change {
        return;
    }
    let change_addr = f.addr(1, 0);
    let change_script = change_addr
        .parse::<bitcoin::Address<_>>()
        .unwrap()
        .assume_checked()
        .script_pubkey();
    assert!(tx.output.iter().any(|o| o.script_pubkey == change_script));
    f.mine_it(&hex).unwrap();
    if seq > 0 {
        assert!(!offered(&mut f));
        f.mine(u32::try_from(seq - 1).unwrap());
    }
    assert!(offered(&mut f));
    let (mut second, _) = f.send_as(ALL, usize::from(row == 6), None);
    let bytes = f.save(&mut second, &format!("{id}-change"));
    let next = f.signed_by("holder", &bytes).unwrap();
    assert_eq!(f.refused(&next), None);
    if seq > 0 {
        let last = f.r.cli(&["getbestblockhash"]);
        f.r.cli(&["invalidateblock", &last]);
        assert_eq!(f.refused(&next).as_deref(), Some("non-BIP68-final"));
    }
}
#[test]
#[ignore = "needs Bitcoin Core 31.1"]
fn regtest_lw_every_shape() {
    for row in 0..7 {
        run_case(row, &format!("lw-{row}"), 321, 12, 0, 0, true);
    }
}
#[test]
#[ignore = "needs Bitcoin Core 31.1"]
fn regtest_lw_random() {
    let mut rng = Rng(21012027);
    for n in 0..16 {
        let row = n % 8;
        run_case(
            row,
            &format!("lw-draw-{n}"),
            300 + rng.below(100),
            10 + rng.below(50),
            1 + rng.below(86398),
            5 + rng.below(60),
            false,
        );
    }
}
