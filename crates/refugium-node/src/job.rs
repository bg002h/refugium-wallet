//! "One Core job at a time" (UI §4.2.1, Brian's ruling (A)): every call
//! belongs to exactly one job, and at most one job runs. A job ends when its
//! last call has returned, or when a row of "Replies after Connect" ends it;
//! after that it sends nothing.

use serde_json::value::RawValue;
use serde_json::{Map, Value};

use crate::core::{CallResult, Core, Failure, Method};
use crate::identity::Identity;
use crate::node::{Clock, Ticket, Tip};
use crate::reply::{self, CallContext, Reason, Reply};

/// A call's parameters: positional, or by name.
enum Params {
    List(Vec<Value>),
    Named(Map<String, Value>),
}

/// The Run's line while the run waits at §12.1 item 3's screen (the wallet
/// file) for the holder's answer: nothing runs then, so "Bitcoin Core is
/// setting up …" would be untrue (walk1 M-2; spec erratum D24-E5, ratified
/// by Brian 2026-10-21). "Restore's card" (erratum D24-E9, ratified by
/// Brian 2026-10-21: FOLLOWUPS `walk1-nits-provisional`), as in the Check's
/// and the Run's lines: on Create, "the card" read as the minted card (walk1 N-7).
pub const RUN_WAITS_LINE: &str = "Refugium Wallet is waiting for your answer about Bitcoin Core's wallet file: open Restore, step 6, and press 'Create the wallet' or 'Back'. Restore's Refugium plate, key plates and seat checks can change after that.";

/// The seven jobs of the jobs table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum JobKind {
    /// The start-up try, the Node screen's Connect, a node state's Retry.
    Connect,
    /// Restore step 5's Check.
    Check,
    /// §12.1 step 6's items 2 to 7.
    Run,
    /// Create step 4's Mint, and a consent tick at step 4.
    Mint,
    /// Opening Balance; its Refresh.
    BalanceRead,
    /// Opening Receive; its Refresh.
    ReceiveRead,
    /// Send's "Build PSBT".
    Build,
}

impl JobKind {
    /// Every job, in the jobs table's order.
    pub const ALL: [JobKind; 7] = [
        JobKind::Connect,
        JobKind::Check,
        JobKind::Run,
        JobKind::Mint,
        JobKind::BalanceRead,
        JobKind::ReceiveRead,
        JobKind::Build,
    ];

    /// The job's line, shown beside every input that starts a job while it runs.
    pub fn line(self) -> &'static str {
        match self {
            JobKind::Connect => "Refugium Wallet is connecting to Bitcoin Core.",
            // "Restore's card": these two lines also show beside Create's
            // Mint, where "the card" read as the minted card (walk1 N-7;
            // erratum D24-E9, ratified 2026-10-21).
            JobKind::Check => {
                "mr is checking this Refugium. Restore's Refugium plate, key plates and seat checks can change when it ends."
            }
            JobKind::Run => {
                "Bitcoin Core is setting up this Refugium's wallet. Restore's Refugium plate, key plates and seat checks can change when it ends."
            }
            JobKind::Mint => "Refugium Wallet is minting the Refugium.",
            JobKind::BalanceRead => {
                "Refugium Wallet is reading this Refugium's amounts from Bitcoin Core."
            }
            JobKind::ReceiveRead => "Refugium Wallet is finding an unused address.",
            JobKind::Build => "Refugium Wallet is building the PSBT.",
        }
    }

    /// Whether its first call is `getblockchaininfo`, held to checks 5 to 7
    /// (row R14; "The node at each job's start").
    pub fn reads_tip(self) -> bool {
        matches!(
            self,
            JobKind::Check
                | JobKind::Mint
                | JobKind::BalanceRead
                | JobKind::ReceiveRead
                | JobKind::Build
        )
    }

    /// Whether that read is "the tip" the session tip follows (UI §4.2.1:
    /// "The tip a Check, a Mint, a Receive read or a Build uses").
    pub fn sets_session_tip(self) -> bool {
        matches!(
            self,
            JobKind::Check | JobKind::Mint | JobKind::ReceiveRead | JobKind::Build
        )
    }

    /// The job's own button, for row R14's text.
    pub fn button(self) -> Option<&'static str> {
        match self {
            JobKind::Check => Some("Check"),
            JobKind::Mint => Some("Mint"),
            JobKind::BalanceRead | JobKind::ReceiveRead => Some("Recheck balance"),
            JobKind::Build => Some("Build PSBT"),
            JobKind::Connect | JobKind::Run => None,
        }
    }
}

/// The lock was held: the running job and its line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Busy {
    /// The job that holds the lock.
    pub running: JobKind,
    /// Its line, verbatim.
    pub line: &'static str,
}

/// Proof of holding the lock; given back to release it.
#[derive(Debug)]
pub struct JobToken {
    kind: JobKind,
    id: Identity,
}

impl JobToken {
    /// The job that holds it.
    pub fn kind(&self) -> JobKind {
        self.kind
    }
}

/// At most one job at a time, of any kind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JobLock {
    running: Option<(JobKind, Identity)>,
}

impl JobLock {
    /// Take the lock for a job of `kind`, or say which job holds it.
    pub fn take(&mut self, kind: JobKind) -> Result<JobToken, Busy> {
        match &self.running {
            Some((running, _)) => Err(Busy {
                running: *running,
                line: running.line(),
            }),
            None => {
                let id = Identity::new();
                self.running = Some((kind, id.clone()));
                Ok(JobToken { kind, id })
            }
        }
    }

    /// Give the lock back. A job that was stopped holds it no longer: its token frees nothing.
    pub fn release(&mut self, token: JobToken) {
        if self.holds(&token) {
            self.running = None;
        }
    }

    /// Whether the job of `token` holds the lock.
    pub fn holds(&self, token: &JobToken) -> bool {
        self.running.as_ref().is_some_and(|(_, id)| *id == token.id)
    }

    /// Take the lock from the job that holds it.
    pub fn stop(&mut self) {
        self.running = None;
    }

    /// The job that holds it.
    pub fn running(&self) -> Option<JobKind> {
        self.running.as_ref().map(|(kind, _)| *kind)
    }
}

/// How a job other than a Connect ended.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JobEnd {
    /// The reply whose row ended it; `None` when its last call returned.
    pub reply: Option<Reply>,
    /// The tip its first call read, when that read is the tip and passed
    /// checks 5 to 7.
    pub tip: Option<Tip>,
}

/// A job other than a Connect, running: each call goes through the replies
/// table, and once a row has ended the job no call of it is sent.
pub struct JobRun<'a> {
    ticket: &'a Ticket,
    core: &'a mut dyn Core,
    clock: &'a dyn Clock,
    calls: usize,
    ended: Option<Reply>,
    tip: Option<Tip>,
}

impl<'a> JobRun<'a> {
    /// The job the ticket names, on this Core.
    pub fn new(ticket: &'a Ticket, core: &'a mut dyn Core, clock: &'a dyn Clock) -> Self {
        JobRun {
            ticket,
            core,
            clock,
            calls: 0,
            ended: None,
            tip: None,
        }
    }

    /// The network the job runs on.
    pub fn network(&self) -> crate::node::Network {
        self.ticket.network()
    }

    /// The Core version the job's requests are made for ([`Ticket::version`]).
    pub fn version(&self) -> Option<u64> {
        self.ticket.version()
    }

    /// One call. `Ok` is row R11's result; `Err` is any other row's reply
    /// (R6's `GoOnAtItem4` does not end the job). After the job has ended,
    /// every call returns the reply that ended it and sends nothing.
    pub fn call(
        &mut self,
        wallet: Option<&str>,
        method: Method,
        params: Vec<Value>,
    ) -> Result<Box<RawValue>, Reply> {
        self.send(wallet, method, Params::List(params), false)
    }

    /// One call with named parameters (`createwallet`), as [`Self::call`].
    pub fn call_named(
        &mut self,
        wallet: Option<&str>,
        method: Method,
        params: Map<String, Value>,
    ) -> Result<Box<RawValue>, Reply> {
        self.send(wallet, method, Params::Named(params), false)
    }

    /// One call as [`Self::call`] sends and counts it, its answer classified by no row: the reader
    /// of the chain asks again after some failures. [`Self::fail`] takes one that ends the job.
    /// After the job has ended nothing is sent.
    pub fn call_raw(
        &mut self,
        wallet: Option<&str>,
        method: Method,
        params: Vec<Value>,
    ) -> CallResult {
        if self.ended.is_some() {
            return Err(Failure::NoReply);
        }
        self.calls += 1;
        self.core.call(wallet, method, params)
    }

    /// The reply for a failure of [`Self::call_raw`]; it ends the job as a failed [`Self::call`].
    pub fn fail(&mut self, method: Method, failure: Failure) -> Reply {
        if let Some(r) = &self.ended {
            return r.clone();
        }
        let r = reply::classify(&self.context(method, false), &Err(failure), self.clock);
        self.ended = Some(r.clone());
        r
    }

    /// What the replies table is told of a call.
    fn context(&self, method: Method, first: bool) -> CallContext<'a> {
        let values = self.ticket.values();
        CallContext {
            kind: self.ticket.kind(),
            method,
            first,
            button: self.ticket.button(),
            port: values.port,
            cookie_file: &values.cookie_file,
            network: self.ticket.network(),
        }
    }

    /// Read the cookie file once more and send nothing (UI §12.1 item 7,
    /// after its last reply). A file that cannot be read (row R12) or holds
    /// another cookie (row R13) ends the job, as before a request.
    pub fn check_cookie(&mut self) -> Result<(), Reply> {
        if let Some(r) = &self.ended {
            return Err(r.clone());
        }
        match self.core.check_cookie() {
            Ok(()) => Ok(()),
            Err(f) => {
                let values = self.ticket.values();
                let path = values.cookie_file.clone();
                let reason = match f {
                    Failure::CookieChanged => Reason::U7,
                    Failure::CookieUnreadable(error) => Reason::U1a { path, error },
                    Failure::CookieMissing
                    | Failure::NoReply
                    | Failure::Http { .. }
                    | Failure::Rpc { .. } => Reason::U1 { path },
                };
                let r = Reply::NotReachable { reason };
                self.ended = Some(r.clone());
                Err(r)
            }
        }
    }

    /// Optional parent-block data for a relative time lock. A missing block
    /// disables that payment only. Transport, session and chain failures
    /// still end the job under the ordinary reply rules.
    pub fn parent_time(&mut self, height: u64) -> Option<(String, u64)> {
        use serde_json::json;
        let raw = self
            .send(
                None,
                Method::GetBlockHash,
                Params::List(vec![json!(height)]),
                true,
            )
            .ok()?;
        let hash: String = serde_json::from_str(raw.get()).ok()?;
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let raw = self
            .send(
                None,
                Method::GetBlockHeader,
                Params::List(vec![json!(hash)]),
                true,
            )
            .ok()?;
        let header: Value = serde_json::from_str(raw.get()).ok()?;
        if header.get("hash").is_some_and(|h| h != &hash)
            || header
                .get("height")
                .is_some_and(|h| h.as_u64() != Some(height))
        {
            return None;
        }
        let time = header.get("mediantime")?.as_u64()?;
        (time > 0).then_some((hash, time))
    }

    fn send(
        &mut self,
        wallet: Option<&str>,
        method: Method,
        params: Params,
        optional_time: bool,
    ) -> Result<Box<RawValue>, Reply> {
        if let Some(r) = &self.ended {
            return Err(r.clone());
        }
        let first = self.calls == 0;
        self.calls += 1;
        let result = match params {
            Params::List(p) => self.core.call(wallet, method, p),
            Params::Named(p) => self.core.call_named(wallet, method, p),
        };
        let ctx = self.context(method, first);
        let (r, checked_tip) = reply::classify_with_tip(&ctx, &result, self.clock);
        match (r, result) {
            (Reply::Used, Ok(raw)) => {
                if let Some(tip) = checked_tip {
                    self.tip = Some(tip);
                }
                Ok(raw)
            }
            (r, _) => {
                // C3b item 3 (G2-W7): a `gettransaction` that gets no usable answer (it only dates an
                // Activity row) never ends the job, unless the cookie or its login is the trouble.
                let soft = method == Method::GetTransaction
                    && !matches!(
                        &r,
                        Reply::NotReachable {
                            reason: Reason::U1 { .. }
                                | Reason::U1a { .. }
                                | Reason::U5 { .. }
                                | Reason::U7
                        }
                    );
                let missing_time = optional_time
                    && matches!(method, Method::GetBlockHash | Method::GetBlockHeader)
                    && matches!(r, Reply::JobError { .. });
                if r.ends_job() && !soft && !missing_time {
                    self.ended = Some(r.clone());
                }
                Err(r)
            }
        }
    }

    /// The tip its first call read, once that read is the tip and passed
    /// checks 5 to 7 (the tip a Check, a Mint, a Receive read or a Build
    /// uses, UI §4.2.1).
    pub fn tip(&self) -> Option<Tip> {
        self.tip
    }

    /// How it ended, for [`crate::node::Node::finish_job`].
    pub fn end(self) -> JobEnd {
        JobEnd {
            reply: self.ended,
            tip: self.tip,
        }
    }
}
