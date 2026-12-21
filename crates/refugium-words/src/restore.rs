//! Words moved out of `refugium-view`'s `restore/texts.rs` (SP-2.2: the items that follow the move rule).

/// §12.1 step 2: the card's field.
pub const CARD_LABEL: &str = "Refugium plate strings";

/// §12.1 step 2: the digest's field.
pub const DIGEST_LABEL: &str = "Refugium digest (in your kit notes: 'card digest')";

/// §12.1 step 3: one plate entry.
pub const PLATE_LABEL: &str = "Key plate";

/// §12.1 step 4: one seat-check entry.
pub const SEAT_CHECK_LABEL: &str = "Seat check";

/// Step 6's intro, as board D7 draws it (Brian 11-22: board-only texts are adopted).
pub const STEP6_INTRO: &str =
    "Bitcoin Core watches this Refugium's wallet. Its amounts and addresses show on the dashboard.";

/// §12.1 step 4's intro (walk item 27).
pub const SEAT_CHECK_INTRO: &str = "A seat check is a value mr printed in the kit notes when this Refugium was minted. Given here, it lets mr confirm that the key plates you typed carry the keys this Refugium was minted with. Seat checks are optional: without them Check still runs, and if nothing ties every seat's key to this wallet it says so in amber, and Receive can refuse to give an address until you add them. Your kit notes print one line for each seat check, with a value such as `--seat-check 2137a84b:@0=sc:c400-…`. Paste that line, or only its value, into its own entry; use Add another for the next one.";

/// §12.1 "What each field accepts": a seat-check entry holding more than one value.
pub const SEAT_CHECK_MANY: &str =
    "This entry holds more than one seat check: give one per entry, with Add another.";

/// §12.1 steps 3 and 4: another entry.
pub const ADD_ANOTHER: &str = "Add another";

/// T-EN-04 (SPEC_screens_plan SP-14, architect D1b): steps 2 to 4's reason while the inputs are
/// the ones Create's finish gave.
pub const T_EN_04: &str = "These are the card, the key plates and the seat checks this card was minted with. To check your engraved plates, close this Refugium and open Restore from Start.";

/// T-EN-05 (SPEC_screens_plan SP-14, architect D1b): Create's finish at 'Checked, not every seat
/// tied'.
pub const T_EN_05: &str = "mr could not tie every seat's key to this card with the seat checks its Mint printed, so nothing is watched. Open Restore from Start with your plates and kit notes.";

/// §12.1 step 5's Continue (row E5).
pub const WATCH_LABEL: &str = "Watch this Refugium";

/// §12.1 step 5: "The screen also shows 'Set id' and 'Card digest'".
pub const SET_ID_LABEL: &str = "Set id";

/// §12.1 step 5.
pub const CARD_DIGEST_LABEL: &str = "Refugium digest";

/// The verify stdout line that gives "Card digest" (`crates/mr-cli/src/verify.rs:631`).
pub const CARD_DIGEST_PREFIX: &str = "card digest: ";

/// §12.1 "What each field accepts": a card line that does not begin `mr1`.
pub fn card_line_refusal(n: usize) -> String {
    format!("Line {n} is not a Refugium plate string: a Refugium plate string begins with mr1.")
}

/// §12.1 "What each field accepts": a card digest that is not 16 hex digits.
pub const DIGEST_REFUSAL: &str = "A Refugium digest is 16 characters, 0 to 9 and a to f, as your kit notes print it after 'card digest'.";

/// §12.1 "What each field accepts": a key record in a plate entry.
pub fn record_refusal(n: usize) -> String {
    format!(
        "Entry {n} is a key record, not an mk1 plate: mr's export and address take mk1 plates \
         only. Type the mk1 strings engraved on the same key plate in its place. Without that \
         plate, your kit notes print, for each seat, a `kit mk1 plate for seat @<i>` line with \
         the `mk encode` command that makes it offline."
    )
}

/// §12.1 "What each field accepts": any other plate entry.
pub fn plate_refusal(n: usize) -> String {
    format!("Entry {n} is not an mk1 plate (it begins mk1).")
}

/// §12.1 "Step 5, Check": the state Checked.
pub const CHECKED_TEXT: &str = "mr checked the Refugium plate, the key plates and every seat.";

/// §12.1 "Step 5, Check": the state "Checked, not every seat tied" (amber;
/// erratum D24-E8, amended by ratification batch item 36: it warns before
/// Watch that Receive can refuse).
pub const NOT_TIED_TEXT: &str = "mr checked the Refugium plate and the key plates, but nothing ties every seat's key to this wallet: mr's line below says which and why. You can watch this Refugium, but Receive can refuse to give an address until the seat checks are added. Before anyone deposits, add the seat checks from your kit notes (step 4) and check again.";

/// §12.1 "Step 5, Check": the state Nothing to watch.
pub const NOTHING_TEXT: &str = "mr found nothing to watch for this Refugium and these keys.";

/// §12.1 Journey decisions: "runs Check with the node not Synced".
pub fn check_waits(state: &str) -> String {
    format!("Check waits for a synced node (Node: {state}).")
}

/// §12.1 Journey decisions: "runs Check with no card string at step 2"
/// (erratum D24-E11, ratification batch item 29).
pub const CHECK_WAITS_CARD: &str =
    "Check waits for the Refugium plate: type or paste its strings at step 2.";

/// §12.1 item 3: the wallet-file screen, before the session's first creation.
pub const WALLET_FILE_TEXT: &str = "Bitcoin Core's wallet file will hold every public key, address, balance and transaction of this Refugium, unencrypted.";

/// §12.1 item 3 [W3b]: the wallet-file screen's next step.
pub const WALLET_FILE_NEXT: &str = "Press 'Create the wallet' to create it in Bitcoin Core and start watching this Refugium. 'Back' creates nothing.";

/// §12.1 step 6 [W3b]: under Continue while it is disabled.
pub const CONTINUE_WAITS: &str =
    "Open your Refugium works once Bitcoin Core is watching this Refugium.";

/// §12.1 item 3 (row E7).
pub const CREATE_WALLET_LABEL: &str = "Create the wallet";

/// §12.1 item 4: the state Wallet unusable.
pub fn wallet_unusable_text(n: &str) -> String {
    format!(
        "Your node has a wallet named {n} that is not a watch-only descriptor wallet. Refugium Wallet will not use it; rename or unload it in Bitcoin Core."
    )
}

/// §12.1 item 5: the state Scanning, `p` the progress times 100, rounded down.
pub fn scanning_text(p: u32) -> String {
    format!(
        "Bitcoin Core is already scanning the chain for this Refugium's wallet (not started by this run): {p} %. Press Check again when it has finished."
    )
}

/// §12.1 item 5a, row E35: the offer's button.
pub const RESCAN_LABEL: &str = "Rescan the chain";

/// §12.2 "The offer note": Balance, Receive and Send while the offer stands
/// (amber; rescan ruling 2026-10-21, wording ratified, Brian 2026-10-21
/// ratification batch).
pub const OFFER_NOTE: &str = "Refugium Wallet has no record that Bitcoin Core finished a scan of the chain for this Refugium's wallet in this session or the last 24 hours, so these amounts and addresses can miss payments. Restore, step 6, offers a rescan.";

/// §12.1 rows E38 and E39 ("The scan record", whole-diff r2 I1): the scan
/// record's pending line could not be written or read back, so no scan
/// started (wording ratified, Brian 2026-10-21 ratification batch). `path` is the record file's, `reason` the
/// OS error's text or the read-back's.
pub fn record_unwritable_text(path: &str, reason: &str) -> String {
    format!(
        "Refugium Wallet could not write its scan record, {path}: {reason}. It did not start the scan: without that record, a scan cut short could later count as finished. Free space on that disk, or make that folder writable for your user account, then try again."
    )
}

/// Erratum D24-E10 (wording ratified, Brian 2026-10-21 ratification batch):
/// step 6's button while a scan
/// record write waits for the lock.
pub const CANCEL_LABEL: &str = "Cancel";

/// Erratum D24-E10 (wording ratified, Brian 2026-10-21 ratification batch):
/// rows E38 and E39 after Cancel,
/// `path` the record file's.
pub fn record_cancelled_text(path: &str) -> String {
    format!(
        "Refugium Wallet did not write its scan record, {path}: you cancelled the wait for its lock file. It did not start the scan: without that record, a scan cut short could later count as finished. Try again when the other Refugium Wallet has let go of the lock."
    )
}

/// §12.1 item 6: while an import call runs.
pub const IMPORTING_TEXT: &str =
    "Bitcoin Core is importing this Refugium's descriptors and scanning the chain for them.";

/// §12.1 item 6: shown before the first import call, Import failed's lead.
pub const IMPORT_FAILED_TEXT: &str = "Bitcoin Core could not import a descriptor:";

/// §12.1 item 7: each rescan pass.
pub const SCANNING_AGAIN_TEXT: &str = "Bitcoin Core is scanning again: it found transactions.";

/// The elapsed-time display's first line (MD24-2).
pub const ELAPSED_LEAD: &str = "Core is scanning; this can take hours; keep Refugium Wallet open.";

/// The elapsed-time display's second line: whole hours, then the minutes
/// past them with two digits, both rounded down.
pub fn elapsed_line(d: std::time::Duration) -> String {
    let s = d.as_secs();
    format!("Elapsed: {} h {:02} min", s / 3600, (s % 3600) / 60)
}

/// §12.1 row E6's buttons.
pub const TRY_AGAIN_LABEL: &str = "Try again";

/// §12.1 row E6 (Core refused).
pub const RETRY_LABEL: &str = "Retry";

/// §12.1 row E6 (Scanning).
pub const CHECK_AGAIN_LABEL: &str = "Check again";

/// §12.1 item 8: the state's name.
pub const WATCHING: &str = "Watching";

/// §12.1 "One setup per session" (row E29), `first8` the session's setup's
/// first 8 characters.
pub fn one_setup_text(first8: &str) -> String {
    format!(
        "Refugium Wallet watches one Refugium per session, and this session watches Refugium {first8}. To open another Refugium, close Refugium Wallet and open it again."
    )
}

/// The step kicker (§12.1 [D24-E37]).
pub const KICKER: &str = "OPEN A REFUGIUM FROM ITS PLATES · STEP <n> OF 6";

/// The step kicker, spoken.
pub const KICKER_SPOKEN: &str = "Step <n> of 6";

/// MOH R2: the instruction over the list of several nodes.
pub const R2_SEVERAL_INSTRUCTION: &str =
    "Several Bitcoin Core nodes run on this computer. Choose the one this Refugium uses.";

/// MOH R2: the line when no node was found (`<network>` is the session's chain name).
pub fn r2_none_line(network: &str) -> String {
    format!("No Bitcoin Core node was found on this computer for {network}.")
}

/// MOH R2: the instruction under it.
pub const R2_NONE_INSTRUCTION: &str =
    "Start Bitcoin Core, then press Try again, or fill in its details below.";

/// MOH R3: the first instruction over the scan field.
pub const R3_SCAN_INSTRUCTION: &str =
    "Scan each QR code on your kit's wallet restore page, or type the string under it.";

/// MOH R3 and H3: the never-scan line, shown from the first frame.
pub const R3_NEVER_SCAN_LINE: &str =
    "Never scan a page titled ROOT or SEED here: this computer is online.";
