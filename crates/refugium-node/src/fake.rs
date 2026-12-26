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
    /// Record `event`, wait at a hold, then answer `method` from the script.
    fn answer(&mut self, event: Event, method: Method) -> CallResult {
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
