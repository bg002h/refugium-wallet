//! `ScriptedCore`: a scripted [`Core`] for tests and the screenshot harness
//! (plan lane D23, "Test seams"). Compiled only with debug assertions, so no
//! release build holds it. It answers each call from its script, in order,
//! and records every call it receives and the values of every job made from
//! it. A call the script does not expect is recorded and gets no reply.

use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard};

use serde_json::value::RawValue;
use serde_json::{Map, Value};

use crate::cookie::{Cookie, CookieReadError};
use crate::core::{CallResult, Core, Failure, Method};
use crate::node::{Network, NodeValues};

/// What the fake received.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// Check 1 read the cookie.
    ReadCookie,
    /// A call.
    Call {
        /// The wallet, for a wallet call.
        wallet: Option<String>,
        /// The method.
        method: Method,
        /// Its parameters.
        params: Vec<Value>,
    },
    /// A call with named parameters (`createwallet`).
    NamedCall {
        /// The wallet, for a wallet call.
        wallet: Option<String>,
        /// The method.
        method: Method,
        /// Its parameters, by name.
        params: Map<String, Value>,
    },
    /// The cookie file read once more with nothing sent (UI §12.1 item 7).
    CookieCheck,
}

/// What gives an address: a descriptor's text and an index.
type Derive = Arc<dyn Fn(&str, u32) -> String + Send + Sync>;

/// A chain the fake answers from ([`ScriptedCore::chain`]).
#[derive(Clone)]
pub struct FakeChain {
    /// The height of its last block.
    pub tip: u64,
    /// From this height on, each hash starts with this byte: another branch.
    pub fork: Option<(u64, u8)>,
    /// The last block's time; each block before it is 600 seconds older.
    pub time: u64,
    /// The payments in its blocks and its mempool.
    pub events: Vec<FakeEvent>,
    /// `deriveaddresses`: the address of a descriptor text at an index.
    pub derive: Derive,
}

/// One payment of a [`FakeChain`]. `height` `None`: in the mempool. `script` is hex.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FakeEvent {
    /// An output.
    Receive {
        /// Its block.
        height: Option<u64>,
        /// Its transaction.
        txid: String,
        /// Its index there.
        vout: u32,
        /// The amount's JSON text.
        amount: String,
        /// Its script.
        script: String,
        /// Whether a block's reward pays it.
        coinbase: bool,
    },
    /// An output spent.
    Spend {
        /// The spending transaction's block.
        height: Option<u64>,
        /// The spending transaction.
        txid: String,
        /// The output.
        prevout: (String, u32),
        /// The output's script.
        script: String,
    },
}

impl FakeEvent {
    fn height(&self) -> Option<u64> {
        match self {
            FakeEvent::Receive { height, .. } | FakeEvent::Spend { height, .. } => *height,
        }
    }
}

fn rpc(code: i64, message: &str) -> Failure {
    Failure::Rpc {
        code,
        message: message.to_owned(),
    }
}

impl FakeChain {
    /// The same chain with another branch from `height` on, its hashes starting with `mark`.
    #[must_use]
    pub fn fork(mut self, height: u64, mark: u8) -> Self {
        self.fork = Some((height, mark));
        self
    }

    /// The hash of the block at `height`.
    pub fn hash(&self, height: u64) -> String {
        let (known, hash) = Network::signet().known_block();
        match self.fork {
            Some((from, mark)) if height >= from => format!("{mark:02x}{height:062x}"),
            _ if height == known => hash.to_owned(),
            _ if height == 0 => Network::signet().genesis().to_owned(),
            _ => format!("{height:064x}"),
        }
    }

    fn height_of(&self, hash: &str) -> Option<u64> {
        // The last 62 digits are the height, but for the two known blocks.
        let digits = hash.get(2..).and_then(|h| u64::from_str_radix(h, 16).ok());
        [Some(0), Some(1), digits]
            .into_iter()
            .flatten()
            .find(|h| *h <= self.tip && self.hash(*h) == hash)
    }

    /// Its answer to `method`, `None` when it does not answer that one.
    fn answer(&self, method: Method, params: &[Value]) -> Option<Result<String, Failure>> {
        let text = |i: usize| params.get(i).and_then(Value::as_str).unwrap_or_default();
        Some(match method {
            Method::GetBlockHash => match params.first().and_then(Value::as_u64) {
                Some(h) if h <= self.tip => Ok(serde_json::json!(self.hash(h)).to_string()),
                _ => Err(rpc(-8, "Block height out of range")),
            },
            Method::GetBlockHeader => match self.height_of(text(0)) {
                Some(h) => {
                    let time = self.time.saturating_sub(600 * (self.tip - h));
                    let mut v = serde_json::json!({"height": h, "time": time, "mediantime": time});
                    if h > 0 {
                        v["previousblockhash"] = self.hash(h - 1).into();
                    }
                    Ok(v.to_string())
                }
                None => Err(rpc(-5, "Block not found")),
            },
            Method::GetDescriptorActivity => self.activity(params),
            Method::GetTxOut => Ok(self.txout(
                text(0),
                params.get(1).and_then(Value::as_u64).unwrap_or(u64::MAX),
                params.get(2).and_then(Value::as_bool).unwrap_or(true),
            )),
            Method::DeriveAddresses => {
                let range = params.get(1).and_then(Value::as_array);
                let end = |i: usize| {
                    range
                        .and_then(|r| r.get(i))
                        .and_then(Value::as_u64)
                        .and_then(|n| u32::try_from(n).ok())
                        .unwrap_or(0)
                };
                let all: Vec<String> = (end(0)..=end(1))
                    .map(|i| (self.derive)(text(0), i))
                    .collect();
                Ok(serde_json::json!(all).to_string())
            }
            _ => return None,
        })
    }

    fn activity(&self, params: &[Value]) -> Result<String, Failure> {
        let list = |i: usize| -> Vec<&str> {
            let all = params.get(i).and_then(Value::as_array);
            all.into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect()
        };
        let mut heights = Vec::new();
        for hash in list(0) {
            let height = self.height_of(hash);
            heights.push(Some(
                height.ok_or_else(|| rpc(-8, "Block is not in main chain"))?,
            ));
        }
        if params.get(2).and_then(Value::as_bool).unwrap_or(true) {
            heights.push(None);
        }
        // A reading of many empty blocks sends the same thousands of scripts for each hundred.
        if !(self.events.iter()).any(|e| heights.contains(&e.height())) {
            return Ok("{\"activity\":[]}".to_owned());
        }
        let asked: std::collections::HashSet<&str> = list(1)
            .into_iter()
            .filter_map(|s| s.strip_prefix("raw(")?.strip_suffix(')'))
            .collect();
        let mut out = Vec::new();
        for height in heights {
            let place = height.map_or_else(String::new, |h| {
                format!("\"blockhash\":\"{}\",\"height\":{h},", self.hash(h))
            });
            for e in self.events.iter().filter(|e| e.height() == height) {
                match e {
                    FakeEvent::Receive {
                        txid,
                        vout,
                        amount,
                        script,
                        ..
                    } if asked.contains(script.as_str()) => {
                        out.push(format!(
                            "{{\"type\":\"receive\",\"amount\":{amount},{place}\"txid\":\"{txid}\",\"vout\":{vout},\"output_spk\":{{\"hex\":\"{script}\"}}}}"
                        ));
                    }
                    FakeEvent::Spend {
                        txid,
                        prevout: (from, n),
                        script,
                        ..
                    } if asked.contains(script.as_str()) => {
                        out.push(format!(
                            "{{\"type\":\"spend\",\"amount\":0,{place}\"spend_txid\":\"{txid}\",\"spend_vin\":0,\"prevout_txid\":\"{from}\",\"prevout_vout\":{n},\"prevout_spk\":{{\"hex\":\"{script}\"}}}}"
                        ));
                    }
                    _ => {}
                }
            }
        }
        Ok(format!("{{\"activity\":[{}]}}", out.join(",")))
    }

    fn txout(&self, wanted: &str, n: u64, mempool: bool) -> String {
        let counts = |h: Option<u64>| h.map_or(mempool, |h| h <= self.tip);
        let spent = self.events.iter().any(|e| {
            matches!(e, FakeEvent::Spend { height, prevout, .. }
                if counts(*height) && prevout.0 == wanted && u64::from(prevout.1) == n)
        });
        let found = self.events.iter().find_map(|e| match e {
            FakeEvent::Receive { height, txid, vout, amount, script, coinbase }
                if !spent && counts(*height) && txid == wanted && u64::from(*vout) == n =>
            {
                let confirmations = height.map_or(0, |h| self.tip - h + 1);
                Some(format!(
                    "{{\"confirmations\":{confirmations},\"value\":{amount},\"scriptPubKey\":{{\"hex\":\"{script}\"}},\"coinbase\":{coinbase}}}"
                ))
            }
            _ => None,
        });
        found.unwrap_or_else(|| "null".to_owned())
    }
}

enum Step {
    Answer(Method, Result<String, Failure>),
    Hold(Receiver<()>),
    Cookie(Result<(), Failure>),
}

#[derive(Default)]
struct Script {
    cookie: Option<Result<Cookie, CookieReadError>>,
    steps: VecDeque<Step>,
    events: Vec<Event>,
    jobs: Vec<NodeValues>,
    chain: Option<FakeChain>,
    keep_scripts: bool,
}

/// A scripted Core. Clones share one script and one record.
#[derive(Clone, Default)]
pub struct ScriptedCore {
    inner: Arc<Mutex<Script>>,
}

/// `getblockchaininfo` of a synced signet node whose tip's `time` is `now`.
pub fn synced_chain_info(now: u64) -> Value {
    serde_json::json!({
        "chain": "signet",
        "blocks": 324_700,
        "headers": 324_700,
        "bestblockhash": format!("{:064x}", 324_700),
        "time": now,
        "mediantime": now.saturating_sub(660),
        "initialblockdownload": false,
        "pruned": false,
        "signet_challenge": "512103ad",
    })
}

impl ScriptedCore {
    /// A Core that answers no call: it has no cookie and no script.
    pub fn new() -> Self {
        ScriptedCore::default()
    }

    fn script(&self) -> MutexGuard<'_, Script> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Check 1 reads this cookie.
    pub fn cookie(&self, text: &str) -> &Self {
        self.script().cookie = Some(Ok(Cookie::new(text)));
        self
    }

    /// Check 1 fails with this read error (reason U1a). Without `cookie` or
    /// `cookie_error`, check 1 finds no cookie file (reason U1).
    pub fn cookie_error(&self, e: CookieReadError) -> &Self {
        self.script().cookie = Some(Err(e));
        self
    }

    /// The next expected call is `method`; it returns `result`.
    pub fn reply(&self, method: Method, result: Value) -> &Self {
        self.script()
            .steps
            .push_back(Step::Answer(method, Ok(result.to_string())));
        self
    }

    /// The next expected call is `method`; it returns this JSON text as
    /// Core sent it (an amount's decimal text, `0.29000000`, kept as is:
    /// UI §12.2 "Amounts are whole satoshis").
    pub fn reply_text(&self, method: Method, text: &str) -> &Self {
        self.script()
            .steps
            .push_back(Step::Answer(method, Ok(text.to_owned())));
        self
    }

    /// The next expected call is `method`; it fails so.
    pub fn fail(&self, method: Method, failure: Failure) -> &Self {
        self.script()
            .steps
            .push_back(Step::Answer(method, Err(failure)));
        self
    }

    /// The next cookie check (UI §12.1 item 7) gives this. With no such
    /// step at the front of the script, a cookie check passes: the fake's
    /// cookie file is unchanged unless the script says otherwise.
    pub fn cookie_check(&self, result: Result<(), Failure>) -> &Self {
        self.script().steps.push_back(Step::Cookie(result));
        self
    }

    /// The next call waits until the returned sender sends (or is dropped).
    pub fn hold(&self) -> Sender<()> {
        let (tx, rx) = channel();
        self.script().steps.push_back(Step::Hold(rx));
        tx
    }

    /// Answer the calls that read the chain (`getblockhash`, `getblockheader`,
    /// `getdescriptoractivity`, `gettxout`, `deriveaddresses`) from `c`, unless the script's next
    /// step is that call. Such an answer takes no step and no hold, but for one: a hold that is the
    /// next step stops `getdescriptoractivity` before it is answered. A later call replaces the
    /// chain. `getblockchaininfo` stays scripted.
    pub fn chain(&self, c: FakeChain) -> &Self {
        self.script().chain = Some(c);
        self
    }

    /// Record the scripts of each `getdescriptoractivity`; else its event holds their number.
    pub fn keep_scripts(&self) -> &Self {
        self.script().keep_scripts = true;
        self
    }

    /// Drop what is left of the script.
    pub fn clear(&self) {
        self.script().steps.clear();
    }

    /// A Connect that passes checks 1 to 9 on Core 31.1, its tip at `now`.
    pub fn synced(self, now: u64) -> Self {
        self.synced_but(now, Method::GetBlockchainInfo, synced_chain_info(now))
    }

    /// [`Self::synced`], but `method` returns `result`.
    pub fn synced_but(self, now: u64, method: Method, result: Value) -> Self {
        self.connect_script(now, method, Ok(result))
    }

    /// [`Self::synced`], but `method` fails so.
    pub fn synced_failing(self, now: u64, method: Method, failure: Failure) -> Self {
        self.connect_script(now, method, Err(failure))
    }

    fn connect_script(self, now: u64, method: Method, swap: Result<Value, Failure>) -> Self {
        if !matches!(self.script().cookie, Some(Ok(_))) {
            self.cookie("__cookie__:aaaa");
        }
        let mut swap = Some(swap);
        for (m, v) in [
            (
                Method::GetNetworkInfo,
                serde_json::json!({ "version": 310_100, "subversion": "/Satoshi:31.1.0/" }),
            ),
            (Method::GetBlockchainInfo, synced_chain_info(now)),
            (Method::ListWallets, serde_json::json!([])),
        ] {
            let r = if m == method {
                swap.take().unwrap_or(Ok(v))
            } else {
                Ok(v)
            };
            match r {
                Ok(v) => self.reply(m, v),
                Err(f) => self.fail(m, f),
            };
        }
        // R2's known-block check (`getblockhash 1` on signet) comes after the Connect's calls; with no such step
        // next, the fake answers the public signet's block 1 ([`Self::answer`]).
        if method == Method::GetBlockHash {
            match swap.take() {
                Some(Ok(v)) => self.reply(method, v),
                Some(Err(f)) => self.fail(method, f),
                None => &self,
            };
        }
        self
    }

    /// Everything it received, in order.
    pub fn events(&self) -> Vec<Event> {
        self.script().events.clone()
    }

    /// The methods it was called with, in order.
    pub fn calls(&self) -> Vec<Method> {
        self.script()
            .events
            .iter()
            .filter_map(|e| match e {
                Event::Call { method, .. } | Event::NamedCall { method, .. } => Some(*method),
                Event::ReadCookie | Event::CookieCheck => None,
            })
            .collect()
    }

    /// The values of every job made from it, in order.
    pub fn made_jobs(&self) -> Vec<NodeValues> {
        self.script().jobs.clone()
    }

    /// A node factory: each job gets this script (and is recorded).
    pub fn factory(&self) -> impl Fn(&NodeValues) -> Box<dyn Core + Send> + 'static {
        let me = self.clone();
        move |v: &NodeValues| -> Box<dyn Core + Send> {
            me.script().jobs.push(v.clone());
            Box::new(me.clone())
        }
    }
}

impl Core for ScriptedCore {
    fn read_cookie(&mut self) -> Result<Cookie, Failure> {
        let mut s = self.script();
        s.events.push(Event::ReadCookie);
        match s.cookie.clone() {
            Some(Ok(c)) => Ok(c),
            Some(Err(e)) => Err(Failure::CookieUnreadable(e)),
            None => Err(Failure::CookieMissing),
        }
    }

    fn call(&mut self, wallet: Option<&str>, method: Method, params: Vec<Value>) -> CallResult {
        self.answer(
            Event::Call {
                wallet: wallet.map(str::to_owned),
                method,
                params,
            },
            method,
        )
    }

    fn call_named(
        &mut self,
        wallet: Option<&str>,
        method: Method,
        params: Map<String, Value>,
    ) -> CallResult {
        self.answer(
            Event::NamedCall {
                wallet: wallet.map(str::to_owned),
                method,
                params,
            },
            method,
        )
    }

    fn check_cookie(&mut self) -> Result<(), Failure> {
        let mut s = self.script();
        s.events.push(Event::CookieCheck);
        match s.steps.front() {
            Some(Step::Cookie(_)) => match s.steps.pop_front() {
                Some(Step::Cookie(r)) => r,
                _ => Ok(()),
            },
            _ => Ok(()),
        }
    }
}

impl ScriptedCore {
    /// The chain's answer to `event`, which it records; the event back when the script answers it.
    fn read_chain(&mut self, event: Event, method: Method) -> Result<CallResult, Event> {
        if !matches!(event, Event::Call { .. }) {
            return Err(event);
        }
        let mut asked = Vec::new();
        let hold = {
            let mut s = self.script();
            let next = matches!(s.steps.front(), Some(Step::Answer(m, _)) if *m == method);
            let reads = matches!(
                method,
                Method::GetBlockHash
                    | Method::GetBlockHeader
                    | Method::GetDescriptorActivity
                    | Method::GetTxOut
                    | Method::DeriveAddresses
            );
            if s.chain.is_none() || next || !reads {
                return Err(event);
            }
            let mut event = event;
            if let Event::Call { params, .. } = &mut event {
                let mut kept = Vec::new();
                for (at, p) in params.iter().enumerate() {
                    let short = method == Method::GetDescriptorActivity && at == 1;
                    kept.push(match p.as_array() {
                        Some(scripts) if short && !s.keep_scripts => scripts.len().into(),
                        _ => p.clone(),
                    });
                }
                asked = std::mem::replace(params, kept);
            }
            s.events.push(event);
            match s.steps.front() {
                Some(Step::Hold(_)) if method == Method::GetDescriptorActivity => {
                    match s.steps.pop_front() {
                        Some(Step::Hold(rx)) => Some(rx),
                        _ => None,
                    }
                }
                _ => None,
            }
        };
        if let Some(rx) = hold {
            let _ = rx.recv();
        }
        // A copy: the answer over a long script list is worked out without the lock.
        let chain = self.script().chain.clone();
        Ok(match chain.and_then(|c| c.answer(method, &asked)) {
            Some(Ok(text)) => {
                RawValue::from_string(text).map_err(|_| Failure::Http { status: 200 })
            }
            Some(Err(f)) => Err(f),
            None => Err(Failure::NoReply),
        })
    }

    /// Record `event`, wait at a hold, then answer `method` from the script.
    fn answer(&mut self, event: Event, method: Method) -> CallResult {
        let event = match self.read_chain(event, method) {
            Ok(answer) => return answer,
            Err(event) => event,
        };
        let genesis_call = matches!(&event, Event::Call { params, .. }
            if method == Method::GetBlockHash && params.as_slice() == [serde_json::json!(Network::signet().known_block().0)]);
        let hold = {
            let mut s = self.script();
            s.events.push(event);
            // `gettransaction` only dates an Activity row (C3b, G2-W7): unless the script's next step
            // answers it, it gets no reply and takes no hold meant for a call after it.
            if method == Method::GetTransaction
                && !matches!(s.steps.front(), Some(Step::Answer(m, _)) if *m == method)
            {
                return Err(Failure::NoReply);
            }
            // R2's known-block check: with no step of its own next, it answers signet's block 1
            // and takes no hold meant for a call after it.
            if genesis_call && !matches!(s.steps.front(), Some(Step::Answer(m, _)) if *m == method)
            {
                return RawValue::from_string(
                    serde_json::json!(Network::signet().known_block().1).to_string(),
                )
                .map_err(|_| Failure::Http { status: 200 });
            }
            match s.steps.front() {
                Some(Step::Hold(_)) => match s.steps.pop_front() {
                    Some(Step::Hold(rx)) => Some(rx),
                    _ => None,
                },
                _ => None,
            }
        };
        if let Some(rx) = hold {
            // Waits for the test's go (a plain receive, no timeout).
            let _ = rx.recv();
        }
        let mut s = self.script();
        match s.steps.front() {
            Some(Step::Answer(m, _)) if *m == method => match s.steps.pop_front() {
                Some(Step::Answer(_, Ok(text))) => {
                    RawValue::from_string(text).map_err(|_| Failure::Http { status: 200 })
                }
                Some(Step::Answer(_, Err(f))) => Err(f),
                _ => Err(Failure::NoReply),
            },
            _ => Err(Failure::NoReply),
        }
    }
}
