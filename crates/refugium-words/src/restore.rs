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
pub const SEAT_CHECK_INTRO: &str = "A seat check is a value mr printed in the kit notes when this Refugium was minted. Given here, it lets mr confirm that the key plates you typed carry the keys this Refugium was minted with. Seat checks are optional: without them Check still runs, and if nothing ties every seat's key to this wallet it says so in amber, and Receive can refuse to give an address until you add them. Your kit notes print one line for each seat check, with a value such as `--seat-check 52f7710e:@0=sc:c0f3-…`. Paste that line, or only its value, into its own entry; use Add another for the next one.";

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

/// §12.1 "What each field accepts": a card line that does not begin `mr1`.
pub fn card_line_refusal(n: usize) -> String {
    format!("Line {n} is not a Refugium plate string: a Refugium plate string begins with mr1.")
}

/// §12.1 "What each field accepts": a card digest that is not 16 hex digits.
pub const DIGEST_REFUSAL: &str = "A Refugium digest is 16 characters, 0 to 9 and a to f, as your kit notes print it after 'card digest'.";

/// §12.1 "What each field accepts": any other plate entry.
pub fn plate_refusal(n: usize) -> String {
    format!(
        "Entry {n} is not a key: a key plate begins with mk1, the line from the kit notes with seat key:, and a key from a signing device with [."
    )
}

/// §12.1 "Step 5, Check": the state Checked.
pub const CHECKED_TEXT: &str = "mr checked the Refugium plate, the key plates and every seat.";

/// §12.1 "Step 5, Check": the state "Checked, not every seat tied" (amber;
/// erratum D24-E8, amended by ratification batch item 36: it warns before
/// Watch that Receive can refuse).
pub const NOT_TIED_TEXT: &str = "mr checked the Refugium plate and the key plates, but nothing ties every seat's key to this wallet: mr's line below says which and why. You can watch this Refugium, but Receive can refuse to give an address until the seat checks are added. Before anyone deposits, add the seat checks (step 4), from the kit notes or from another member of this Refugium, and check again.";

/// [`NOT_TIED_TEXT`] where mr also compared a given value with nothing, and no
/// key plate or key record is among them (PROPOSED wording: the last sentence).
pub const NOT_TIED_NOT_COMPARED_TEXT: &str = "mr checked the Refugium plate and the key plates, but nothing ties every seat's key to this wallet: mr's line below says which and why. You can watch this Refugium, but Receive can refuse to give an address until the seat checks are added. Before anyone deposits, add the seat checks (step 4), from the kit notes or from another member of this Refugium, and check again. mr's message below names what was not compared.";

/// [`NOT_TIED_TEXT`] where mr also compared a key plate or key record with
/// nothing (PROPOSED wording: the first and the last sentence; the others are
/// [`NOT_TIED_TEXT`]'s, word for word).
pub const NOT_TIED_NOT_EVERY_KEY_TEXT: &str = "mr checked the Refugium plate, but not every key plate and not every seat. You can watch this Refugium, but Receive can refuse to give an address until the seat checks are added. Before anyone deposits, add the seat checks (step 4), from the kit notes or from another member of this Refugium, and check again. mr's message below names what was not compared.";

/// [`NOT_TIED_NOT_EVERY_KEY_TEXT`] where this wallet's own line names seats
/// without a compared key plate (PROPOSED wording: the last sentence).
pub const NOT_TIED_SEATS_TEXT: &str = "mr checked the Refugium plate, but not every key plate and not every seat. You can watch this Refugium, but Receive can refuse to give an address until the seat checks are added. Before anyone deposits, add the seat checks (step 4), from the kit notes or from another member of this Refugium, and check again. The lines below name what was not compared.";

/// Step 5's state where mr passed, but compared some of what was given, or the
/// Refugium plate itself, with nothing (amber; PROPOSED wording).
pub const NOT_COMPARED_TEXT: &str =
    "Checked, but not everything was compared. mr's message below names what is missing.";

/// Step 5's text for key plates that name no wallet, in place of [`CHECKED_TEXT`],
/// [`NOT_TIED_TEXT`] and [`NOT_COMPARED_TEXT`]: [`KEY_PLATES_NAME_NO_WALLET`],
/// then those texts' own advice, word for word. It never says that the plates
/// were checked.
pub const NO_WALLET_NOT_TIED_TEXT: &str = "These key plates name no wallet. Compare the first two addresses with ones you know. You can watch this Refugium, but Receive can refuse to give an address until the seat checks are added. Before anyone deposits, add the seat checks (step 4), from the kit notes or from another member of this Refugium, and check again.";
/// [`NO_WALLET_NOT_TIED_TEXT`] where mr's lines name what was not compared.
pub const NO_WALLET_NOT_TIED_NOT_COMPARED_TEXT: &str = "These key plates name no wallet. Compare the first two addresses with ones you know. You can watch this Refugium, but Receive can refuse to give an address until the seat checks are added. Before anyone deposits, add the seat checks (step 4), from the kit notes or from another member of this Refugium, and check again. mr's message below names what was not compared.";
/// [`NO_WALLET_NOT_TIED_TEXT`] where a seat had no key plate or key record.
pub const NO_WALLET_NOT_TIED_SEATS_TEXT: &str = "These key plates name no wallet. Compare the first two addresses with ones you know. You can watch this Refugium, but Receive can refuse to give an address until the seat checks are added. Before anyone deposits, add the seat checks (step 4), from the kit notes or from another member of this Refugium, and check again. The lines below name what was not compared.";
/// [`KEY_PLATES_NAME_NO_WALLET`] where mr also compared something with nothing.
pub const NO_WALLET_NOT_COMPARED_TEXT: &str = "These key plates name no wallet. Compare the first two addresses with ones you know. mr's message below names what is missing.";

/// Step 5's text where mr passed, but compared no key plate or key record for some
/// seat of the Refugium (amber; PROPOSED wording). [`seats_not_compared`] names them.
pub const NOT_EVERY_KEY_TEXT: &str = "mr checked the Refugium plate, but not every key plate.";

/// Step 5's line for the seats, each with its seed's letter, that no key plate or
/// key record was compared for (PROPOSED wording).
pub fn seat_not_compared(seat: &str) -> String {
    format!(
        "Not checked: the key plate of {seat}. No plate or key record of this seat was compared, so its plate can be wrong, unreadable or missing. Add it at step 3 of Restore and check again."
    )
}
/// [`seat_not_compared`] for several: `first` (one seat or more) and `last`.
pub fn seats_not_compared(first: &str, last: &str) -> String {
    format!(
        "Not checked: the key plates of {first} and {last}. No plate or key record of these seats was compared, so their plates can be wrong, unreadable or missing. Add them at step 3 of Restore and check again."
    )
}
/// One seat of these lines.
pub fn seat_and_seed(seat: impl std::fmt::Display, letter: impl std::fmt::Display) -> String {
    format!("seat @{seat} (SEED {letter})")
}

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

/// Step 5 after a Check with a card and no key plate
/// (rw-walkd-open-in-restore-no-plates).
pub const EXPORT_WAITS_KEYS: &str = "To watch this wallet, type or paste the key plates' mk1 strings at step 3, then run Check again.";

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

/// MOH 5.3: the rescan offer when Bitcoin Core holds the wallet, but scanned the chain for it only
/// from a later time (`month`) than this restore's own start (`birth`).
pub fn bitcoin_core_may_have_looked_only(month: &str, birth: &str) -> String {
    format!(
        "Bitcoin Core may have looked only from {month} on. If money seems to be missing, scan again from {birth}. A rescan scans the whole chain again: hours without -blockfilterindex=1, and amounts and addresses wait until it ends. You can go on watching without one."
    )
}

/// The card field after another card was typed over an opened wallet's: that wallet's birth, name
/// and devices are no longer on the screen, but its file still has them.
pub fn another_card_open_the_file_again(name: &str) -> String {
    format!("Another card: open the file again to go back to {name}.")
}

/// §12.2 "The offer note": Balance, Receive and Send while the offer stands
/// (amber; rescan ruling 2026-10-21, wording ratified, Brian 2026-10-21
/// ratification batch).
pub const OFFER_NOTE: &str = "Refugium Wallet has no record that Bitcoin Core finished a scan of the chain for this Refugium's wallet in this session or the last 24 hours, so these amounts and addresses can miss payments. Restore, step 6, offers a rescan.";

/// [`OFFER_NOTE`] when the offer stands because Bitcoin Core's own scan of the wallet began only
/// in `month`, later than this restore's start.
pub fn offer_note_looked_only_from(month: &str) -> String {
    format!(
        "Bitcoin Core may have looked only from {month} on. These amounts and addresses can miss payments. Restore, step 6, offers a rescan."
    )
}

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

// Words of refugium-view `restore/device.rs` (Studio P0, B-18).
pub const SETUP_BUTTON: &str = "Set up a signing device";
pub const NO_SIGNER_LINE: &str = "No signing device is set up for this wallet on this computer.";
pub const W1R_QUESTION: &str = "What do you have for this signing device?";
pub const W1R_HOLDS: &str = "A device that already holds my seed";
pub const W1R_ROOT: &str = "Only a page titled ROOT 1";
pub const W1S_LINE: &str = "Use a new or empty device. Loading a seed replaces the one the device holds now, and money of that seed is lost if its words are written down nowhere else. Type the 24 words from your SEED page into the device, or scan its words QR.";
pub const W1S_MORE: &str = "A page titled ROOT 1 never goes on a signing device. If you loaded it, do not wipe the device yet: first make sure that every seed on it, and the words of ROOT 1, are written down elsewhere. Only then wipe it.";
pub const W1G_LINE: &str = "On the offline computer, regrow your seed from the page titled ROOT 1, with your seat's command below. Load it on a new or empty device, and on no other unless its own seed is backed up.";
pub const NO_OFFLINE_LINE: &str =
    "No offline computer? You can make one from a spare computer and two USB sticks.";
pub const W2R_LINE: &str =
    "On the device, show its master key fingerprint, and type its 8 characters here.";
pub const W2R_FORMAT: &str = "Type the 8 characters, 0 to 9 and A to F, that the device shows.";
pub const W2R_NO_MATCH_2: &str = "Look at the 8 characters on the device again and compare them with what you typed. If the seed has a passphrase, type it on the device and look again. Do not wipe this device: it may hold the only copy of a seed. If it still does not match, use another device, one that is new or empty, and load your seed there.";
pub fn a_page_titled(p1: impl std::fmt::Display) -> String {
    format!("A page titled {}", p1)
}
pub const SPENDS_ANY_TIME: &str = "Spends any time";
pub fn spends_after_block(p1: impl std::fmt::Display) -> String {
    format!("Spends after block {}", p1)
}
pub fn no_seat_of_this_wallet_has(p1: impl std::fmt::Display) -> String {
    format!("No seat of this wallet has fingerprint {}.", p1)
}
pub fn this_device_spends_after_block(p1: impl std::fmt::Display) -> String {
    format!("This device spends after block {}.", p1)
}
pub const THIS_DEVICE_SPENDS_ANY_TIME: &str = "This device spends any time.";
pub fn register_on_the_device_save_the_2(name: impl std::fmt::Display) -> String {
    format!(
        "Register {name} on the device: save the registration file to its card, or show it as a QR code, and accept it on the device."
    )
}
pub fn on_the_device_show_the_first_2(
    name: impl std::fmt::Display,
    address: impl std::fmt::Display,
) -> String {
    format!(
        "On the device, show the first address of {name} (index 0). Does it show this one? {address}"
    )
}
pub fn this_devices_fingerprint_matched_so_its_2(
    p1: impl std::fmt::Display,
    name: impl std::fmt::Display,
) -> String {
    format!(
        "{} This device's fingerprint matched. If it says the policy is too large or not supported, this device type cannot hold {name}: register {name} on another type of device.",
        p1
    )
}
pub fn this_devices_address_for_differs_so_2(
    name: impl std::fmt::Display,
    net: impl std::fmt::Display,
) -> String {
    format!(
        "This device's address for {name} differs, so it does not count toward spending. Its fingerprint matched. On the device, pick the registration of {name} made just now (not an older one, and on {net}), show its first address again and compare; if it still differs, register again. Send nothing to {name} until this device shows the same address."
    )
}
pub fn seed_s_device_is_registered_for_2(
    p1: impl std::fmt::Display,
    name: impl std::fmt::Display,
) -> String {
    format!("Seed {}'s device is registered for {name}.", p1)
}
pub fn the_registered_devices_can_now_spend_2(
    head: impl std::fmt::Display,
    name: impl std::fmt::Display,
) -> String {
    format!("{head} The registered devices can now spend from {name}: Receive shows new addresses.")
}
pub fn the_registered_devices_can_spend_from_2(
    head: impl std::fmt::Display,
    name: impl std::fmt::Display,
) -> String {
    format!(
        "{head} The registered devices can spend from {name} only after its time lock: Receive shows new addresses."
    )
}
pub const THIS_WALLET: &str = "this wallet";
pub const SIGNING_DEVICES_3: &str = "Signing devices";
pub const AN_OFFLINE_COMPUTER: &str = "An offline computer";
pub const THE_TIP_IS_OUT_OF_RANGE_4: &str = "the tip is out of range";
pub const THE_TIP_IS_OUT_OF_RANGE_5: &str = "the tip is out of range";
pub const MR_REFUSED_2: &str = "mr refused";
pub const MR_DID_NOT_FINISH_2: &str = "mr did not finish";
pub fn registration_saved(path: impl std::fmt::Display) -> String {
    format!("Saved the registration file to {path}.")
}
/// `taken`: the file of the wallet's name that belongs to something else.
pub fn registration_saved_beside(path: impl std::fmt::Display, taken: &str) -> String {
    format!(
        "Saved the registration file to {path}. The file {taken} beside it is not of this wallet and was left as it is."
    )
}
pub const SHOW_THE_FIRST_ADDRESS_2: &str = "Show the first address";

// Words of refugium-view `restore/policy.rs`.
pub const POLICY_HEADING: &str = "The policy for a signing device";
pub fn policy_intro(title_line: impl std::fmt::Display) -> String {
    format!(
        "A signing device must hold this wallet's policy before it signs a payment from it. Every wallet and every epoch has its own. This one is for {title_line}."
    )
}
pub const POLICY_SHOW: &str = "Show the policy";
pub const POLICY_HIDE: &str = "Hide the policy";
pub const POLICY_SAVE: &str = "Save as a file…";
pub const POLICY_COLDCARD: &str = "The file is for a Coldcard with EDGE firmware. On the Coldcard choose Settings, Multisig/Miniscript, Import. Compare the keys it shows with the policy here before you accept.";
pub const POLICY_OTHER_DEVICES: &str =
    "For another signing device, copy the policy. Refugium Wallet has not been tried with one.";
pub const POLICY_PRIVACY: &str = "The policy holds public keys only: nobody can spend with it. Whoever has it can see every address and every sum of this wallet. Keep it as private as a bank statement.";
pub fn policy_other_variant(slot: impl std::fmt::Display) -> String {
    format!("This wallet also holds money in variant {slot}. This policy is not for that money.")
}
pub fn policy_not_saved(reason: impl std::fmt::Display) -> String {
    format!("Not saved: {reason}.")
}
pub fn policy_saved(path: impl std::fmt::Display) -> String {
    format!(
        "Saved to {path}. When the device has the policy, delete this file, also from the memory card."
    )
}

// Words of refugium-view `restore/lock_diag.rs` (Studio P0, B-18).
pub const WINDOWS_NETWORK_DRIVE: &str = "Windows network drive";

// Words of refugium-view `restore/mod.rs` (Studio P0, B-18).
pub fn key_entry(n: impl std::fmt::Display, reason: impl std::fmt::Display) -> String {
    format!("Key entry {n}: {reason}")
}

// Words of refugium-view `restore/scan.rs` (Studio P0, B-18).
pub const CONFLICTING_PART_COUNTS_CHECK_THAT_THESE: &str =
    "Conflicting part counts. Check that these are the same plate.";
pub const TWO_DIFFERENT_RECORDS_CLAIM_THE_SAME: &str =
    "Two different records claim the same part. Check the plate and part number.";
pub const UNREADABLE_REFUGIUM_PLATE_RESCAN_THE_MR1: &str =
    "Unreadable Refugium plate. Rescan the mr1 record.";
pub const THIS_REFUGIUM_PLATE_BELONGS_TO_A: &str =
    "This Refugium plate belongs to a different group.";
pub fn wallet_card_part_of_2(p1: impl std::fmt::Display, count: impl std::fmt::Display) -> String {
    format!("Wallet card, part {} of {count}", p1)
}
pub const UNREADABLE_KEY_PART_RESCAN_THE_MK1: &str = "Unreadable key part. Rescan the mk1 record.";
pub const KEY_PART_HAS_A_TRANSCRIPTION_ERROR: &str =
    "Key part has a transcription error. Rescan the original copy.";
pub const UNRECOGNIZED_KEY_PART_HEADER: &str = "Unrecognized key part header.";
pub const UNSUPPORTED_KEY_PART_FORMAT: &str = "Unsupported key part format.";
pub const KEY_PLATE: &str = "Key plate";
pub fn key_group_part_of(
    p1: impl std::fmt::Display,
    key: impl std::fmt::Display,
    count: impl std::fmt::Display,
) -> String {
    format!("Key group {key} · part {} of {count}", p1)
}
pub const CONFLICTING_SEAT_LABELS_ON_THE_SAME: &str =
    "Conflicting seat labels on the same key plate.";
pub fn that_code_is_for_a_wallet(
    p1: impl std::fmt::Display,
    other: impl std::fmt::Display,
) -> String {
    format!(
        "That code is for a {other} wallet, and this Refugium runs on {}.",
        p1
    )
}
pub const WALLET_BIRTH_2: &str = "Wallet birth";
pub const UNREADABLE_CARD_DIGEST: &str = "Unreadable card digest.";
pub const CARD_DIGEST: &str = "Card digest";
pub const THIS_DIGEST_CONFLICTS_WITH_THE_CARD: &str =
    "This digest conflicts with the card digest already entered.";
pub const UNREADABLE_MINT_ISSUED_SEAT_CHECK: &str = "Unreadable mint-issued seat check.";
pub const FORMER_FORMAT_SEAT_CHECK_RE_EXPORT: &str =
    "Former-format seat check. Re-export the original mint notes.";
pub const SEAT_CHECKS_NAME_DIFFERENT_REFUGIUM_SETS: &str =
    "Seat checks name different Refugium sets.";
pub fn mint_issued_check_seat(p1: impl std::fmt::Display) -> String {
    format!("Mint-issued check · seat @{}", p1)
}
pub const CONFLICTING_CHECK_FOR_THE_SAME_SEAT: &str = "Conflicting check for the same seat.";
pub const UNREADABLE_PUBLIC_SEAT_KEY_LINE: &str = "Unreadable public seat-key line.";
pub fn public_key_seat(seat: impl std::fmt::Display) -> String {
    format!("Public key · seat @{seat}")
}
pub const CONFLICTING_PUBLIC_KEY_LINES_FOR_THE: &str =
    "Conflicting public key lines for the same seat.";
pub const INVALID_KEY_PLATE_SEAT_LABEL: &str = "Invalid key plate seat label.";
pub const UNRECOGNIZED_PUBLIC_RECORD_SCAN_AN_MR1: &str = "Unrecognized public record. Scan an mr1, mk1, card digest, public seat-key line, mint-issued seat check or a key from a signing device.";
pub const CORRECT_THE_REFUSED_MANUAL_INPUT_BEFORE: &str =
    "Correct the refused manual input before adding scans.";
pub const AN_EXISTING_MANUAL_ENTRY_COULD_NOT: &str =
    "An existing manual entry could not be grouped. Correct that field before scanning.";
/// The same for an entry of a version this release does not read: `said` is the codec's sentence.
pub fn an_existing_manual_entry_is_not_read(said: &str) -> String {
    format!(
        "An existing manual entry could not be read. Correct or clear that field before scanning. {said}"
    )
}
pub const THE_COMPLETED_REFUGIUM_PLATE_IS_INVALID: &str =
    "The completed Refugium plate is invalid for this network.";
pub const THE_CARD_AND_SUPPLIED_DIGEST_DIFFER: &str = "The card and supplied digest differ.";
pub const A_SEAT_CHECK_BELONGS_TO_ANOTHER: &str =
    "A seat check belongs to another set or names an absent seat.";
pub const COULD_NOT_READ_THE_WALLET_POLICY: &str = "Could not read the wallet policy.";
pub fn conflicting_public_keys_for_seat(seat: impl std::fmt::Display) -> String {
    format!("Conflicting public keys for seat @{seat}.")
}
pub const UNREADABLE_SEAT_KEY: &str = "Unreadable seat key.";
pub fn the_seat_key_line_does_not(seat: impl std::fmt::Display) -> String {
    format!("The seat-key line does not fit this card's seat @{seat}.")
}
pub const THESE_PARTS_DO_NOT_FORM_A: &str = "These parts do not form a valid public key plate.";
/// Key plates of which none names the wallet that all the keys make, though one
/// names another.
pub const KEY_PLATES_NOT_OF_ONE: &str =
    "These key plates are not of one Refugium. A plate of another wallet may be among them.";
/// Key plates that name no wallet: nothing on them shows whose they are.
pub const KEY_PLATES_NAME_NO_WALLET: &str =
    "These key plates name no wallet. Compare the first two addresses with ones you know.";
/// Key plate `k` of step 3 names only other wallets, though another plate names this one.
pub fn key_plate_of_another_wallet(k: impl std::fmt::Display) -> String {
    format!(
        "Key plate {k} was made for another wallet. Its key may be in both wallets, or the plate may have been put in by mistake. Compare the first two addresses with ones you know."
    )
}
pub const THIS_KEY_PLATE_FITS_NO_SEAT: &str = "This key plate fits no seat on the current card.";
pub fn the_original_mint_check_for_seat(seat: impl std::fmt::Display) -> String {
    format!("The original mint check for seat @{seat} differs from the collected keys.")
}
pub const RESTORE_INPUTS_ARE_BUSY: &str = "Restore inputs are busy.";
pub const PUBLIC_KIT_IS_TOO_LARGE: &str = "Public kit is too large.";
pub const PRIVATE_SEED_INPUT_REFUSED_USE_THE: &str =
    "Private seed input refused. Use the offline sitting for seeds.";
pub const UNSUPPORTED_PUBLIC_KIT_VERSION: &str = "Unsupported public kit version.";
pub const TOO_MANY_RECORDS_OR_AN_OVERSIZED: &str = "Too many records or an oversized record.";
pub const NO_PUBLIC_RECORDS_FOUND: &str = "No public records found.";
pub const TOO_MANY_RECORDS_IN_THIS_RESTORE: &str = "Too many records in this Restore.";
pub const CANNOT_START_THE_PUBLIC_RECORD_READER: &str = "Cannot start the public record reader.";
pub const THE_PUBLIC_RECORD_READER_STOPPED: &str = "The public record reader stopped.";
pub fn added_already_entered(
    label: impl std::fmt::Display,
    accepted: impl std::fmt::Display,
    repeats: impl std::fmt::Display,
    summary: impl std::fmt::Display,
) -> String {
    format!("{label}{accepted} added · {repeats} already entered. {summary}")
}

// Words of refugium-view `restore/scan/codes.rs` (Studio P0, B-18).
pub const WALLET_BIRTH_3: &str = "Wallet birth";
pub fn wallet_card_part_of_3(p1: impl std::fmt::Display, p2: impl std::fmt::Display) -> String {
    format!("Wallet card, part {} of {}", p1, p2)
}
pub const WALLET_CARD: &str = "Wallet card";
pub fn seat_check_3(p1: impl std::fmt::Display) -> String {
    format!("Seat check {}", p1)
}
pub fn key_plate_part_of_2(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    l: impl std::fmt::Display,
) -> String {
    format!("Key plate {l}, part {} of {}", p1, p2)
}
pub fn key_plate(l: impl std::fmt::Display) -> String {
    format!("Key plate {l}")
}
pub fn code_2(p1: impl std::fmt::Display, n: impl std::fmt::Display) -> String {
    format!("code {n} ({})", p1)
}
pub fn read_of_codes(p1: impl std::fmt::Display, read: impl std::fmt::Display) -> String {
    format!("Read {read} of {} codes.", p1)
}
pub const READ_1_CODE_SO_FAR: &str = "Read 1 code so far.";
pub fn read_codes_so_far(read: impl std::fmt::Display) -> String {
    format!("Read {read} codes so far.")
}

// Words of refugium-view `restore/scan_record.rs` (Studio P0, B-18).
pub const READ_BACK_REASON: &str = "reading it back did not show the new pending line";
pub const CANCELLED_REASON: &str = "the wait for its lock file was cancelled";
pub const IT_HAS_NO_FOLDER: &str = "it has no folder";
pub fn its_lock_file_could_not_be(
    lock_file: impl std::fmt::Display,
    e: impl std::fmt::Display,
) -> String {
    format!(
        "its lock file {LOCK_FILE} could not be opened: {e}",
        LOCK_FILE = lock_file
    )
}
pub fn its_lock_file_could_not_be_2(
    lock_file: impl std::fmt::Display,
    e: impl std::fmt::Display,
) -> String {
    format!(
        "its lock file {LOCK_FILE} could not be locked: {e}",
        LOCK_FILE = lock_file
    )
}

// Words of refugium-view `restore/state.rs` (Studio P0, B-18).
pub const IF_A_SEED_HERE_HAS_A: &str = "If a seed here has a passphrase, anyone holding this page and a backup that regrows that seed can test passphrase guesses offline. Use a long passphrase and never store it with the kit.";
pub const CODE_1_WAS_NOT_READ_IN: &str =
    "Code 1 was not read. In which month did you make this wallet? Leave empty if unsure.";
pub const CODE_1_HAS_NO_BIRTH_DATE: &str =
    "Code 1 has no birth date yet. In which month did you make this wallet? Leave empty if unsure.";
/// The refusal of a birth month after the current one.
pub const THAT_MONTH_HAS_NOT_COME_YET: &str =
    "That month has not come yet. Type the month in which the wallet was made, or leave it empty.";
pub fn does_a_payment_seem_to_be(floor: impl std::fmt::Display) -> String {
    format!(
        "Does a payment seem to be missing? Scan again from block {floor} to look further back."
    )
}
pub fn scan_again_from_block(floor: impl std::fmt::Display) -> String {
    format!("Scan again from block {floor}")
}
pub const NOTHING_IS_MISSING: &str = "Nothing is missing";

// Words of refugium-view `restore/texts.rs` (Studio P0, B-18).
pub const WHEN_THIS_RUN_ENDED_THIS_REFUGIUMS: &str =
    "When this run ended, this Refugium's watch wallet in Bitcoin Core held no transactions.";
pub const WHEN_THIS_RUN_ENDED_THIS_REFUGIUMS_2: &str =
    "When this run ended, this Refugium's watch wallet in Bitcoin Core held 1 transaction.";
pub fn when_this_run_ended_this_refugiums(p1: impl std::fmt::Display) -> String {
    format!(
        "When this run ended, this Refugium's watch wallet in Bitcoin Core held {} transactions.",
        p1
    )
}
pub const THE_LOCK_FILE_DOES_NOT_SAY: &str =
    "The lock file does not say which process holds it (unknown holder).";
pub fn the_lock_is_held_by_refugium(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
) -> String {
    format!(
        "The lock is held by Refugium Wallet process {} on this computer ({}), which is still running.",
        p1, p2
    )
}
pub fn the_lock_file_names_refugium_wallet(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
) -> String {
    format!(
        "The lock file names Refugium Wallet process {} on this computer ({}), which is no longer running, so another process holds the lock now.",
        p1, p2
    )
}
pub fn the_lock_is_held_by_refugium_2(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
) -> String {
    format!(
        "The lock is held by Refugium Wallet process {} on this computer ({}); Refugium Wallet cannot tell whether it is still running.",
        p1, p2
    )
}
pub fn the_lock_is_held_by_refugium_3(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
) -> String {
    format!(
        "The lock is held by Refugium Wallet process {} on another computer, {}; Refugium Wallet cannot check from here whether it is still running.",
        p1, p2
    )
}
pub fn another_refugium_wallet_is_writing_its(p1: impl std::fmt::Display) -> String {
    format!(
        "Another Refugium Wallet is writing its scan record, so this one is waiting for its lock file, {}.",
        p1
    )
}
pub const CANCEL_STOPS_WAITING_AND_LEAVES_THE: &str =
    "Cancel stops waiting and leaves the scan record as it is.";
pub fn note_that_folder_is_on_a(fs: impl std::fmt::Display) -> String {
    format!(
        "Note: that folder is on a network file system ({fs}), and network-mounted folders \
             often do not support file locks."
    )
}
pub const NOTE_THE_FILE_SYSTEM_THAT_FOLDER: &str = "Note: the file system that folder is on could not provide a file \
                              lock, which is common for network-mounted folders.";

// A key from a signing device in Restore (kits slice 1 spec section 11).

/// RS-02 for step 3's entry `n`.
pub fn device_key_refusal_entry(
    n: impl std::fmt::Display,
    reason: impl std::fmt::Display,
) -> String {
    format!(
        "Entry {n} is a key from a signing device, but it does not read: {reason}. Enter it as [fingerprint/path] and then the key, with nothing after it."
    )
}

/// RS-02 for the scan window, Paste and Import, which have no entry.
pub fn device_key_refusal_line(reason: impl std::fmt::Display) -> String {
    format!(
        "One line is a key from a signing device, but it does not read: {reason}. Enter it as [fingerprint/path] and then the key, with nothing after it."
    )
}

// RS-02's own reasons; every other reason is mr's parser's.

/// The key alone.
pub const DEVICE_KEY_BARE: &str = "the fingerprint and path in front of the key are missing";
/// Brackets with no key after them.
pub const DEVICE_KEY_MISSING: &str =
    "the key after `]` is missing: scan or paste the brackets and the key together";
/// A key of Bitcoin's main network.
pub const DEVICE_KEY_MAIN_NETWORK: &str = "it is a key for Bitcoin's main network, and this Refugium is on a test network: set the signing device to its test network and export the key again; it then begins with tpub";
/// The path in front does not reach the key's depth and last step.
pub const DEVICE_KEY_OTHER_PATH: &str = "the path in front of the key is missing or is not this key's path: compare it with the signing device";
/// No step of the path is hardened.
pub const DEVICE_KEY_NO_HARDENED_STEP: &str = "the `'` signs in the path in front of the key are missing: write them as the signing device shows them";
/// The brackets begin with the path.
pub const DEVICE_KEY_NO_FINGERPRINT: &str = "the fingerprint in front of the path is missing: write the 8 characters the signing device shows, then `/`, then the path";
/// The path after the fingerprint begins with `m` and a `/`.
pub const DEVICE_KEY_PATH_BEGINS_WITH_M: &str =
    "the path begins with `m`: leave out the `m` and the `/` after it";

/// A key in another wallet's form, `prefix` its four letters.
pub fn device_key_wallet_form(prefix: impl std::fmt::Display) -> String {
    format!(
        "it is in a wallet-specific form ({prefix}...); set your signer to its test network and export it as a plain `tpub` key record"
    )
}

/// The label of a key from a signing device before its seat is known.
pub const PUBLIC_KEY: &str = "Public key";

/// RS-01's sentence for a seat where a wrong key would go unnoticed.
pub const OWN_KEY_CHECK_FIRST: &str = "This Refugium plate holds no fingerprint for that seat, so first enter a seat check in step 4, from the kit notes or from another member of this Refugium: without one, a wrong seed or passphrase would go unnoticed. ";

/// RS-01. `check_first` is [`OWN_KEY_CHECK_FIRST`], or empty where a wrong key
/// of this seat would be noticed (the card holds its fingerprint, or a seat
/// check is entered).
pub fn own_key_help(
    seat: impl std::fmt::Display,
    path: impl std::fmt::Display,
    check_first: &str,
) -> String {
    let path = path.to_string();
    // The words gate takes "m/" in a literal for a path, so the root is read
    // off the path itself.
    let root = path.split('/').next().unwrap_or_default();
    format!(
        "The key for seat @{seat} is still missing. If its key plate is here, scan it or type it in step 3. If it is the key of the person whose kit this is, it is not on the kit's plates: it is in the “seat key:” line of that person's page or kit notes. Without that line, get the key from that person's signing device: choose export, public key, at the path {path}, and enter it as [fingerprint/path] and then the key; in the brackets leave out the {root}/. {check_first}Never type a seed plate here: its title begins with SEED."
    )
}

/// RS-06: a scanned key with no mark that fits no seat.
pub const DEVICE_KEY_FITS_NO_SEAT: &str = "A key from a signing device fits no seat of this Refugium plate: it comes from another seed, passphrase, path or Refugium. Nothing was added. If step 3 already holds it, empty that field before you scan again.";

/// RS-06: a scanned key that does not fit seat `j`, the seat of the `@<j>=` in
/// front of it.
pub fn device_key_does_not_fit_seat(j: impl std::fmt::Display) -> String {
    format!(
        "A key from a signing device does not fit seat @{j}, the seat marked in front of it: enter it without @{j}=. Nothing was added. If step 3 already holds it, empty that field before you scan again."
    )
}

/// A scanned `seat key:` line that is refused for `reason`.
pub fn unreadable_seat_key_line(reason: impl std::fmt::Display) -> String {
    format!("Unreadable public seat-key line: {reason}.")
}

/// Two device keys pasted into one field.
pub const DEVICE_KEY_MULTIPLE: &str =
    "this entry holds more than one key: put each key in its own entry";
/// A name or a note behind a key that is whole.
pub const DEVICE_KEY_TEXT_AFTER: &str = "there is something after the key: leave it out";
/// A break inside the encoded key, not a gap after the origin.
pub const DEVICE_KEY_SPACE: &str =
    "there is a space inside the key: copy it again without spaces or line breaks";

/// Code 1 was recognized but did not parse.
pub const UNREADABLE_BIRTH_LINE: &str =
    "The wallet birth line cannot be read. Scan or copy the complete Wallet birth code again.";

/// Device compatibility on a scripted taproot wallet.
pub const TAPROOT_DEVICES: &str = "This is a taproot wallet. Every device that will ever sign for it, an heir's too, must be able to sign a taproot script. Their makers say these can: a Coldcard with the newest EDGE firmware, a Ledger with Bitcoin app 2.2.1 or later, a BitBox02 with firmware 9.21.0 or later, a Specter DIY with 1.9.0 or later, a Krux with 25.03.0 or later. A Jade cannot. For any other device it is not known. Put in a small sum first and send it out again with your devices, before more goes in.";
