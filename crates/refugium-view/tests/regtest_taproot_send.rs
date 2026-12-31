//! Taproot payments signed and checked by isolated Bitcoin Core nodes.
#![allow(clippy::unwrap_used, dead_code)]

mod regtest_support;
mod watch_support;

include!("regtest_support/heir.rs");

const P1: &str = "tr(UNSPENDABLE(liana),{pk(@0),and_v(v:pk(@1),after({H}))})";
const P2: &str =
    "tr(UNSPENDABLE(liana),{thresh(2,pk(@0),s:pk(@1),s:pk(@2)),and_v(v:pk(@3),after({H}))})";
const P3: &str = "tr(UNSPENDABLE(liana),{thresh(3,pk(@0),s:pk(@1),s:pk(@2),s:pk(@3),s:pk(@4)),{and_v(v:pk(@5),older(144)),and_v(v:pk(@6),after({H}))}})";

#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_tr_solo() {
    date_heir_pays("tr-solo", P1, 2, 1, &[0]);
}

#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_tr_2of3() {
    date_heir_pays("tr-2of3", P2, 4, 3, &[0, 1]);
}

#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_tr_3of5() {
    date_heir_pays("tr-3of5", P3, 7, 6, &[0, 1, 2]);
}

/// Compare the actual chooser, including the available amount and prompt text.
#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_tr_rest_answers() {
    let mut expected = None;
    for (name, template) in [("wsh-answers", ESTATE), ("tr-answers", P3)] {
        let Some(mut f) = Fx::new(
            name,
            &template.replace("older(144)", "older(20)"),
            7,
            Delta::Blocks(DELTA),
        ) else {
            return;
        };
        f.fund("0.00100000");
        f.mine(19);
        f.read();
        let mut send = SendModel::new();
        let i = f
            .view(&send)
            .from
            .iter()
            .position(|m| m.label.starts_with(ALL))
            .unwrap();
        assert!(send.choose_from(&f.b, &f.s.m, &f.s.node, i));
        let chooser = f.view(&send).signers.unwrap();
        assert_eq!(chooser.choices.len(), 2);
        if template == ESTATE {
            expected = Some(chooser);
        } else {
            assert_eq!(Some(chooser), expected);
        }
    }
}

#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_tr_rest_heir_pays() {
    let Some(mut f) = Fx::new("tr-rest", P3, 7, Delta::Blocks(DELTA)) else {
        return;
    };
    f.fund("0.00100000");
    f.mine(143);
    f.read();
    let (mut send, v) = f.send_as(ALL, 1, None);
    assert!(v.review.is_some(), "{v:#?}");
    let psbt = f.save(&mut send, "tr-rest");
    let tx = f.decode(&psbt)["tx"].clone();
    assert_eq!((&tx["version"], &tx["locktime"]), (&json!(2), &json!(0)));
    assert_eq!(tx["vin"][0]["sequence"], json!(144));
    assert!(f.sign(&psbt, &[6], "date").is_none());
    let hex = f.sign(&psbt, &[5], "rest").unwrap();
    assert_eq!(f.refused(&hex), None);
}

#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_tr_change_is_known() {
    for (template, seats, quorum, leaves) in [(P1, 2, 1, 2), (P2, 4, 2, 2), (P3, 7, 3, 3)] {
        let name = format!("tr-change-{seats}");
        let Some(mut f) = Fx::new(&name, template, seats, Delta::Blocks(DELTA)) else {
            return;
        };
        f.fund("0.00100000");
        f.read();
        let (mut send, v) = f.send(ALL, Some("0.0004"));
        let review = v.review.unwrap();
        let (index, change) = review
            .outputs
            .iter()
            .enumerate()
            .find(|(_, o)| o.change)
            .unwrap();
        let psbt = f.save(&mut send, &name);
        let output = &f.decode(&psbt)["outputs"][index];
        assert_eq!(output["taproot_internal_key"].as_str().unwrap().len(), 64);
        assert_eq!(output["taproot_tree"].as_array().unwrap().len(), leaves);
        assert_eq!(
            output["taproot_bip32_derivs"].as_array().unwrap().len(),
            seats + 1
        );
        let hex = f
            .sign(&psbt, &(0..quorum).collect::<Vec<_>>(), "owners")
            .unwrap();
        f.r.cli(&["sendrawtransaction", &hex]);
        f.mine(1);
        f.read();
        assert_eq!(
            f.b.balance(&f.s.m, &f.s.node, Duration::ZERO)
                .sums
                .unwrap()
                .confirmed,
            change.sats
        );
    }
}

#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_tr_sweeps() {
    use refugium_view::action::{ActionKind, ActionModel, run_continue};
    let mut disabled = None;
    for (name, template) in [("wsh-date", FAMILY), ("tr-date", P2)] {
        let Some(mut f) = Fx::new(name, template, 4, Delta::Blocks(DELTA)) else {
            return;
        };
        f.fund("0.00100000");
        f.read();
        let refresh =
            f.b.wallet_actions(&f.s.m, &f.s.node, 0, 0, "Family")
                .controls
                .into_iter()
                .find(|c| c.label == "Refresh the wait")
                .unwrap();
        assert!(!refresh.enabled && !refresh.line.is_empty());
        if template == FAMILY {
            disabled = Some(refresh);
            continue;
        }
        assert_eq!(Some(refresh), disabled);
        f.signer(&[0, 1], "today");
        f.signer(&[3], "later");
        sweep(&mut f, ActionKind::Move, 0);
    }
    let wait = "tr(UNSPENDABLE(liana),{thresh(2,pk(@0),s:pk(@1),s:pk(@2)),{and_v(v:pk(@3),older(20)),and_v(v:pk(@4),after({H}))}})";
    let Some(mut f) = Fx::with_row(
        "tr-sweeps",
        wait,
        5,
        Delta::Blocks(DELTA),
        Some(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/support/tr-sweep.rows"
        )),
    ) else {
        return;
    };
    f.fund("0.00100000");
    f.mine(20);
    let variant = f
        .descs()
        .iter()
        .position(|d| !d.change && d.label.starts_with("member (0, 1) "))
        .expect("slot 1");
    f.r.cli(&[
        "-rpcwallet=funder",
        "sendtoaddress",
        &f.addr(variant, 0),
        "0.00200000",
    ]);
    f.mine(1);
    f.read();
    f.signer(&[0, 1], "today");
    f.signer(&[4], "later");
    f.signer(&[3], "rest");
    sweep(&mut f, ActionKind::MoveIn { slot: 1 }, 1);
    let (mut before, _) = f.send_as(ALL, 1, None);
    let old = f.save(&mut before, "tr-before-refresh");
    let spending = f.signed_by("rest", &old).unwrap();
    assert_eq!(f.refused(&spending), None);
    let fresh = sweep(&mut f, ActionKind::Refresh, 2);
    f.r.cli(&["sendrawtransaction", &fresh]);
    f.mine(1);
    f.read();
    let mut send = SendModel::new();
    let i = f
        .view(&send)
        .from
        .iter()
        .position(|m| m.label.starts_with(ALL))
        .unwrap();
    assert!(send.choose_from(&f.b, &f.s.m, &f.s.node, i));
    assert!(!send.choose_signer(&f.b, &f.s.m, &f.s.node, 1));
    f.mine(19);
    f.read();
    let (mut after, _) = f.send_as(ALL, 1, None);
    let renewed = f.save(&mut after, "tr-after-refresh");
    let spending = f.signed_by("rest", &renewed).unwrap();
    assert_eq!(f.refused(&spending), None);

    fn sweep(f: &mut Fx, kind: ActionKind, i: usize) -> String {
        let mut a = ActionModel::new();
        a.open(kind, 0, 0);
        a.edit_fee("2");
        let s = &mut f.s;
        if let Some(block) = a.view(&f.b, &s.m, &s.node).unwrap().block {
            if block.sentence.is_some() {
                a.edit_sentence("I know my heir can spend this immediately");
            }
            if block.tick.is_some() {
                a.set_tick(true);
            }
        }
        let call = a
            .begin_continue(&f.b, &s.m, &mut s.node)
            .unwrap_or_else(|e| panic!("{kind:?}: {e:?} {:?}", a.view(&f.b, &s.m, &s.node)));
        let mut core = s.core(call.values());
        let done = std::thread::scope(|t| {
            std::thread::Builder::new()
                .stack_size(mr_codec::par::STACK_BYTES)
                .spawn_scoped(t, || {
                    run_continue(call, core.as_mut(), &SystemClock, &RealAddressApi)
                })
                .unwrap()
                .join()
                .unwrap()
        });
        a.finish_continue(&mut f.b, &s.m, &mut s.node, done);
        assert!(a.at_step2(), "{kind:?} {:?}", a.view(&f.b, &s.m, &s.node));
        let path = dir(&format!("tr-sweep-{i}")).join("unsigned.psbt");
        assert_eq!(a.save(&path, false), SaveResult::Saved);
        let psbt = base64::engine::general_purpose::STANDARD.encode(std::fs::read(path).unwrap());
        assert!(f.signed_by("later", &psbt).is_none());
        if i > 0 {
            assert!(f.signed_by("rest", &psbt).is_none());
        }
        let hex = f.signed_by("today", &psbt).unwrap();
        assert_eq!(f.refused(&hex), None);
        hex
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lock {
    Today,
    Date,
    Wait(u32),
}

/// Each entry is one minimal set of signers. Build this independently of
/// the wallet's policy reader and Core's descriptor analysis.
struct Draw {
    template: String,
    seats: usize,
    signers: Vec<(Vec<usize>, Lock)>,
}

fn draw(seed: &mut u64) -> Draw {
    let mut pick = |n: u64| {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        *seed % n
    };
    let key = pick(2) == 1;
    let mut signers = Vec::new();
    let mut seats = usize::from(key);
    let internal = if key {
        signers.push((vec![0], Lock::Today));
        "@0"
    } else {
        "UNSPENDABLE(liana)"
    };
    let mut tree = String::new();
    for i in 0..=pick(4) {
        let a = seats;
        let b = a + 1;
        let c = b + 1;
        seats += 1;
        let kind = pick(if !key && i == 0 { 4 } else { 6 });
        let leaf = match kind {
            0 => {
                signers.push((vec![a], Lock::Today));
                format!("pk(@{a})")
            }
            1 | 2 => {
                seats += 2;
                for pair in [[a, b], [b, c], [a, c]] {
                    signers.push((pair.to_vec(), Lock::Today));
                }
                if kind == 1 {
                    format!("thresh(2,pk(@{a}),s:pk(@{b}),s:pk(@{c}))")
                } else {
                    format!("multi_a(2,@{a},@{b},@{c})")
                }
            }
            3 => {
                seats += 1;
                signers.push((vec![a], Lock::Today));
                signers.push((vec![b], Lock::Date));
                format!("or_d(pk(@{a}),and_v(v:pk(@{b}),after({{H}})))")
            }
            4 => {
                signers.push((vec![a], Lock::Date));
                format!("and_v(v:pk(@{a}),after({{H}}))")
            }
            _ => {
                let w = u32::try_from(1 + pick(25)).unwrap();
                signers.push((vec![a], Lock::Wait(w)));
                format!("and_v(v:pk(@{a}),older({w}))")
            }
        };
        tree = if i == 0 {
            leaf
        } else {
            format!("{{{tree},{leaf}}}")
        };
    }
    Draw {
        template: format!("tr({internal},{tree})"),
        seats,
        signers,
    }
}

#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_tr_random_shapes() {
    use bitcoin::{
        Amount, Transaction,
        consensus::encode::{deserialize_hex, serialize},
    };
    use refugium_node::core::Method;
    let mut seed = 1225;
    let (mut payments, mut accepted, mut closed) = (0, 0, 0);
    for i in 0..30 {
        let d = draw(&mut seed);
        eprintln!("seed 1225 case {i}: {}", d.template);
        let dated = d.signers.iter().any(|(_, l)| *l == Lock::Date);
        let delta = if dated {
            Delta::Blocks(DELTA)
        } else {
            Delta::None
        };
        let Some(mut f) = Fx::new(&format!("tr-random-{i}"), &d.template, d.seats, delta) else {
            return;
        };
        f.fund("0.00100000");
        f.mine(25);
        let mut waits: Vec<_> = d
            .signers
            .iter()
            .filter_map(|(_, l)| match l {
                Lock::Wait(w) => Some(*w),
                _ => None,
            })
            .collect();
        waits.sort_unstable();
        waits.dedup();
        waits.insert(0, 0);
        for (j, (keys, _)) in d.signers.iter().enumerate() {
            f.signer_for(keys, &format!("set{j}"), 1);
        }
        for reached in [false, true].into_iter().take(1 + usize::from(dated)) {
            if reached {
                f.mine_to(f.h0.into());
            }
            f.read();
            for (answer, &wait) in waits.iter().enumerate() {
                f.s.log.lock().unwrap().clear();
                let (mut send, v) = f.send_as(ALL, answer, None);
                assert_eq!(
                    v.signers.as_ref().map_or(1, |s| s.choices.len()),
                    waits.len()
                );
                let review = v.review.unwrap_or_else(|| panic!("{:?}", v.result));
                let weight =
                    f.s.log
                        .lock()
                        .unwrap()
                        .iter()
                        .rev()
                        .find(|(m, _)| *m == Method::WalletCreateFundedPsbt)
                        .unwrap()
                        .1[0]["inputs"][0]["weight"]
                        .as_u64()
                        .unwrap();
                let psbt = f.save(&mut send, &format!("tr-draw-{i}-{reached}-{answer}"));
                let decoded = f.decode(&psbt);
                if wait > 0 {
                    assert_eq!(decoded["tx"]["vin"][0]["sequence"], wait);
                }
                let h = if reached && wait == 0 { f.h0 } else { 0 };
                assert_eq!(decoded["tx"]["locktime"], h);
                payments += 1;
                for (j, (keys, l)) in d.signers.iter().enumerate() {
                    let open = match l {
                        Lock::Today => true,
                        Lock::Date => h > 0,
                        Lock::Wait(w) => wait >= *w,
                    };
                    let signed = f.signed_by(&format!("set{j}"), &psbt);
                    assert_eq!(signed.is_some(), open, "{keys:?} {l:?} h={h} w={wait}");
                    let Some(hex) = signed else {
                        closed += 1;
                        continue;
                    };
                    let tx: Transaction = deserialize_hex(&hex).unwrap();
                    assert_eq!(tx.input.len(), 1);
                    let actual = 164 + serialize(&tx.input[0].witness).len();
                    assert!(actual as u64 <= weight, "{actual} > {weight}");
                    let result: Value = serde_json::from_str(
                        &f.r.cli(&["testmempoolaccept", &json!([hex]).to_string()]),
                    )
                    .unwrap();
                    let row = &result[0];
                    assert_eq!(row["allowed"], true, "{row}");
                    let size = row["vsize"].as_u64().unwrap();
                    // The fixture funds one 100,000 sat coin. Keep the fee calculation
                    // integral even when serde_json prints Core's decimal in e-notation.
                    let fee = 100_000 - tx.output.iter().map(|o| o.value.to_sat()).sum::<u64>();
                    assert_eq!(row["fees"]["base"], json!(Amount::from_sat(fee).to_btc()));
                    assert_eq!(fee, review.fee);
                    assert_eq!(size, tx.vsize() as u64);
                    assert!(fee >= 2 * size);
                    accepted += 1;
                }
            }
        }
    }
    eprintln!("seed 1225, 30 wallets, {payments} payments, {accepted} accepted, {closed} closed");
}
