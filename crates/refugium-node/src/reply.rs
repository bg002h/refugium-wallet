//! "Node not reachable" and its reasons U1 to U7, and "Replies after Connect"
//! (UI §4.2.1, rows R1 to R4, R6, R8 to R14): once a Connect has given
//! Synced, every reply to every call of every other job is classified here,
//! the first matching row deciding.

use std::path::{Path, PathBuf};

use crate::checks;
use crate::cookie::CookieReadError;
use crate::core::{CallResult, Failure, Method};
use crate::job::JobKind;
use crate::node::{Clock, Network};

/// Why Bitcoin Core cannot be reached (UI §4.2.1 table "Node not reachable").
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The cookie file does not exist (check 1, row R12).
    U1 {
        /// The cookie file's path.
        path: PathBuf,
    },
    /// The cookie file exists but cannot be read (check 1, row R12).
    U1a {
        /// The cookie file's path.
        path: PathBuf,
        /// The read error.
        error: CookieReadError,
    },
    /// No HTTP reply (check 2, row R4).
    U2 {
        /// The port the job used.
        port: u16,
    },
    /// An HTTP 503 reply whose body is not a JSON-RPC reply (check 2, row R4).
    U3,
    /// JSON-RPC error -28 (check 2a, row R2).
    U4 {
        /// The error's message, verbatim.
        message: String,
    },
    /// HTTP 401 (check 3, row R1).
    U5 {
        /// The cookie file's path.
        path: PathBuf,
    },
    /// JSON-RPC error -18 (row R3).
    U6,
    /// Another cookie than the latest Connect's (row R13).
    U7,
}

impl Reason {
    /// The reason's own text.
    pub fn reason_text(&self) -> String {
        match self {
            Reason::U1 { path } => format!(
                "it cannot read the cookie file {}. Bitcoin Core writes it when it starts with \
                 `-signet` and removes it when it stops; Refugium signs in with the cookie file \
                 only in this version",
                path.display()
            ),
            Reason::U1a { path, error } => {
                format!(
                    "it cannot read the cookie file {} ({})",
                    path.display(),
                    error.text
                )
            }
            Reason::U2 { port } => format!(
                "no node answers at 127.0.0.1:{port}. Start Bitcoin Core with `-signet` and \
                 `-server`, or correct the port"
            ),
            Reason::U3 => "Bitcoin Core is shutting down".to_owned(),
            Reason::U4 { message } => format!("Bitcoin Core is starting: {message}"),
            Reason::U5 { path } => format!(
                "Bitcoin Core refused the sign-in from the cookie file {}",
                path.display()
            ),
            Reason::U6 => {
                "Bitcoin Core has not loaded this setup's wallet: it has restarted".to_owned()
            }
            Reason::U7 => "Bitcoin Core has restarted since Refugium connected".to_owned(),
        }
    }

    /// The state's text, with the reason.
    pub fn text(&self) -> String {
        format!(
            "Refugium cannot reach Bitcoin Core: {}. Press Retry when Bitcoin Core is running.",
            self.reason_text()
        )
    }
}

/// Which of checks 5, 6 and 7 a tip read failed (row R14).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipCheck {
    /// Check 5: the chain is not signet.
    Network,
    /// Check 6: still syncing.
    Syncing,
    /// Check 7: the tip is more than 2 hours old.
    TipOld,
}

/// What a reply means for the job that got it: the row that matched, as a
/// value, with the text the spec gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    /// Rows R1 to R4, R12 and R13: the job ends; the node state becomes
    /// Node not reachable.
    NotReachable {
        /// The row's reason.
        reason: Reason,
    },
    /// Row R6: `loadwallet`'s -35 in a run; the run goes on at item 4.
    GoOnAtItem4,
    /// Row R8: a run's call refused; the run ends in Core refused.
    CoreRefused {
        /// The call.
        method: Method,
        /// The error's message, verbatim (the HTTP status for a body that is
        /// not a JSON-RPC reply).
        message: String,
    },
    /// Row R9: `walletcreatefundedpsbt` refused; Build ends in Not built.
    NotBuilt {
        /// The error's message, verbatim (the HTTP status for a body that is
        /// not a JSON-RPC reply).
        message: String,
    },
    /// Row R10: any other call of a job that is not a run; the job ends.
    JobError {
        /// The call.
        method: Method,
        /// "Bitcoin Core answered <method> with an error: …."
        text: String,
    },
    /// Row R14: the job's tip read failed check 5, 6 or 7; the job ends.
    TipCheckFailed {
        /// The check.
        check: TipCheck,
        /// That check's text, with the job's own button for "Retry".
        text: String,
    },
    /// Row R11: a null `error`; the result is used.
    Used,
}

impl Reply {
    /// Whether this reply ends the job that got it.
    pub fn ends_job(&self) -> bool {
        !matches!(self, Reply::GoOnAtItem4 | Reply::Used)
    }

    /// The text shown for it, if it has one of its own.
    pub fn text(&self) -> Option<String> {
        match self {
            Reply::NotReachable { reason } => Some(reason.text()),
            Reply::CoreRefused { method, message } => {
                Some(format!("Bitcoin Core refused {}: {message}", method.name()))
            }
            Reply::NotBuilt { message } => Some(format!("Bitcoin Core refused: {message}")),
            Reply::JobError { text, .. } | Reply::TipCheckFailed { text, .. } => Some(text.clone()),
            Reply::GoOnAtItem4 | Reply::Used => None,
        }
    }
}

/// "The HTTP status" of a body that is not a JSON-RPC reply, as shown in a
/// text (D23-2 STOP 3a, PROVISIONAL, `design/agent-reports/gui-d23-2-stops-decided.md`).
pub fn http_status_text(status: u16) -> String {
    format!("HTTP {status}")
}

/// "The RPC error's code and message, verbatim", or the HTTP status.
pub fn error_detail(f: &Failure) -> String {
    match f {
        Failure::Rpc { code, message } => format!("{code} {message}"),
        Failure::Http { status } => http_status_text(*status),
        Failure::NoReply => "no reply".to_owned(),
        Failure::CookieMissing | Failure::CookieUnreadable(_) | Failure::CookieChanged => {
            "no request was sent".to_owned()
        }
    }
}

/// Rows R8 and R9's message: the error's message, or the HTTP status.
fn message_of(f: &Failure) -> String {
    match f {
        Failure::Rpc { message, .. } => message.clone(),
        other => error_detail(other),
    }
}

/// The call a reply answers.
#[derive(Clone, Debug)]
pub struct CallContext<'a> {
    /// The job that made it (never a Connect: its calls follow the checks table).
    pub kind: JobKind,
    /// The call.
    pub method: Method,
    /// Whether it is the job's first call.
    pub first: bool,
    /// The port the job uses.
    pub port: u16,
    /// The cookie file the job uses.
    pub cookie_file: &'a Path,
    /// The network checks 5 to 7 hold the tip to.
    pub network: Network,
}

/// Classify one reply by "Replies after Connect": the first row that matches
/// decides (R12, R13, R1, R2, R3, R4, R6, R8, R9, R10, R14, R11).
pub fn classify(ctx: &CallContext<'_>, result: &CallResult, clock: &dyn Clock) -> Reply {
    let unreachable = |reason| Reply::NotReachable { reason };
    match result {
        Err(Failure::CookieMissing | Failure::CookieUnreadable(_)) => unreachable(Reason::U1 {
            path: ctx.cookie_file.to_path_buf(),
        }),
        Err(Failure::CookieChanged) => unreachable(Reason::U7),
        Err(Failure::Http { status: 401 }) => unreachable(Reason::U5 {
            path: ctx.cookie_file.to_path_buf(),
        }),
        Err(Failure::Rpc { code: -28, message }) => unreachable(Reason::U4 {
            message: message.clone(),
        }),
        Err(Failure::Rpc { code: -18, .. }) => unreachable(Reason::U6),
        Err(Failure::NoReply) => unreachable(Reason::U2 { port: ctx.port }),
        Err(Failure::Http { status: 503 }) => unreachable(Reason::U3),
        Err(Failure::Rpc { code: -35, .. })
            if ctx.kind == JobKind::Run && ctx.method == Method::LoadWallet =>
        {
            Reply::GoOnAtItem4
        }
        Err(f) if ctx.kind == JobKind::Run => Reply::CoreRefused {
            method: ctx.method,
            message: message_of(f),
        },
        Err(f) if ctx.method == Method::WalletCreateFundedPsbt => Reply::NotBuilt {
            message: message_of(f),
        },
        Err(f) => job_error(ctx.method, f),
        Ok(raw) => {
            if !(ctx.first && ctx.kind.reads_tip() && ctx.method == Method::GetBlockchainInfo) {
                return Reply::Used;
            }
            match checks::chain_info(raw) {
                None => job_error(ctx.method, &Failure::Http { status: 200 }),
                Some(info) => match checks::tip_checks(&info, ctx.network, clock) {
                    Ok(_) => Reply::Used,
                    Err(fail) => Reply::TipCheckFailed {
                        check: fail.check(),
                        text: fail.text(ctx.kind.button().unwrap_or("Retry")),
                    },
                },
            }
        }
    }
}

fn job_error(method: Method, f: &Failure) -> Reply {
    Reply::JobError {
        method,
        text: format!(
            "Bitcoin Core answered {} with an error: {}.",
            method.name(),
            error_detail(f)
        ),
    }
}
