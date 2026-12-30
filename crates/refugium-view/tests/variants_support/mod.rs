//! Shared fixtures of the S-8 variants move-in rows (`variants_move_in.rs`, `regtest_variants.rs`):
//! a restore set with wallet (0, e) and its variants watched, a read with amounts of scripted
//! `listunspent` entries, a recording stand-in for mr's `api::address` and
//! `api::first_receivable_epoch`, and the scripted Core of a Continue.
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

use std::sync::{Arc, Mutex};

use mr_codec::api::{Io, Network, Outcome as MrOutcome, WatchDescriptor};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::Node;
use refugium_view::action::{ActionKind, ActionModel, ActionView};
use refugium_view::balance::{AddressApi, BalanceModel, FirstEpoch};
use refugium_view::create::Gate;
use refugium_view::restore::RestoreModel;
use serde_json::json;

use crate::balance_support::*;
use crate::send_support;
use crate::watch_support::*;

pub const TARGET: &str = "tb1qf3f520p8v7zpvwc4874dk46puksur7zfwwy37tux8qm3jujq70dq58e7hh";
/// The tip every fixture reads (`TIP_HEIGHT` of the watch support).
pub const TIP: u64 = TIP_HEIGHT;

/// One `api::address` request seen: epoch, slot, shape, change, `min_lead`, `accept_deadline`.
pub type Sent = (u64, usize, Option<usize>, bool, u32, bool);

/// A stand-in for `api::first_receivable_epoch` (answering from `ask`) and `api::address`
/// (handing out [`TARGET`]).
#[derive(Clone)]
pub struct FakeApi {
    pub ask: Arc<Mutex<(FirstEpoch, FirstEpoch)>>,
    pub sent: Arc<Mutex<Vec<Sent>>>,
    pub epoch_calls: Arc<Mutex<usize>>,
    pub warnings: Vec<String>,
}

impl FakeApi {
    pub fn new(d: FirstEpoch, o: FirstEpoch) -> Self {
        FakeApi {
            ask: Arc::new(Mutex::new((d, o))),
            sent: Arc::default(),
            epoch_calls: Arc::default(),
            warnings: Vec::new(),
        }
    }
    pub fn set(&self, d: FirstEpoch, o: FirstEpoch) {
        *self.ask.lock().unwrap() = (d, o);
    }
    pub fn sent(&self) -> Vec<Sent> {
        self.sent.lock().unwrap().clone()
    }
}

impl AddressApi for FakeApi {
    fn address(
        &self,
        req: mr_codec::api::AddressRequest,
        _: Network,
        _: &mut dyn Io,
    ) -> MrOutcome<Option<String>> {
        self.sent.lock().unwrap().push((
            req.epoch,
            req.slot,
            req.shape,
            req.change,
            req.guards.min_lead,
            req.guards.accept_deadline,
        ));
        let mut out = MrOutcome {
            report: Default::default(),
            result: Ok((0, Some(TARGET.to_owned()))),
        };
        out.report.warnings.extend(self.warnings.iter().cloned());
        out
    }
    fn first_receivable_epoch(
        &self,
        req: mr_codec::api::FirstReceivableEpochRequest,
        _: Network,
        _: &mut dyn Io,
    ) -> FirstEpoch {
        *self.epoch_calls.lock().unwrap() += 1;
        let a = self.ask.lock().unwrap();
        if req.min_lead == 180 {
            a.0.clone()
        } else {
            a.1.clone()
        }
    }
}

/// One variant (0, e, slot): its label's spending paths and its counted outputs
/// (Core amount text, confirmations).
#[derive(Clone)]
pub struct VSpec {
    pub slot: u64,
    pub paths: String,
    pub coins: Vec<(String, u64)>,
}

/// What a fixture holds.
#[derive(Clone)]
pub struct Spec {
    pub e: u64,
    pub main_paths: String,
    pub main_coins: Vec<(String, u64)>,
    pub variants: Vec<VSpec>,
    pub d: FirstEpoch,
    pub o: FirstEpoch,
    /// Outputs of the variants' change chains: (slot, amount, confirmations).
    pub change_coins: Vec<(u64, String, u64)>,
    /// Variant 1's receive descriptor is a real one ([`REAL_DESC`]), so step 1 can estimate a fee.
    pub real: bool,
}

/// What a Continue's script goes through after the tip: the outputs, the move set, the decoded
/// outputs.
pub type Through<'a> = Option<(&'a [String], &'a [(u64, u64)], &'a [(&'a str, String)])>;

/// A real `wsh(` descriptor with an any-time path (its size is estimated by step 1).
pub const REAL_DESC: &str = "wsh(or_d(pk([9a6a2580/270028h/1h/0h/1/0]033919738faf405d3dd9906ede0a0b13942aa5e6ba1ce9906a5dd4b4cc08b24d98),and_v(v:pkh([5d388376/270028h/1h/1h/1/0]037aaef61941a909ec503895dcfd334918ae62138361f3224d328348c0bc06de18),after(1260000))))#shklljz2";

pub const MAIN_52: &str = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks";
pub const VAR_26: &str = "@0 any time; @1 each UTXO's confirmation + 26,280 blocks";

pub fn coins(list: &[(&str, u64)]) -> Vec<(String, u64)> {
    list.iter().map(|(a, c)| ((*a).to_owned(), *c)).collect()
}

pub fn vspec(slot: u64, paths: &str, list: &[(&str, u64)]) -> VSpec {
    VSpec {
        slot,
        paths: paths.to_owned(),
        coins: coins(list),
    }
}

impl Spec {
    /// Wallet (0, e) with `main_paths` and no coins; `d` and `o` as the kind `kind` needs:
    /// "open" (d = e + 2, o = e + 1), "lead" (d = e + 1, o = e), "deposits" (d = e, o = e).
    pub fn kind(e: u64, kind: &str, main_paths: &str) -> Spec {
        let (d, o) = match kind {
            "open" => (e + 2, e + 1),
            "lead" => (e + 1, e),
            _ => (e, e),
        };
        Spec {
            e,
            main_paths: main_paths.to_owned(),
            main_coins: Vec::new(),
            variants: Vec::new(),
            d: FirstEpoch::Epoch(d),
            o: FirstEpoch::Epoch(o),
            change_coins: Vec::new(),
            real: false,
        }
    }
    /// Variant 1's receive descriptor is [`REAL_DESC`].
    pub fn with_real(mut self) -> Spec {
        self.real = true;
        self
    }
    pub fn with_main(mut self, list: &[(&str, u64)]) -> Spec {
        self.main_coins = coins(list);
        self
    }
    pub fn with_variant(mut self, slot: u64, paths: &str, list: &[(&str, u64)]) -> Spec {
        self.variants.push(vspec(slot, paths, list));
        self
    }
}

/// Wallet (0, e)'s receive and change descriptors: label `member (e, 0) ...`.
pub fn main_descs(e: u64, paths: &str) -> Vec<WatchDescriptor> {
    let label = format!(
        "member ({e}, 0) [card 0011aabb]: chain 0, change chain 1; {paths}; shape 0 (id 01020300)"
    );
    vec![
        send_support::wd(&label, &format!("wsh(k0e{e})#aaaaaaaa"), false),
        send_support::wd("", &format!("wsh(k0e{e}c)#aaaaaaab"), true),
    ]
}

/// Variant (0, e, s)'s receive and change descriptors.
pub fn variant_descs(e: u64, s: u64, paths: &str, real: bool) -> Vec<WatchDescriptor> {
    assert!(s >= 1, "variant fixture requires a positive slot");
    // mr writes `; row: <row>` into the label of every slot above 0.
    let label = format!(
        "member ({e}, {s}) [card 0011aabb]: chain 0, change chain 1; {paths}; row: keep keep; shape 0 (id 01020300)"
    );
    let receive = if real && s == 1 {
        REAL_DESC.to_owned()
    } else {
        format!("wsh(k0e{e}v{s})#aaaaaaaa")
    };
    vec![
        send_support::wd(&label, &receive, false),
        send_support::wd("", &format!("wsh(k0e{e}v{s}c)#aaaaaaab"), true),
    ]
}

pub fn main_parent(e: u64) -> String {
    format!("wsh(k0e{e})#aaaaaaaa")
}
pub fn var_parent(e: u64, s: u64, real: bool) -> String {
    if real && s == 1 {
        REAL_DESC.to_owned()
    } else {
        format!("wsh(k0e{e}v{s})#aaaaaaaa")
    }
}
pub fn var_change_parent(e: u64, s: u64) -> String {
    format!("wsh(k0e{e}v{s}c)#aaaaaaab")
}

/// The scripted `listunspent` entries of `s`, numbered from 1: the Main wallet's first, then each
/// variant's receive-chain coins, then the variants' change-chain coins.
pub fn outputs_of(s: &Spec) -> Vec<String> {
    let mut outs = Vec::new();
    let mut n = 0u64;
    let mut add = |amount: &str, conf: u64, parent: &str| {
        n += 1;
        outs.push(send_support::out(n, 0, amount, conf, &[parent]));
    };
    for (a, c) in &s.main_coins {
        add(a, *c, &main_parent(s.e));
    }
    for v in &s.variants {
        for (a, c) in &v.coins {
            add(a, *c, &var_parent(s.e, v.slot, s.real));
        }
    }
    for (slot, a, c) in &s.change_coins {
        add(a, *c, &var_change_parent(s.e, *slot));
    }
    outs
}

/// A watching restore set with `s`, read with amounts (d and o as the fake answers them), and
/// the action model closed.
pub struct Fx {
    /// The slot of the variant opened.
    pub slot: u64,
    pub a: ActionModel,
    pub b: BalanceModel,
    pub m: RestoreModel,
    pub node: Node,
    pub sc: ScriptedCore,
    pub api: FakeApi,
    pub spec: Spec,
    pub outs: Vec<String>,
}

pub fn fx(s: Spec) -> Fx {
    let mut descs = main_descs(s.e, &s.main_paths);
    for v in &s.variants {
        descs.extend(variant_descs(s.e, v.slot, &v.paths, s.real));
    }
    let outs = outputs_of(&s);
    let (_, mut b, m, mut node, sc) = send_support::watching_set_in(restore_set(), descs, &outs);
    script_read(
        &sc,
        TIP_HEIGHT,
        &unspent(&outs),
        &balances("0.00000000", "0.00000000"),
    );
    let api = FakeApi::new(s.d.clone(), s.o.clone());
    b.read(&m, &mut node, &mut sc.clone(), &CLOCK, AT, &api)
        .unwrap();
    sc.clear();
    Fx {
        slot: 1,
        a: ActionModel::new(),
        b,
        m,
        node,
        sc,
        api,
        spec: s,
        outs,
    }
}

impl Fx {
    /// Open step 1 of the move-in of variant `slot` on wallet (0, e).
    pub fn open(&mut self, slot: u64) {
        self.slot = slot;
        let e = self.spec.e;
        self.a.open(ActionKind::MoveIn { slot }, 0, e);
    }
    pub fn view(&self) -> ActionView {
        self.a.view(&self.b, &self.m, &self.node).expect("step 1")
    }
    pub fn notices(&self) -> Option<refugium_view::variants::VariantNotices> {
        self.b
            .variant_notices(&self.m, &self.node, 0, self.spec.e, "Rainy-day refuge")
    }
    /// The move set of the variant opened: each confirmed counted output of V, both chains, as its
    /// number in [`outputs_of`] and its satoshis.
    pub fn move_set(&self) -> Vec<(u64, u64)> {
        let s = &self.spec;
        let mut n = 0u64;
        let mut set = Vec::new();
        let mut take = |sats: &str, conf: u64, mine: bool| {
            n += 1;
            if mine && conf >= 1 {
                set.push((n, parse_sats(sats)));
            }
        };
        for (a, c) in &s.main_coins {
            take(a, *c, false);
        }
        for v in &s.variants {
            for (a, c) in &v.coins {
                take(a, *c, v.slot == self.slot);
            }
        }
        for (slot, a, c) in &s.change_coins {
            take(a, *c, *slot == self.slot);
        }
        set
    }
    /// Core's replies of a Continue up to the tip read; with `through` the rest: the hand-out,
    /// `listunspent` over `outs`, and the PSBT's calls with `decodepsbt` over the inputs `set`
    /// (output number, satoshis) and the outputs `decoded` (address, Core's amount text).
    pub fn script_continue(&self, through: Through<'_>) {
        self.script_continue_at(TIP, through);
    }
    /// [`Self::script_continue`] with the tip Core reads at `blocks`.
    pub fn script_continue_at(&self, blocks: u64, through: Through<'_>) {
        self.script_continue_change(blocks, through, -1);
    }
    /// Continue with the chosen change position in the funding reply.
    pub fn script_continue_change(&self, blocks: u64, through: Through<'_>, change: i64) {
        self.sc
            .reply(Method::GetBlockchainInfo, tip_reply(blocks, TIP_TIME));
        if let Some((outs, set, decoded)) = through {
            self.sc.reply_text(Method::ListUnspent, &unspent(outs));
            self.sc.reply(Method::DeriveAddresses, json!([TARGET]));
            self.sc
                .reply_text(Method::GetReceivedByAddress, "0.00000000");
            send_support::script_funded_psbt(
                &self.sc,
                "0.00000141",
                change,
                &self.set_psbt(decoded, set),
            );
            self.script_decode_set(decoded, set);
        }
    }
    /// The PSBT bytes of a move over `set` (each input (txid(n), vout 0) of its satoshis) that
    /// pays `decoded` (address, Core's amount text): what [`Self::script_decode_set`] describes.
    pub fn set_psbt(&self, decoded: &[(&str, String)], set: &[(u64, u64)]) -> Vec<u8> {
        let vin: Vec<(String, u32)> = set
            .iter()
            .map(|(n, _)| (send_support::txid(*n), 0))
            .collect();
        let ins: Vec<u64> = set.iter().map(|(_, v)| *v).collect();
        let outs: Vec<(&str, u64)> = decoded
            .iter()
            .map(|(a, v)| (*a, send_support::sats_of(v)))
            .collect();
        send_support::psbt_bytes(&vin, &ins, &outs, &[])
    }
    /// `decodepsbt`'s reply: inputs `set` and outputs `decoded`.
    pub fn script_decode_set(&self, decoded: &[(&str, String)], set: &[(u64, u64)]) {
        let vin: Vec<String> = set
            .iter()
            .map(|(n, _)| {
                format!(
                    "{{\"txid\": \"{}\", \"vout\": 0, \"sequence\": 4294967293}}",
                    send_support::txid(*n)
                )
            })
            .collect();
        let vout: Vec<String> = decoded
            .iter()
            .enumerate()
            .map(|(n, (a, v))| {
                format!(
                    "{{\"value\": {v}, \"n\": {n}, \"scriptPubKey\": {{\"asm\": \"\", \"hex\": \"00\", \"address\": \"{a}\", \"type\": \"witness_v0_keyhash\"}}}}"
                )
            })
            .collect();
        let ins: Vec<String> = set
            .iter()
            .map(|(_, v)| {
                format!(
                    "{{\"witness_utxo\": {{\"amount\": {}, \"scriptPubKey\": {{\"hex\": \"00\"}}}}, \"bip32_derivs\": []}}",
                    core_amount(*v)
                )
            })
            .collect();
        self.sc.reply_text(
            Method::DecodePsbt,
            &format!(
                "{{\"tx\": {{\"txid\": \"{}\", \"version\": 2, \"locktime\": 0, \"vin\": [{}], \"vout\": [{}]}}, \"global_xpubs\": [], \"unknown\": {{}}, \"inputs\": [{}], \"outputs\": [], \"fee\": 0.00000141}}",
                send_support::txid(99),
                vin.join(", "),
                vout.join(", "),
                ins.join(", ")
            ),
        );
    }
    /// The decoded outputs of a good PSBT over `set`: one output to [`TARGET`], the sum less 141.
    pub fn good_decoded(&self, set: &[(u64, u64)]) -> Vec<(&'static str, String)> {
        let sum: u64 = set.iter().map(|(_, v)| *v).sum();
        vec![(TARGET, core_amount(sum - 141))]
    }
    /// A Continue that builds over the move set of the variant opened.
    pub fn build_ok(&mut self) {
        let outs = self.outs.clone();
        let set = self.move_set();
        let decoded = self.good_decoded(&set);
        self.script_continue(Some((&outs, &set, &decoded)));
        self.go().unwrap();
    }
    /// Press Continue and run the job on a `STACK_BYTES` thread.
    pub fn go(&mut self) -> Result<(), Gate> {
        let mut core = self.sc.clone();
        let api = self.api.clone();
        big(|| {
            self.a.continue_run(
                &mut self.b,
                &self.m,
                &mut self.node,
                &mut core,
                &CLOCK,
                &api,
            )
        })
    }
}

/// Variant (0, e, s)'s receive label.
pub fn variant_label(e: u64, s: u64, paths: &str) -> String {
    assert!(s >= 1, "variant fixture requires a positive slot");
    // mr writes `; row: <row>` into the label of every slot above 0.
    format!(
        "member ({e}, {s}) [card 0011aabb]: chain 0, change chain 1; {paths}; row: keep keep; shape 0 (id 01020300)"
    )
}

/// The Core amount text of `sats`: `0.00001000`.
pub fn core_amount(sats: u64) -> String {
    format!("{}.{:08}", sats / 100_000_000, sats % 100_000_000)
}

/// Core's amount text to satoshis: `0.00100000` is 100,000.
pub fn parse_sats(text: &str) -> u64 {
    let (whole, frac) = text.split_once('.').unwrap_or((text, "0"));
    whole.parse::<u64>().unwrap() * 100_000_000 + format!("{frac:0<8}").parse::<u64>().unwrap()
}
