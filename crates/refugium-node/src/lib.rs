//! `refugium-node`: the round's Bitcoin Core client (plan lane D23, D23-2;
//! UI spec §4.2.1). GUI-free, with no timer of any kind (ruling S1, "No
//! background watching"): Refugium calls Bitcoin Core only inside a job the
//! holder started.
//!
//! - [`core`]: the `Core` trait, one method per RPC the round calls.
//! - [`http`]: its HTTP/1.1 JSON-RPC 1.0 client; [`cookie`]: the cookie and
//!   the Cookie file default.
//! - [`checks`]: the Connect, checks 1 to 9.
//! - [`reply`]: Node not reachable's reasons and "Replies after Connect".
//! - [`job`]: the jobs table and the one-job lock; [`identity`]: what a job's result is known by.
//! - [`node`]: the node states, "Which values a job uses", the session tip
//!   and the signet challenge line.
//! - [`discover`]: R2's node discovery (candidates from the remembered cookie
//!   files, the OS defaults and running Core processes; the genesis check).
//! - [`remembered`]: the remembered cookie files (`cookie-paths`).
//! - `fake` (debug assertions only): `ScriptedCore`.

pub mod birth;
pub mod checks;
pub mod cookie;
pub mod core;
pub mod discover;
#[cfg(debug_assertions)]
pub mod fake;
pub mod http;
pub mod identity;
pub mod job;
pub mod node;
pub mod procs;
pub mod remembered;
pub mod reply;
