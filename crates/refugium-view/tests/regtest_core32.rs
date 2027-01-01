//! Send on Bitcoin Core 32 against Send on Core 31: random payments from one wallet on one chain,
//! built on a node of each. Core 32 makes a version 2 PSBT unless `walletcreatefundedpsbt` is
//! asked for version 0, and Core 31 refuses the parameter, so the two builds send different
//! requests. The transaction must not differ: the same inputs with the same sequence numbers, the
//! same lock time and version, the same outputs and amounts, the same fee, and the same words on
//! the screen. Only the order may differ: Core places the change at random, and the inputs stand in
//! the order the wallet asked for them, which is `listunspent`'s, its own on each node.
//!
//! `#[ignore]`d and outside `scripts/regtest.sh`'s rows, which run one Core. By hand:
//! `RW_BITCOIN_BIN=<31.1 bin> RW_BITCOIN32_BIN=<32.x bin> cargo nextest run --locked
//! -p refugium-view --features refugium-view/test-regtest --test regtest_core32
//! --run-ignored only`. `RW_CORE32_SEED` and `RW_CORE32_CASES` change the draw.
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

mod regtest_support;
mod watch_support;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use miniscript::bitcoin::Psbt;
use mr_codec::api::Network as MrNetwork;
use refugium_node::core::Method;
use refugium_node::node::SystemClock;
use refugium_view::balance::{BalanceModel, ClockTime, RealAddressApi};
use refugium_view::create::SaveResult;
use refugium_view::restore::Step6State;
use refugium_view::send::{self, SendModel, SendView};
use regtest_support::cards::{self, Delta};
use regtest_support::*;

const AT: ClockTime = ClockTime {
    hour: 14,
    minute: 5,
};
/// One key pays any time; three others after a rest of 9 blocks, of 20, or from block `{H}`.
const TEMPLATE: &str = "wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(9)),or_i(and_v(v:pkh(@2),older(20)),and_v(v:pkh(@3),after({H}))))))";

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

fn env(name: &str, default: u64) -> u64 {
    std::env::var(name).map_or(default, |v| v.parse().unwrap())
}

/// Give `to` every block of `from` above its own tip.
fn copy_blocks(from: &Regtest, to: &Regtest) {
    let tip: u64 = from.cli(&["getblockcount"]).parse().unwrap();
    let have: u64 = to.cli(&["getblockcount"]).parse().unwrap();
    for h in have + 1..=tip {
        let hash = from.cli(&["getblockhash", &h.to_string()]);
        let block = from.cli(&["getblock", &hash, "0"]);
        assert_eq!(to.cli(&["submitblock", &block]), "", "block {h}");
    }
    assert_eq!(
        to.cli(&["getbestblockhash"]),
        from.cli(&["getbestblockhash"])
    );
}

struct Side {
    s: Session,
    b: BalanceModel,
}

impl Side {
    fn new(r: &Regtest, card: &cards::Minted, plates: &[&str], checks: &[&str]) -> Side {
        let mut s = Session::with_model(r, watch_support::model(&card.card, plates, checks));
        s.check();
        s.watch_through();
        assert_eq!(s.state(), Step6State::Watching);
        Side {
            s,
            b: BalanceModel::new(),
        }
    }

    fn read(&mut self) {
        let call = self.b.begin_read(&self.s.m, &mut self.s.node).unwrap();
        let mut core = self.s.core(call.values());
        let done =
            refugium_view::balance::run_read(call, core.as_mut(), &SystemClock, &RealAddressApi);
        self.b.finish_read(&mut self.s.node, done, AT);
    }

    fn view(&self, send: &SendModel) -> SendView {
        send.view(&self.b, &self.s.m, &self.s.node, Duration::ZERO)
    }

    fn build(&mut self, send: &mut SendModel) {
        let call = send
            .begin_build(&self.b, &self.s.m, &mut self.s.node)
            .unwrap();
        let mut core = self.s.core(call.values());
        let done = std::thread::scope(|t| {
            std::thread::Builder::new()
                .stack_size(mr_codec::par::STACK_BYTES)
                .spawn_scoped(t, || {
                    send::run_build(call, core.as_mut(), &SystemClock, &RealAddressApi)
                })
                .unwrap()
                .join()
                .unwrap()
        });
        send.finish_build(&mut self.s.node, done);
    }

    fn save(&self, send: &mut SendModel, path: &std::path::Path) -> Psbt {
        let _ = std::fs::remove_file(path);
        assert_eq!(
            send.save(&self.b, &self.s.m, &self.s.node, path, false),
            SaveResult::Saved
        );
        Psbt::deserialize(&std::fs::read(path).unwrap()).unwrap()
    }

    /// The outpoints of the latest funding request, in the order it named them.
    fn asked_inputs(&self) -> Vec<String> {
        let log = self.s.log.lock().unwrap();
        let (_, p) = log
            .iter()
            .rev()
            .find(|(m, _)| *m == Method::WalletCreateFundedPsbt)
            .unwrap();
        p[0]["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| format!("{}:{}", i["txid"].as_str().unwrap(), i["vout"]))
            .collect()
    }

    /// The `psbt_version` of each funding request this side has sent.
    fn asked_versions(&self) -> Vec<Option<u64>> {
        self.s
            .log
            .lock()
            .unwrap()
            .iter()
            .filter(|(m, _)| *m == Method::WalletCreateFundedPsbt)
            .map(|(_, p)| p[0].get("psbt_version").and_then(|v| v.as_u64()))
            .collect()
    }
}

/// What a signer signs: version, lock time, inputs (outpoint, sequence, the output spent) and
/// outputs (script, sats), each as a multiset.
fn signed_over(p: &Psbt) -> (i32, u32, Vec<String>, Vec<(String, u64)>) {
    let tx = &p.unsigned_tx;
    let mut inputs: Vec<String> = tx
        .input
        .iter()
        .zip(&p.inputs)
        .map(|(i, m)| {
            let u = m.witness_utxo.as_ref().unwrap();
            format!(
                "{} seq {:#010x} spends {} of {}",
                i.previous_output,
                i.sequence.0,
                u.value.to_sat(),
                u.script_pubkey.to_hex_string()
            )
        })
        .collect();
    inputs.sort();
    let mut outputs: Vec<(String, u64)> = tx
        .output
        .iter()
        .map(|o| (o.script_pubkey.to_hex_string(), o.value.to_sat()))
        .collect();
    outputs.sort();
    (
        tx.version.0,
        tx.lock_time.to_consensus_u32(),
        inputs,
        outputs,
    )
}

#[test]
#[ignore = "needs Bitcoin Core 31.1 and 32: RW_BITCOIN_BIN and RW_BITCOIN32_BIN"]
fn core32_random_sends_match_core31() {
    let bin32 = PathBuf::from(
        std::env::var_os("RW_BITCOIN32_BIN").expect("RW_BITCOIN32_BIN: a Core 32 bin folder"),
    );
    let old = Regtest::start("core31").expect("RW_BITCOIN_BIN: a Core 31 bin folder");
    old.cli(&["createwallet", "funder"]);
    let miner = old.cli(&["-rpcwallet=funder", "getnewaddress"]);
    old.cli(&["generatetoaddress", "120", &miner]);
    let tip: u32 = old.cli(&["getblockcount"]).parse().unwrap();
    let h = tip + 60;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let card = cards::mint(
        &TEMPLATE.replace("{H}", &h.to_string()),
        4,
        tip,
        u32::try_from(now).unwrap(),
        Delta::Blocks(52_560),
    );
    let mut id = [0u8; 8];
    for (i, b) in id.iter_mut().enumerate() {
        *b = u8::from_str_radix(&card.set_id[2 * i..2 * i + 2], 16).unwrap();
    }
    let keys: Vec<_> = (0..4)
        .map(|i| {
            let path: miniscript::bitcoin::bip32::DerivationPath =
                format!("m/270028'/1'/{i}'").parse().unwrap();
            Some(cards::seed(i).xpub_at(&path, MrNetwork::Signet).unwrap())
        })
        .collect();
    let checks: Vec<String> = mr_codec::render::seat_checks_of(&id, &keys)
        .unwrap()
        .iter()
        .enumerate()
        .map(|(i, v)| format!("@{i}={}{v}", if v.starts_with("sc:") { "" } else { "sc:" }))
        .collect();
    let checks: Vec<&str> = checks.iter().map(String::as_str).collect();
    let plates: Vec<&str> = card.plates.iter().map(String::as_str).collect();

    let seed = env("RW_CORE32_SEED", 0x2026_1231);
    let cases = env("RW_CORE32_CASES", 240);
    let mut rng = Rng(seed);

    let mut a = Side::new(&old, &card, &plates, &checks);
    let descs: Vec<String> =
        a.s.m
            .kept(&a.s.node)
            .unwrap()
            .descriptors
            .iter()
            .map(|d| d.descriptor.clone())
            .collect();
    // Coins of the first member, on its receive and change chains, of several ages.
    for _ in 0..14 {
        let d = &descs[usize::try_from(rng.below(2)).unwrap()];
        let i = rng.below(3);
        let to = mr_codec::export::addresses(d, [i, i], MrNetwork::Regtest).unwrap()[0].clone();
        let sats = 20_000 + rng.below(3_000_000);
        old.cli(&[
            "-rpcwallet=funder",
            "sendtoaddress",
            &to,
            &format!("{}.{:08}", sats / 100_000_000, sats % 100_000_000),
        ]);
        old.cli(&["generatetoaddress", &(1 + rng.below(3)).to_string(), &miner]);
    }
    let payees: Vec<String> = ["legacy", "p2sh-segwit", "bech32", "bech32m"]
        .iter()
        .flat_map(|kind| {
            let old = &old;
            (0..2).map(move |_| old.cli(&["-rpcwallet=funder", "getnewaddress", "", kind]))
        })
        .collect();

    let new = Regtest::start_bare(bin32, "core32");
    copy_blocks(&old, &new);
    let mut b = Side::new(&new, &card, &plates, &checks);
    assert!(a.s.node.version().unwrap() < 320_000, "RW_BITCOIN_BIN");
    assert!(b.s.node.version().unwrap() >= 320_000, "RW_BITCOIN32_BIN");

    let folder = dir("core32-psbt");
    let (mut built, mut refused, mut most_inputs) = (0u64, 0u64, 0usize);
    let mut sequences = BTreeSet::new();
    let mut lock_times = BTreeSet::new();
    let mut output_counts = BTreeSet::new();
    for case in 0..cases {
        if case == cases / 2 {
            // Past the date: the lock time of a payment becomes a height.
            let tip: u64 = old.cli(&["getblockcount"]).parse().unwrap();
            let more = u64::from(h).saturating_sub(tip) + 2;
            old.cli(&["generatetoaddress", &more.to_string(), &miner]);
            copy_blocks(&old, &new);
        }
        if case == 0 || case == cases / 2 {
            a.read();
            b.read();
        }
        let (mut sa, mut sb) = (SendModel::new(), SendModel::new());
        let va = a.view(&sa);
        assert!(va.gate.enabled, "{:?}", va.lines);
        assert_eq!(va.from, b.view(&sb).from, "case {case}");
        let open: Vec<usize> = (0..va.from.len())
            .filter(|i| va.from[*i].selectable)
            .collect();
        let i = open[usize::try_from(rng.below(open.len() as u64)).unwrap()];
        assert!(sa.choose_from(&a.b, &a.s.m, &a.s.node, i));
        assert!(sb.choose_from(&b.b, &b.s.m, &b.s.node, i));
        let signers = a.view(&sa).signers.map_or(0, |s| s.choices.len());
        if signers > 1 {
            let c = usize::try_from(rng.below(signers as u64)).unwrap();
            assert_eq!(
                sa.choose_signer(&a.b, &a.s.m, &a.s.node, c),
                sb.choose_signer(&b.b, &b.s.m, &b.s.node, c),
                "case {case}"
            );
        }
        let to = &payees[usize::try_from(rng.below(payees.len() as u64)).unwrap()];
        let everything = rng.below(4) == 0;
        let sats = match rng.below(3) {
            0 => 600 + rng.below(50_000),
            1 => 600 + rng.below(va.from[i].confirmed),
            _ => va.from[i]
                .confirmed
                .saturating_sub(rng.below(20_000))
                .max(600),
        };
        let fee = if rng.below(3) == 0 {
            format!("{}.{:03}", 1 + rng.below(40), rng.below(1000))
        } else {
            (1 + rng.below(60)).to_string()
        };
        for send in [&mut sa, &mut sb] {
            send.edit_pay_to(to);
            if everything {
                send.set_everything(true);
            } else {
                send.edit_amount(&format!("{}.{:08}", sats / 100_000_000, sats % 100_000_000));
            }
            send.edit_fee(&fee);
        }
        let what = format!("seed {seed} case {case}: {everything} {sats} sat at {fee}");
        let (va, vb) = (a.view(&sa), b.view(&sb));
        assert_eq!(va.build, vb.build, "{what}");
        if !va.build.enabled {
            refused += 1;
            continue;
        }
        a.build(&mut sa);
        b.build(&mut sb);
        let (va, vb) = (a.view(&sa), b.view(&sb));
        assert_eq!(va.result, vb.result, "{what}");
        assert_eq!(va.review.is_some(), vb.review.is_some(), "{what}");
        let (Some(ra), Some(rb)) = (va.review, vb.review) else {
            refused += 1;
            continue;
        };
        built += 1;
        assert_eq!(
            (ra.inputs, ra.inputs_sum, ra.fee),
            (rb.inputs, rb.inputs_sum, rb.fee),
            "{what}"
        );
        let shown = |r: &send::Review| {
            let mut o: Vec<(String, u64, bool)> = r
                .outputs
                .iter()
                .map(|o| (o.address.clone(), o.sats, o.change))
                .collect();
            o.sort();
            o
        };
        assert_eq!(shown(&ra), shown(&rb), "{what}");
        let pa = a.save(&mut sa, &folder.join("31.psbt"));
        let pb = b.save(&mut sb, &folder.join("32.psbt"));
        assert_eq!((pa.version, pb.version), (0, 0), "{what}");
        assert_eq!(signed_over(&pa), signed_over(&pb), "{what}");
        for (side, p) in [(&a, &pa), (&b, &pb)] {
            let got: Vec<String> = p
                .unsigned_tx
                .input
                .iter()
                .map(|i| i.previous_output.to_string())
                .collect();
            assert_eq!(got, side.asked_inputs(), "{what}");
        }
        most_inputs = most_inputs.max(pa.unsigned_tx.input.len());
        sequences.extend(pa.unsigned_tx.input.iter().map(|i| i.sequence.0));
        lock_times.insert(pa.unsigned_tx.lock_time.to_consensus_u32());
        output_counts.insert(pa.unsigned_tx.output.len());
    }
    eprintln!(
        "core32: seed {seed}, {cases} cases, {built} built on both, {refused} refused on both; up to {most_inputs} inputs, sequences {sequences:?}, lock times {lock_times:?}, output counts {output_counts:?}"
    );
    assert!(built >= cases / 3, "{built} of {cases}");
    assert!(sequences.len() >= 3, "{sequences:?}");
    assert!(lock_times.len() >= 2, "{lock_times:?}");
    assert!(output_counts.len() >= 2, "{output_counts:?}");
    let asked = a.asked_versions();
    assert!(!asked.is_empty() && asked.iter().all(Option::is_none));
    let asked = b.asked_versions();
    assert!(!asked.is_empty() && asked.iter().all(|v| *v == Some(0)));
}
