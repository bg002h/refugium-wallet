//! [`LocalCore`]: the calls that would go to a Core wallet, answered from [`LocalWallet`]
//! (SPEC_no_trace 4.4). Every other call goes to the node. No request to `/wallet/…` leaves it.

use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;

use miniscript::bitcoin::{Address, ScriptBuf, Txid};
use refugium_node::cookie::Cookie;
use refugium_node::core::{CallResult, Core, Failure, Map, Method, Value};
use refugium_node::node::Network;
use serde::Deserialize;
use serde_json::json;
use serde_json::value::RawValue;

use super::fund::fund;
use super::read::{ReadStop, catch_up};
use super::{Coin, LocalWallet, State};
use crate::restore::check::mr_network;
use crate::send::amounts::amount_string;

/// The confirmations a block's reward needs before it can be spent.
const MATURE: u64 = 101;

/// Bitcoin Core for one job, with a Refugium's wallet calls answered here.
pub struct LocalCore {
    inner: Box<dyn Core + Send>,
    wallet: LocalWallet,
    /// The chain was read in this job.
    read: bool,
    /// `blocks` of the last `getblockchaininfo` it passed on.
    blocks: Option<u64>,
    /// Whether the change goes first, at random.
    change_first: fn() -> bool,
}

/// An RPC error.
pub(crate) fn refused(code: i64, message: impl Into<String>) -> Failure {
    Failure::Rpc {
        code,
        message: message.into(),
    }
}

/// `failure` with the call's own name in front: the caller knows another one.
pub(crate) fn named(method: Method, failure: Failure) -> Failure {
    match failure {
        Failure::Rpc { code, message } => refused(code, format!("{}: {message}", method.name())),
        other => other,
    }
}

/// JSON text as an answer.
pub(crate) fn answer(text: String) -> CallResult {
    RawValue::from_string(text)
        .map_err(|_| refused(-1, refugium_words::variants::LOCAL_INVALID_REPLY))
}

/// What a stopped reading says in place of the answer.
pub(crate) fn stop_failure(stop: ReadStop) -> Failure {
    let text = match stop {
        ReadStop::Ask(m, f) => return named(m, f),
        ReadStop::Unreadable(m) => refugium_words::variants::local_unreadable_reply(m.name()),
        ReadStop::Cancelled => refugium_words::variants::LOCAL_CLOSED.to_owned(),
        other => stop_text(&other).to_owned(),
    };
    refused(-1, text)
}

/// The sentence for a chain that could not be read to its end.
pub(crate) fn stop_text(stop: &ReadStop) -> &'static str {
    match stop {
        ReadStop::CoinDiffers => refugium_words::variants::LOCAL_COIN_BLOCK_MISMATCH,
        ReadStop::Behind => refugium_words::variants::LOCAL_TIP_BEHIND,
        ReadStop::Restart => refugium_words::variants::LOCAL_RESTART_RESTORE,
        _ => refugium_words::variants::LOCAL_NEW_BLOCKS,
    }
}

/// The script of the address `text` on this session's network.
pub(crate) fn script_of(text: &str) -> Result<ScriptBuf, Failure> {
    let network = mr_network(Network::session()).to_bitcoin();
    text.parse::<Address<_>>()
        .ok()
        .and_then(|a| a.require_network(network).ok())
        .map(|a| a.script_pubkey())
        // not words: Exact Bitcoin Core RPC reply expected by the wallet adapter.
        .ok_or_else(|| refused(-5, "Invalid Bitcoin address"))
}

/// The lowest bit of one random byte; false without one.
fn coin_toss() -> bool {
    let mut byte = [0u8; 1];
    getrandom::fill(&mut byte).is_ok() && byte[0] & 1 == 1
}

/// The confirmations of a block at `height` when `top` is the last.
fn depth(top: u64, height: u64) -> u64 {
    (top + 1).saturating_sub(height)
}

impl State {
    /// The last block read.
    pub(crate) fn top_height(&self) -> u64 {
        self.top.as_ref().map_or(0, |t| t.height)
    }

    /// The confirmed coins that nothing spends, with their confirmations.
    pub(crate) fn open(&self) -> impl Iterator<Item = (&(Txid, u32), &Coin, u64)> {
        let top = self.top_height();
        (self.coins.iter())
            .filter(|(at, c)| c.spent.is_none() && !self.mempool.spends.contains_key(at))
            .map(move |(at, c)| (at, c, depth(top, c.height)))
    }

    /// The payments in the mempool that nothing there spends.
    fn open_pending(&self) -> impl Iterator<Item = (&(Txid, u32), &(u64, usize, u32))> {
        (self.mempool.receives.iter()).filter(|(at, _)| !self.mempool.spends.contains_key(at))
    }

    /// Whether `coin` is a block's reward that cannot be spent yet.
    pub(crate) fn immature(coin: &Coin, depth: u64) -> bool {
        coin.coinbase == Some(true) && depth < MATURE
    }

    fn unspent_line(
        &self,
        (txid, vout): &(Txid, u32),
        (sats, chain, index): (u64, usize, u32),
        confirmations: u64,
    ) -> Result<String, Failure> {
        let bad = || refused(-1, refugium_words::variants::LOCAL_ADDRESS_LOST);
        let c = self.chains.get(chain).ok_or_else(bad)?;
        let script = c.scripts.get(index as usize).ok_or_else(bad)?;
        let desc = c.parsed.derive_at_index(index).map_err(|_| bad())?;
        Ok(format!(
            "{{\"txid\":\"{txid}\",\"vout\":{vout},\"amount\":{},\"confirmations\":{confirmations},\
             \"scriptPubKey\":\"{script:x}\",\"desc\":{},\"parent_descs\":[{}]}}",
            amount_string(sats),
            json!(desc.to_string()),
            json!(c.text),
        ))
    }

    fn list_unspent(&self, least: u64, blocks: Option<u64>) -> CallResult {
        let last = blocks.map_or(self.top_height(), |b| b.min(self.top_height()));
        let mut confirmed: Vec<_> = (self.open())
            .filter(|(_, c, depth)| *depth >= least && !State::immature(c, *depth))
            .map(|(at, c, _)| (c.height, at.0.to_string(), at, c))
            .collect();
        confirmed.sort_by(|a, b| (a.0, &a.1, a.2.1).cmp(&(b.0, &b.1, b.2.1)));
        let mut lines = Vec::new();
        for (height, _, at, c) in confirmed {
            let confirmations = depth(last, height).max(1);
            lines.push(self.unspent_line(at, (c.sats, c.chain, c.index), confirmations)?);
        }
        if least == 0 {
            let mut pending: Vec<_> = self.open_pending().collect();
            pending.sort_by_key(|(at, _)| (at.0.to_string(), at.1));
            for (at, to) in pending {
                lines.push(self.unspent_line(at, *to, 0)?);
            }
        }
        answer(format!("[{}]", lines.join(",")))
    }

    fn balances(&self) -> CallResult {
        let (mut trusted, mut immature) = (0u64, 0u64);
        for (_, c, depth) in self.open() {
            let sum = if State::immature(c, depth) {
                &mut immature
            } else {
                &mut trusted
            };
            *sum = sum.saturating_add(c.sats);
        }
        let pending = self.open_pending().map(|(_, (sats, ..))| *sats);
        answer(format!(
            "{{\"mine\":{{\"trusted\":{},\"untrusted_pending\":{},\"immature\":{}}}}}",
            amount_string(trusted),
            amount_string(pending.fold(0, u64::saturating_add)),
            amount_string(immature),
        ))
    }

    fn transaction(&self, wanted: &str) -> CallResult {
        let paid = |txid: &Txid| txid.to_string() == wanted;
        let time = (self.coins.iter()).find_map(|(at, c)| paid(&at.0).then_some(c.time));
        if time.is_none() && !self.mempool.receives.keys().any(|at| paid(&at.0)) {
            // not words: Exact Bitcoin Core RPC reply expected by the wallet adapter.
            return Err(refused(-5, "Invalid or non-wallet transaction id"));
        }
        let confirmed = self.coins.values().filter_map(|c| c.spent.as_ref());
        let ours = confirmed
            .map(|(by, _)| by)
            .chain(self.mempool.spends.values());
        let mut v = Map::new();
        if let Some(time) = time {
            v.insert("blocktime".into(), json!(time));
        }
        if { ours }.any(paid) {
            v.insert("fee".into(), json!(0));
        }
        answer(Value::Object(v).to_string())
    }

    fn transactions(&self) -> CallResult {
        let top = self.top_height();
        let line = |category: &str, txid: &Txid, height: Option<u64>| {
            let mut v = json!({
                "category": category,
                "txid": txid.to_string(),
                "confirmations": height.map_or(0, |h| depth(top, h)),
            });
            if let Some(h) = height {
                v["blockheight"] = json!(h);
            }
            if category == "send" {
                v["abandoned"] = json!(false);
            }
            v
        };
        let mut all: Vec<Value> = (self.coins.iter())
            .map(|(at, c)| line("receive", &at.0, Some(c.height)))
            .collect();
        all.extend((self.mempool.receives.keys()).map(|at| line("receive", &at.0, None)));
        let mut sent: BTreeMap<Txid, Option<u64>> = BTreeMap::new();
        sent.extend(self.mempool.spends.values().map(|by| (*by, None)));
        sent.extend((self.coins.values()).filter_map(|c| c.spent.map(|(by, h)| (by, Some(h)))));
        all.extend(sent.iter().map(|(by, h)| line("send", by, *h)));
        answer(json!({ "transactions": all }).to_string())
    }

    fn received(&self, address: &str) -> CallResult {
        let script = script_of(address)?;
        let place = *(self.by_script.get(&script))
            // not words: Exact Bitcoin Core RPC reply expected by the wallet adapter.
            .ok_or_else(|| refused(-4, "Address not found in wallet"))?;
        let confirmed = (self.coins.values())
            .filter(|c| (c.chain, c.index) == place)
            .map(|c| c.sats);
        let pending = (self.mempool.receives.values())
            .filter(|(_, chain, index)| (*chain, *index) == place)
            .map(|(sats, ..)| *sats);
        answer(amount_string(
            confirmed.chain(pending).fold(0, u64::saturating_add),
        ))
    }
}

#[derive(Deserialize)]
struct Blocks {
    blocks: u64,
}

impl LocalCore {
    /// `inner` for one job, with `wallet` in place of a Core wallet.
    pub fn new(inner: Box<dyn Core + Send>, wallet: LocalWallet) -> Self {
        Self {
            inner,
            wallet,
            read: false,
            blocks: None,
            change_first: coin_toss,
        }
    }

    /// Tests: whether the change goes first.
    #[cfg(test)]
    pub(crate) fn change_first(mut self, first: fn() -> bool) -> Self {
        self.change_first = first;
        self
    }

    /// What is known of `name`, once per job brought up to the node's last block.
    fn state(&mut self, name: &str) -> Result<State, Failure> {
        let loaded = |w: &LocalWallet| -> Result<State, Failure> {
            let state = (w.state().filter(|s| s.wallet == name))
                .ok_or_else(|| stop_failure(ReadStop::Cancelled))?;
            if state.ready() {
                return Ok(state);
            }
            // not words: Exact Bitcoin Core RPC reply expected by the wallet adapter.
            let message = "Requested wallet does not exist or is not loaded";
            Err(refused(-18, message))
        };
        let state = loaded(&self.wallet)?;
        if self.read {
            return Ok(state);
        }
        let inner = &mut self.inner;
        let mut ask = |method: Method, params: Vec<Value>| inner.call(None, method, params);
        let never = AtomicBool::new(false);
        catch_up(&mut ask, &self.wallet, false, &never, &mut |_| {}).map_err(stop_failure)?;
        self.read = true;
        loaded(&self.wallet)
    }

    fn local(&mut self, name: &str, method: Method, params: &[Value]) -> CallResult {
        let state = self.state(name)?;
        let text = |i: usize| params.get(i).and_then(Value::as_str).unwrap_or_default();
        match method {
            Method::GetWalletInfo => answer(format!(
                "{{\"walletname\":{},\"txcount\":{},\"scanning\":false}}",
                json!(name),
                state.txcount()
            )),
            Method::ListUnspent => {
                let least = params.first().and_then(Value::as_u64).unwrap_or(1);
                state.list_unspent(least, self.blocks)
            }
            Method::GetBalances => state.balances(),
            Method::GetTransaction => state.transaction(text(0)),
            Method::ListSinceBlock => state.transactions(),
            Method::GetReceivedByAddress => state.received(text(0)),
            Method::GetAddressInfo => {
                let mine = state.by_script.contains_key(&script_of(text(0))?);
                answer(format!(
                    "{{\"address\":{},\"ismine\":{mine}}}",
                    json!(text(0))
                ))
            }
            _ => Err(refused(
                -32601,
                refugium_words::variants::LOCAL_METHOD_UNSUPPORTED,
            )),
        }
    }
}

impl Core for LocalCore {
    fn read_cookie(&mut self) -> Result<Cookie, Failure> {
        self.inner.read_cookie()
    }

    fn call(&mut self, wallet: Option<&str>, method: Method, params: Vec<Value>) -> CallResult {
        if let Some(name) = wallet {
            return self.local(name, method, &params);
        }
        let result = self.inner.call(None, method, params);
        if let (Method::GetBlockchainInfo, Ok(raw)) = (method, &result) {
            let info = serde_json::from_str::<Blocks>(raw.get());
            self.blocks = info.ok().map(|b| b.blocks);
        }
        result
    }

    fn call_named(
        &mut self,
        wallet: Option<&str>,
        method: Method,
        params: Map<String, Value>,
    ) -> CallResult {
        match (wallet, method) {
            (None, _) => self.inner.call_named(None, method, params),
            (Some(name), Method::WalletCreateFundedPsbt) => {
                let state = self.state(name)?;
                fund(self.inner.as_mut(), &state, &params, &mut self.change_first)
            }
            (Some(name), _) => self.local(name, method, &[]),
        }
    }

    fn check_cookie(&mut self) -> Result<(), Failure> {
        self.inner.check_cookie()
    }
}
