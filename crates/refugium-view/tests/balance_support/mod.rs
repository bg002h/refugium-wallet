//! Shared fixtures of `balance.rs` and `receive.rs` (plan lane D23, D23-6;
//! UI spec §12.2): a Balance read and a Receive read scripted on the
//! `ScriptedCore` (plan "Test seams"), with Core's amounts as JSON text
//! (Core prints every amount with 8 decimals: `0.29000000`), and stand-ins
//! for `api::address` (a recording one, and constructed outcomes).
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

use std::sync::{Arc, Mutex};
use std::time::Duration;

use mr_codec::api::{
    self, AddressRequest, Failure as MrFailure, FirstReceivableEpochRequest, Io,
    Network as MrNetwork, Outcome, Report,
};
use refugium_node::core::{Failure, Method};
use refugium_node::fake::{Event, ScriptedCore};
use refugium_node::node::Node;
use refugium_view::balance::{AddressApi, BalanceModel, ClockTime, FirstEpoch, RealAddressApi};
use refugium_view::create::Gate;
use refugium_view::restore::RestoreModel;
use serde_json::{Value, json};

use crate::watch_support::*;

// ---- texts, verbatim from UI spec §12.2 ---------------------------------------------

pub const CHECK_AGAIN: &str = "Refugium Wallet needs this Refugium checked and watched again: press Check (Restore, step 5), then 'Watch this Refugium'.";
pub const AMOUNTS_SHOW: &str = "Amounts show when it ends.";
pub const OPEN_STEP6: &str = "Open step 6 to go on.";
pub const PRESS_REFRESH: &str = "Press Recheck balance to read this Refugium's amounts.";
pub const BALANCE_LINE: &str =
    "Refugium Wallet is reading this Refugium's amounts from Bitcoin Core.";
pub const RECEIVE_LINE: &str = "Refugium Wallet is finding an unused address.";
pub const NO_UNUSED: &str = "Every address 0 to 999 of Owner and heir or emergency key, Origin has received a payment. \
This version cannot hand out another.";
pub const NO_MEMBER: &str = "mr listed no receive descriptor for this refuge's Origin epoch. This version cannot hand out an address for this Refugium.";
/// SP-9 wording (T-RH-06) for wallet (0, 0).
pub const NO_MEMBER_RH: &str = "mr listed no receive descriptor for Owner and heir or emergency key, Origin. This version cannot hand out an address for it.";
pub const TRAILER: &str =
    "before the first deposit to this refuge, check this address on a signer's screen";
pub const NO_SIGNER: &str =
    "This version cannot show it on a signer. On signet you may use it without that check.";
pub const SHOWN_UNTIL: &str = "Shown until a payment to it arrives. Before you give it to a \
second payer, press Recheck balance: once Bitcoin Core sees the first payment, Recheck balance gives a new \
address.";

pub fn read_scanning(p: u32) -> String {
    format!(
        "Bitcoin Core is scanning this Refugium's wallet: {p} %. Press Recheck balance when it has finished."
    )
}

pub fn read_line(hhmm: &str, blocks: u64) -> String {
    // Canvas C3d ruling 3 (G1-N12): the height is grouped, as `format::block` writes it.
    let block = refugium_view::dashboard::format::block(i64::try_from(blocks).unwrap_or(i64::MAX));
    format!("Read from Bitcoin Core at {hhmm}, {block}. Press Recheck balance to read again.")
}

pub fn core_line(difference: &str) -> String {
    format!("Bitcoin Core counts {difference} sBTC in this wallet outside the wallets shown above.")
}

pub fn fold(n: usize) -> String {
    format!("Show epochs with no funds ({n})")
}

pub fn disagree(i: u32) -> String {
    format!(
        "Refugium Wallet (mr) and Bitcoin Core derived different addresses for this refuge's Origin epoch, address {i}. Do not deposit to either. This is a bug in Refugium Wallet."
    )
}

/// SP-9 wording (T-RH-05) for wallet (0, 0).
pub fn disagree_rh(i: u32) -> String {
    format!(
        "Refugium Wallet (mr) and Bitcoin Core derived different addresses for Owner and heir or emergency key, Origin, address {i}. Do not deposit to either. This is a bug in Refugium Wallet."
    )
}

// ---- the read's clock -------------------------------------------------------------

/// This computer's local time when a read ends.
pub const AT: ClockTime = ClockTime {
    hour: 14,
    minute: 5,
};

// ---- the restore set's descriptors -------------------------------------------------

/// The restore set's `i`-th exported descriptor (with its checksum).
pub fn d(i: usize) -> String {
    descriptors()[i].descriptor.clone()
}

/// The restore set's `i`-th label (the receive descriptors' are not empty).
pub fn label(i: usize) -> String {
    descriptors()[i].label.clone()
}

/// mr's address of descriptor `i` at index `n` (Core's `deriveaddresses`
/// gives the same, on signet).
pub fn addr(i: usize, n: u32) -> String {
    mr_codec::export::addresses(&d(i), [u64::from(n), u64::from(n)], MrNetwork::Signet).unwrap()[0]
        .clone()
}

// ---- Core's replies, as JSON text ---------------------------------------------------

/// One `listunspent` entry: `amount` as Core's text, `confirmations`, and
/// `parent_descs`.
pub fn utxo(amount: &str, confirmations: u64, parents: &[&str]) -> String {
    let parents: Vec<String> = parents.iter().map(|p| json!(p).to_string()).collect();
    format!(
        "{{\"txid\": \"{:064x}\", \"vout\": 0, \"address\": \"tb1qx\", \"amount\": {amount}, \
         \"confirmations\": {confirmations}, \"spendable\": false, \"solvable\": true, \
         \"parent_descs\": [{}], \"safe\": true}}",
        confirmations + 7,
        parents.join(", ")
    )
}

pub fn unspent(utxos: &[String]) -> String {
    format!("[{}]", utxos.join(", "))
}

pub fn balances(trusted: &str, pending: &str) -> String {
    format!(
        "{{\"mine\": {{\"trusted\": {trusted}, \"untrusted_pending\": {pending}, \
         \"immature\": 0.00000000}}, \"lastprocessedblock\": {{\"height\": 324700}}}}"
    )
}

/// A Balance read that finds `scanning` false: its tip read at `blocks`,
/// `getwalletinfo`, then these `listunspent` and `getbalances` texts.
pub fn script_read(sc: &ScriptedCore, blocks: u64, unspent: &str, balances: &str) {
    sc.reply(Method::GetBlockchainInfo, tip_reply(blocks, TIP_TIME));
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.reply_text(Method::ListUnspent, unspent);
    sc.reply_text(Method::GetBalances, balances);
}

/// A Balance read with no output: every amount 0.
pub fn script_empty_read(sc: &ScriptedCore) {
    script_read(sc, TIP_HEIGHT, "[]", &balances("0.00000000", "0.00000000"));
}

/// A Balance read whose `getwalletinfo` finds `scanning` with this progress.
pub fn script_read_scanning(sc: &ScriptedCore, progress: &str) {
    sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
    let info: Value = serde_json::from_str(&format!(
        "{{\"walletname\": \"{N}\", \"private_keys_enabled\": false, \"descriptors\": true, \
         \"txcount\": 0, \"scanning\": {{\"duration\": 12, \"progress\": {progress}}}}}"
    ))
    .unwrap();
    sc.reply(Method::GetWalletInfo, info);
}

/// A Balance read of amounts A: 0.00150000 sBTC confirmed on member (0, 0).
pub fn script_read_a(sc: &ScriptedCore) {
    script_read(
        sc,
        TIP_HEIGHT,
        &unspent(&[utxo("0.00150000", 3, &[&d(0)])]),
        &balances("0.00150000", "0.00000000"),
    );
}

/// Opening Balance, or its Refresh, run on this thread.
pub fn read(
    b: &mut BalanceModel,
    m: &RestoreModel,
    node: &mut Node,
    sc: &ScriptedCore,
) -> Result<(), Gate> {
    let mut core = sc.clone();
    b.read(m, node, &mut core, &CLOCK, AT, &Constructed::none())
}

/// The methods called after the first `skip` events (not calls: a count
/// taken with `sc.events().len()`).
pub fn methods_from(sc: &ScriptedCore, skip: usize) -> Vec<Method> {
    calls_with(sc, skip)
        .into_iter()
        .map(|(_, m, _)| m)
        .collect()
}

/// The calls after the first `skip` events, with their wallet and params.
pub fn calls_with(sc: &ScriptedCore, skip: usize) -> Vec<(Option<String>, Method, Vec<Value>)> {
    events_from(sc, skip)
        .into_iter()
        .filter_map(|e| match e {
            Event::Call {
                wallet,
                method,
                params,
            } => Some((wallet, method, params)),
            _ => None,
        })
        .collect()
}

// ---- a Receive read ---------------------------------------------------------------

/// A Receive read's Core calls: its tip read at `blocks`, then for each
/// index from 0 `deriveaddresses` (giving `addresses[i]`) and
/// `getreceivedbyaddress` (giving `received[i]`, Core's text).
pub fn script_receive(sc: &ScriptedCore, blocks: u64, addresses: &[String], received: &[&str]) {
    sc.reply(Method::GetBlockchainInfo, tip_reply(blocks, TIP_TIME));
    for (a, r) in addresses.iter().zip(received) {
        sc.reply(Method::DeriveAddresses, json!([a]));
        sc.reply_text(Method::GetReceivedByAddress, r);
    }
}

/// A Receive read that finds index `i` unused (indices before it used), on
/// the restore set's member (0, 0) receive descriptor.
pub fn script_receive_at(sc: &ScriptedCore, i: u32) {
    let addresses: Vec<String> = (0..=i).map(|n| addr(0, n)).collect();
    let mut received = vec!["0.00100000"; i as usize];
    received.push("0.00000000");
    script_receive(sc, TIP_HEIGHT, &addresses, &received);
}

/// Opening Receive, or its Refresh, run on a `STACK_BYTES` thread.
pub fn receive_read(
    b: &mut BalanceModel,
    m: &RestoreModel,
    node: &mut Node,
    sc: &ScriptedCore,
    api: &dyn AddressApi,
) -> Result<(), Gate> {
    let mut core = sc.clone();
    big(|| b.receive_read(m, node, &mut core, &CLOCK, api))
}

/// A Receive read for wallet (k, e), started by `start`, run on a `STACK_BYTES` thread.
pub fn receive_read_wallet(
    b: &mut BalanceModel,
    m: &RestoreModel,
    node: &mut Node,
    sc: &ScriptedCore,
    api: &dyn AddressApi,
    (k, e): (usize, u64),
    start: refugium_view::balance::ReceiveStart,
) -> Result<(), Gate> {
    let mut core = sc.clone();
    big(|| b.receive_read_wallet(m, node, &mut core, &CLOCK, api, k, e, start))
}

/// The real `api::address`.
pub const REAL: RealAddressApi = RealAddressApi;

/// One `api::address` request, as a recording stand-in keeps it.
pub struct Recorded {
    pub card: Vec<String>,
    pub epoch: u64,
    pub slot: usize,
    pub shape: Option<usize>,
    pub index: u32,
    pub keys: Vec<String>,
    pub keys_file: Option<std::path::PathBuf>,
    pub seeds_empty: bool,
    pub height: u32,
    pub time: u32,
    pub accept_tip: bool,
    pub change: bool,
    pub guards_default: bool,
    pub min_lead: u32,
    pub accept_deadline: bool,
    pub accept_stub_mismatch: bool,
    pub accept_unconfirmed_seeds: bool,
    pub seat_checks: Vec<mr_codec::seatcheck::SeatCheckArg>,
    pub min_deposit: Option<u64>,
    pub compromised: bool,
    pub chain: Vec<String>,
    pub kits_updated: Option<String>,
    pub network: MrNetwork,
}

/// Records every request (destructured exhaustively, so a new field of
/// `AddressRequest` fails to compile here), then runs the real call. The second field is d(k) per
/// refuge k that `first_receivable_epoch` answers; empty, it answers epoch 0 for every refuge.
#[derive(Clone, Default)]
pub struct Recording(pub Arc<Mutex<Vec<Recorded>>>, pub Vec<u64>);

impl Recording {
    pub fn count(&self) -> usize {
        self.0.lock().unwrap().len()
    }

    /// A recording whose `first_receivable_epoch` answers d(k) = `d[k]`.
    pub fn deposit_epochs(d: &[u64]) -> Recording {
        Recording(Arc::default(), d.to_vec())
    }
}

impl AddressApi for Recording {
    /// The deposit epoch every existing Build row assumes: epoch 0 (SP-19), unless the row set
    /// d(k) per refuge ([`Recording::deposit_epochs`]).
    fn first_receivable_epoch(
        &self,
        req: FirstReceivableEpochRequest,
        _: MrNetwork,
        _: &mut dyn Io,
    ) -> FirstEpoch {
        let k = req.shape.unwrap_or(0);
        FirstEpoch::Epoch(self.1.get(k).copied().unwrap_or(0))
    }

    fn address(
        &self,
        req: AddressRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Option<String>> {
        let AddressRequest {
            card,
            epoch,
            slot,
            shape,
            index,
            keys,
            seeds,
            passphrase,
            passphrase_flag,
            tip,
            change,
            guards,
            accept_stub_mismatch,
            accept_unconfirmed_seeds,
            seat_checks,
            min_deposit,
            compromised,
            chain,
            kits_updated,
            passphrase,
            passphrase_flag,
        } = req;
        self.0.lock().unwrap().push(Recorded {
            card: card.clone(),
            epoch,
            slot,
            shape,
            index,
            keys: keys.keys.clone(),
            keys_file: keys.keys_file.clone(),
            seeds_empty: seeds.seeds.is_empty()
                && seeds.seed_language.is_empty()
                && seeds.accept_seed_language.is_empty(),
            height: tip.height,
            time: tip.time,
            accept_tip: tip.accept_tip,
            change,
            guards_default: format!("{guards:?}")
                == format!("{:?}", mr_codec::api::GuardRequest::default()),
            min_lead: guards.min_lead,
            accept_deadline: guards.accept_deadline,
            accept_stub_mismatch,
            accept_unconfirmed_seeds,
            seat_checks: seat_checks.seat_check.clone(),
            min_deposit,
            compromised,
            chain: chain.card.clone(),
            kits_updated: kits_updated.clone(),
            network,
        });
        let req = AddressRequest {
            card,
            epoch,
            slot,
            shape,
            index,
            keys,
            seeds,
            passphrase,
            passphrase_flag,
            tip,
            change,
            guards,
            accept_stub_mismatch,
            accept_unconfirmed_seeds,
            seat_checks,
            min_deposit,
            compromised,
            chain,
            kits_updated,
            passphrase,
            passphrase_flag,
        };
        api::address(req, network, io)
    }
}

/// A constructed `api::address` outcome (no mr call): `code`, the address
/// value, and mr's report lines `out` (stdout), `warnings` (stderr,
/// printed `warning: …`) and `trailer` (stderr, last).
pub struct Constructed {
    pub code: u8,
    pub value: Option<String>,
    pub failure: Option<String>,
    pub out: Vec<String>,
    pub warnings: Vec<String>,
    pub trailer: Vec<String>,
    pub calls: Arc<Mutex<usize>>,
    /// What `first_receivable_epoch` answers: epoch 0 unless a row sets it ([`Self::first`]).
    pub first: FirstEpoch,
    /// What it answers at `min_lead` 0 (o(k)) when a row sets it ([`Self::opened`]); `first`
    /// otherwise.
    pub opened: Option<FirstEpoch>,
}

impl Constructed {
    /// The same, with `first_receivable_epoch` answering `d`.
    pub fn first(mut self, d: FirstEpoch) -> Constructed {
        self.first = d;
        self
    }

    /// The same, with `first_receivable_epoch` at `min_lead` 0 (o(k)) answering `o`.
    pub fn opened(mut self, o: FirstEpoch) -> Constructed {
        self.opened = Some(o);
        self
    }

    /// Code 0 with this address.
    pub fn address(a: &str) -> Constructed {
        Constructed {
            code: 0,
            value: Some(a.to_owned()),
            failure: None,
            out: vec![format!(
                "address (receive, index 0, shape 0 (id bba93cf8)): {a}"
            )],
            warnings: vec!["key @0 alone spends now".to_owned()],
            trailer: vec![TRAILER.to_owned()],
            calls: Arc::default(),
            first: FirstEpoch::Epoch(0),
            opened: None,
        }
    }

    /// Code 0 with no value.
    pub fn none() -> Constructed {
        Constructed {
            code: 0,
            value: None,
            failure: None,
            out: vec!["tip = 324,700, ≈ 2026-10-03; this must be the current tip".to_owned()],
            warnings: Vec::new(),
            trailer: Vec::new(),
            calls: Arc::default(),
            first: FirstEpoch::Epoch(0),
            opened: None,
        }
    }

    /// A failure with this exit code, printed `mr: <message>`.
    pub fn failing(code: u8, message: &str) -> Constructed {
        Constructed {
            code,
            value: None,
            failure: Some(message.to_owned()),
            out: vec!["set id: 2137a84b584e5429".to_owned()],
            warnings: Vec::new(),
            trailer: Vec::new(),
            calls: Arc::default(),
            first: FirstEpoch::Epoch(0),
            opened: None,
        }
    }
}

impl AddressApi for Constructed {
    /// The deposit epoch every existing Build row assumes: epoch 0 (SP-19), unless a row set
    /// another answer.
    fn first_receivable_epoch(
        &self,
        req: FirstReceivableEpochRequest,
        _: MrNetwork,
        _: &mut dyn Io,
    ) -> FirstEpoch {
        match &self.opened {
            Some(o) if req.min_lead == 0 => o.clone(),
            _ => self.first.clone(),
        }
    }

    fn address(&self, _: AddressRequest, _: MrNetwork, _: &mut dyn Io) -> Outcome<Option<String>> {
        *self.calls.lock().unwrap() += 1;
        let mut report = Report::default();
        report.out = self.out.clone();
        report.warnings = self.warnings.clone();
        report.trailer = self.trailer.clone();
        let result = match &self.failure {
            Some(m) => Err(MrFailure {
                code: self.code,
                message: m.clone(),
                keep: None,
            }),
            None => Ok((self.code, self.value.clone())),
        };
        Outcome { report, result }
    }
}

/// `Constructed`, recording each `first_receivable_epoch` request: (card, shape, height, time,
/// accept_tip, min_lead, network).
pub type FirstAsked = (Vec<String>, Option<usize>, u32, u32, bool, u32, MrNetwork);

pub struct AskingFirst {
    pub inner: Constructed,
    pub asked: Mutex<Vec<FirstAsked>>,
}

impl AskingFirst {
    pub fn over(inner: Constructed) -> AskingFirst {
        AskingFirst {
            inner,
            asked: Mutex::default(),
        }
    }
}

impl AddressApi for AskingFirst {
    fn first_receivable_epoch(
        &self,
        req: FirstReceivableEpochRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> FirstEpoch {
        self.asked.lock().unwrap().push((
            req.card.clone(),
            req.shape,
            req.tip.height,
            req.tip.time,
            req.tip.accept_tip,
            req.min_lead,
            network,
        ));
        self.inner.first_receivable_epoch(req, network, io)
    }

    fn address(
        &self,
        req: AddressRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Option<String>> {
        self.inner.address(req, network, io)
    }
}

// ---- the start of most rows -----------------------------------------------------------

/// The restore set at Watching (by an import, E13), Balance showing amounts
/// A (one read), on the constructed Check (no mr call).
pub fn amounts_a() -> (BalanceModel, RestoreModel, Node, ScriptedCore) {
    let (m, mut node, sc) = watching_fast();
    let mut b = BalanceModel::new();
    script_read_a(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    assert!(b.balance(&m, &node, Duration::ZERO).sums.is_some());
    (b, m, node, sc)
}

/// [`amounts_a`], then Receive at Address ready on index 0 (the real
/// `api::address`); its address.
pub fn address_ready() -> (BalanceModel, RestoreModel, Node, ScriptedCore, String) {
    let (mut b, m, mut node, sc) = amounts_a();
    script_receive_at(&sc, 0);
    receive_read(&mut b, &m, &mut node, &sc, &REAL).unwrap();
    sc.clear();
    let r = b.receive(&m, &node, Duration::ZERO);
    let a = addr(0, 0);
    assert_eq!(r.address.as_deref(), Some(a.as_str()), "{:?}", r.lines);
    (b, m, node, sc, a)
}

/// A failing `Failure::Rpc`.
pub fn rpc(code: i64, message: &str) -> Failure {
    Failure::Rpc {
        code,
        message: message.to_owned(),
    }
}
