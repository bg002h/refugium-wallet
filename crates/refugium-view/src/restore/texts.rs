//! The round's Restore texts, verbatim from UI spec §12.1 (and §4.2.1's
//! jobs table for Check's line).

pub use refugium_words::restore::*;

use super::lock_diag::{HolderView, Liveness, LockNote, LockWaiting};
use super::scan_record::Unwritable;

/// §12.1's step table: each step's screen, in the rail's order.
pub const STEP_TITLES: [&str; 6] = [
    "Node",
    "Refugium plate",
    "Key plates",
    "Seat checks",
    "Check",
    "Watch wallet",
];

/// §12.1 step 5: the job's button.
pub const CHECK_LABEL: &str = "Check";

/// The verify stdout line that gives "Set id" (`crates/mr-cli/src/verify.rs:630`).
pub const SET_ID_PREFIX: &str = "set id: ";

/// verify's last stdout line when every check passed (`crates/mr-cli/src/verify.rs:985`).
pub const VERIFY_PASSED: &str = "verify: passed";
/// The start of verify's last stdout line when a seat is only filled
/// (`crates/mr-cli/src/verify.rs:982`, `1215`, `1219`).
pub const VERIFY_PASSED_BUT: &str = "verify: passed, but ";

// ---- step 6 (§12.1 "Step 6, Watch wallet", the elapsed-time display) ----------

/// §12.1 item 8 [W3d]: what the watch wallet holds, `n` the run's last
/// `getwalletinfo` `txcount`.
pub fn holds_text(n: u64) -> String {
    match n {
        0 => "When this run ended, this Refugium's watch wallet in Bitcoin Core held no transactions.".to_owned(),
        1 => "When this run ended, this Refugium's watch wallet in Bitcoin Core held 1 transaction.".to_owned(),
        _ => format!(
            "When this run ended, this Refugium's watch wallet in Bitcoin Core held {} transactions.",
            mr_codec::tip::fmt_int(i128::from(n))
        ),
    }
}
/// §12.1 item 3 (row E8).
pub const WALLET_FILE_BACK_LABEL: &str = "Back";
/// §12.1 rows E2 and E3: the flow's own Back.
pub const BACK_LABEL: &str = "Back";

/// §12.1 item 5a: the rescan offer (amber; rescan ruling 2026-10-21,
/// wording ratified, Brian 2026-10-21 ratification batch).
pub const OFFER_TEXT: &str = "Refugium Wallet has no record that Bitcoin Core finished a scan of the chain for this Refugium's wallet in this session or the last 24 hours. If a scan was cut short, amounts and addresses can miss payments. A rescan scans the whole chain again: hours without -blockfilterindex=1, and amounts and addresses wait until it ends. You can go on watching without one.";

/// §12.1 item 5c: while the rescan the holder asked for runs (amber).
pub const RESCAN_TEXT: &str = "Bitcoin Core is scanning the whole chain for this Refugium's wallet again, as you asked (hours without -blockfilterindex=1). Amounts and addresses show when it ends.";

/// Erratum D24-E10 (wording ratified, Brian 2026-10-21 ratification batch;
/// item 15's line changed): step 6's lines while a scan record
/// write waits for the lock, after the run's own: who holds the lock, and
/// what Cancel does.
pub fn lock_wait_lines(w: &LockWaiting) -> Vec<String> {
    let held = match &w.holder {
        HolderView::Unknown => {
            "The lock file does not say which process holds it (unknown holder).".to_owned()
        }
        HolderView::Known {
            holder: h,
            liveness,
        } => match liveness {
            Liveness::Running => format!(
                "The lock is held by Refugium Wallet process {} on this computer ({}), which is still running.",
                h.pid, h.host
            ),
            // Ratification batch item 15 (D24-E10 amended): the lock IS
            // held while the wait goes on; the process the file names is gone.
            Liveness::NotRunning => format!(
                "The lock file names Refugium Wallet process {} on this computer ({}), which is no longer running, so another process holds the lock now.",
                h.pid, h.host
            ),
            Liveness::CannotTell => format!(
                "The lock is held by Refugium Wallet process {} on this computer ({}); Refugium Wallet cannot tell whether it is still running.",
                h.pid, h.host
            ),
            Liveness::OtherHost => format!(
                "The lock is held by Refugium Wallet process {} on another computer, {}; Refugium Wallet cannot check from here whether it is still running.",
                h.pid, h.host
            ),
        },
    };
    vec![
        format!(
            "Another Refugium Wallet is writing its scan record, so this one is waiting for its lock file, {}.",
            w.lock_file.display()
        ),
        held,
        "Cancel stops waiting and leaves the scan record as it is.".to_owned(),
    ]
}

/// Erratum D24-E10 (wording ratified, Brian 2026-10-21 ratification batch):
/// the note a lock refusal adds, only
/// when Refugium can tell it is true.
pub fn lock_note_text(n: &LockNote) -> String {
    match n {
        LockNote::Network(fs) => format!(
            "Note: that folder is on a network file system ({fs}), and network-mounted folders \
             often do not support file locks."
        ),
        LockNote::NoLocks => "Note: the file system that folder is on could not provide a file \
                              lock, which is common for network-mounted folders."
            .to_owned(),
    }
}

/// Rows E38 and E39: the refusal for `u`: Cancel's text, or
/// [`record_unwritable_text`] followed by the network-folder note when it
/// has one (erratum D24-E10).
pub fn refusal_text(u: &Unwritable) -> String {
    let path = u.path.display().to_string();
    if u.cancelled {
        return record_cancelled_text(&path);
    }
    let text = record_unwritable_text(&path, &u.reason);
    match &u.note {
        Some(n) => format!("{text} {}", lock_note_text(n)),
        None => text,
    }
}

/// The kicker of Restore's step `n`: "STEP 2 OF 6".
pub fn kicker(n: u8) -> String {
    crate::wizard::texts::fill(KICKER, &[("<n>", &n.to_string())])
}

/// The kicker of Restore's step `n`, spoken: "Step 2 of 6".
pub fn kicker_spoken(n: u8) -> String {
    crate::wizard::texts::fill(KICKER_SPOKEN, &[("<n>", &n.to_string())])
}
