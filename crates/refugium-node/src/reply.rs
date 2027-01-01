//! "Node not reachable" and its reasons U1 to U7, and "Replies after Connect"
//! (UI §4.2.1, rows R1 to R4, R8 to R14): once a Connect has given
//! Synced, every reply to every call of every other job is classified here,
//! the first matching row deciding.

use std::path::{Path, PathBuf};

use crate::checks;
use crate::cookie::{CookieReadError, ReadKind};
use crate::core::{CallResult, Failure, Method};
use crate::job::JobKind;
use crate::node::{Clock, Kind, Network, Tip};

/// Why Bitcoin Core cannot be reached (UI §4.2.1 table "Node not reachable").
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The cookie file does not exist (check 1, row R12): reading it fails
    /// with `NotFound`.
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
        /// The port the call went to: a node on another port is the likely cause.
        port: u16,
    },
    /// JSON-RPC error -18 (row R3).
    U6,
    /// Another cookie than the latest Connect's (row R13).
    U7,
}

/// Reason U1's whole state text (UI §4.2.1, D24-E15; PROVISIONAL P-1), with
/// `<path>` for the cookie file's path.
pub const U1_TEXT: &str = "Refugium Wallet cannot reach Bitcoin Core: there is no cookie file at <path>. If Bitcoin Core is not running on signet, start it with -signet and -server, then press Retry. If it is running on signet but was started without -server (the Bitcoin Core app needs -server, server=1 in its bitcoin.conf, or its option \"Enable RPC server\"), restart it with that, then press Retry. If it is running on signet with -server, it keeps its files in another folder: on the Node screen, put in Cookie file the file signet/.cookie inside the folder it was started with (its -datadir), or the file its -rpccookiefile names, then press Connect. A Bitcoin Core started with -rpcpassword writes no cookie file, and Refugium Wallet signs in with the cookie file only in this version.";
/// Reason U1a's head (PROVISIONAL P-1), with `<path>` and `<error>` (the
/// error's text, as the system gives it).
pub const U1A_HEAD: &str =
    "Refugium Wallet cannot reach Bitcoin Core: it cannot read the cookie file <path> (<error>).";
/// U1a's ending when the path is a folder (PROVISIONAL P-1).
pub const U1A_FOLDER: &str = "This is a folder: Cookie file needs the file .cookie in the \
signet folder inside the folder Bitcoin Core was started with (its -datadir). Put that file in \
Cookie file, then press Connect.";
/// Reason U1's whole state text on Bitcoin's main network, with `<path>`.
pub const U1_MAIN_TEXT: &str = "Refugium Wallet cannot reach Bitcoin Core: there is no cookie file at <path>. If Bitcoin Core is not running, start it with -server and without a test network option such as -signet (or a line such as signet=1 in its bitcoin.conf), then press Retry. If it is running but was started without -server (the Bitcoin Core app needs -server, server=1 in its bitcoin.conf, or its option \"Enable RPC server\"), restart it with that, then press Retry. If it is running with -server on a test network, restart it without the test network option, then press Retry. If it is running with -server and keeps its files in another folder: on the Node screen, put in Cookie file the file .cookie inside Bitcoin Core's data folder (its -datadir, or the folder chosen when the Bitcoin Core app was first started: the app shows it as Datadir, under Window > Information), or the file its -rpccookiefile names, then press Connect. A Bitcoin Core started with -rpcpassword writes no cookie file, and Refugium Wallet signs in with the cookie file only in this version.";
/// U1a's ending when the path is a folder, on Bitcoin's main network.
pub const U1A_FOLDER_MAIN: &str = "This is a folder: Cookie file needs the file .cookie inside Bitcoin Core's data folder (its -datadir, or the folder chosen when the Bitcoin Core app was first started: the app shows it as Datadir, under Window > Information), not in a folder below it. Put that file in Cookie file, then press Connect.";
/// U1a's ending for a permission refusal (PROVISIONAL P-1).
pub const U1A_PERMISSION: &str =
    "Run Refugium Wallet as the user that runs Bitcoin Core, then press Retry.";
/// U1a's ending for any other error (PROVISIONAL P-1).
pub const U1A_OTHER: &str =
    "Put in Cookie file the cookie file Bitcoin Core wrote, then press Connect.";

/// `template` with its first `<key>` replaced by `value`, read once left to
/// right (a path holding `<error>` is not filled again).
fn fill(template: &str, key: &str, value: &str) -> (String, String) {
    match template.split_once(key) {
        Some((a, b)) => (format!("{a}{value}"), b.to_owned()),
        None => (template.to_owned(), String::new()),
    }
}

impl Reason {
    /// The state's text: U1's and U1a's whole texts, and for U2 to U7
    /// "Refugium cannot reach Bitcoin Core: <reason>. Press Retry when
    /// Bitcoin Core is running."
    pub fn text(&self) -> String {
        let network = Network::session();
        let main = network.kind() == Kind::Main;
        let chain = network.chain();
        let wrap = |reason: String| {
            format!(
                "Refugium Wallet cannot reach Bitcoin Core: {reason}. Press Retry when Bitcoin Core is running."
            )
        };
        match self {
            Reason::U1 { path } => {
                let text = if main {
                    U1_MAIN_TEXT.to_owned()
                } else {
                    U1_TEXT.replace("signet", chain)
                };
                let (a, b) = fill(&text, "<path>", &path.display().to_string());
                format!("{a}{b}")
            }
            Reason::U1a { path, error } => {
                let (a, rest) = fill(U1A_HEAD, "<path>", &path.display().to_string());
                let (b, c) = fill(&rest, "<error>", &error.text);
                let ending = match error.kind {
                    ReadKind::Folder if main => U1A_FOLDER_MAIN,
                    ReadKind::Folder => U1A_FOLDER,
                    ReadKind::PermissionDenied => U1A_PERMISSION,
                    ReadKind::Other => U1A_OTHER,
                };
                format!("{a}{b}{c} {}", ending.replace("signet", chain))
            }
            Reason::U2 { port } if main => wrap(format!(
                "no node answers at 127.0.0.1:{port}. Start Bitcoin Core with -server and \
                 without a test network option such as -signet (or a line such as signet=1 in \
                 its bitcoin.conf), or correct the port"
            )),
            Reason::U2 { port } => wrap(format!(
                "no node answers at 127.0.0.1:{port}. Start Bitcoin Core with -{chain} and \
                 -server, or correct the port"
            )),
            Reason::U3 => wrap("Bitcoin Core is shutting down".to_owned()),
            Reason::U4 { message } => wrap(format!("Bitcoin Core is starting: {message}")),
            // Not wrapped: "Press Retry" cannot help when Core runs on another port, so this
            // says the port tried and sends the holder to the fields (walk 12-05 F9).
            Reason::U5 { path, port } => format!(
                "Bitcoin Core at 127.0.0.1:{port} refused the sign-in from the cookie file {}: \
                 check that the port belongs to the node that wrote this cookie file, then press Connect.",
                path.display()
            ),
            Reason::U6 => {
                wrap("Refugium Wallet has not read this Refugium's payments yet".to_owned())
            }
            Reason::U7 => {
                wrap("Bitcoin Core has restarted since Refugium Wallet connected".to_owned())
            }
        }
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
        !matches!(self, Reply::Used)
    }

    /// The text shown for it, if it has one of its own.
    pub fn text(&self) -> Option<String> {
        match self {
            Reply::NotReachable { reason } => Some(reason.text()),
            Reply::CoreRefused { method, message } => {
                Some(format!("Bitcoin Core refused {}: {message}", method.name()))
            }
            Reply::NotBuilt { message } => Some(format!("The payment was not built: {message}")),
            Reply::JobError { text, .. } | Reply::TipCheckFailed { text, .. } => Some(text.clone()),
            Reply::Used => None,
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

/// Whether `failure` of `method` says that the chain moved while it was read: a block that is no
/// longer in it, or a height above its new tip.
pub fn not_in_chain(method: Method, failure: &Failure) -> bool {
    let Failure::Rpc { code, message } = failure else {
        return false;
    };
    matches!(method, Method::GetBlockHash | Method::GetDescriptorActivity)
        && matches!(
            (*code, message.as_str()),
            (
                -8,
                "Block is not in main chain" | "Block height out of range"
            ) | (-5, "Block not found")
        )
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
    /// The name of the button that started the job (row R14's text).
    pub button: Option<&'static str>,
    /// The port the job uses.
    pub port: u16,
    /// The cookie file the job uses.
    pub cookie_file: &'a Path,
    /// The network checks 5 to 7 hold the tip to.
    pub network: Network,
}

/// Classify one reply by "Replies after Connect": the first row that matches
/// decides (R12, R13, R1, R2, R3, R4, R8, R9, R10, R14, R11).
pub fn classify(ctx: &CallContext<'_>, result: &CallResult, clock: &dyn Clock) -> Reply {
    classify_with_tip(ctx, result, clock).0
}

/// Carry the accepted R14 tip through to the job without checking its age a second time.
pub(crate) fn classify_with_tip(
    ctx: &CallContext<'_>,
    result: &CallResult,
    clock: &dyn Clock,
) -> (Reply, Option<Tip>) {
    let unreachable = |reason| Reply::NotReachable { reason };
    let reply = match result {
        Err(Failure::CookieMissing) => unreachable(Reason::U1 {
            path: ctx.cookie_file.to_path_buf(),
        }),
        Err(Failure::CookieUnreadable(e)) => unreachable(Reason::U1a {
            path: ctx.cookie_file.to_path_buf(),
            error: e.clone(),
        }),
        Err(Failure::CookieChanged) => unreachable(Reason::U7),
        Err(Failure::Http { status: 401 }) => unreachable(Reason::U5 {
            path: ctx.cookie_file.to_path_buf(),
            port: ctx.port,
        }),
        Err(Failure::Rpc { code: -28, message }) => unreachable(Reason::U4 {
            message: message.clone(),
        }),
        Err(Failure::Rpc { code: -18, .. }) => unreachable(Reason::U6),
        Err(Failure::NoReply) => unreachable(Reason::U2 { port: ctx.port }),
        Err(Failure::Http { status: 503 }) => unreachable(Reason::U3),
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
                return (Reply::Used, None);
            }
            match checks::chain_info(raw) {
                None => job_error(ctx.method, &Failure::Http { status: 200 }),
                Some(info) => match checks::tip_checks(&info, ctx.network, clock) {
                    Ok(tip) => return (Reply::Used, Some(tip)),
                    Err(fail) => Reply::TipCheckFailed {
                        check: fail.check(),
                        text: fail.text(ctx.button.unwrap_or("Retry")),
                    },
                },
            }
        }
    };
    (reply, None)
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
