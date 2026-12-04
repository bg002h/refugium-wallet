//! User-facing texts the shell owns, verbatim from the UI spec.
//!
//! UI §10.3 "Crashes and logging" is the owner's copy (addendum P-16, with the
//! owner's edits of the UI brainstorm rulings 2026-10-05 09:20Z item 5 and 09:30Z
//! item 1). A crash text says that Refugium stopped, with the version and the
//! source location, "and nothing else but the documented hints: it never says
//! what did or did not happen". No text here holds a secret, a descriptor, an
//! xpub, an address, an amount or a label (addendum G-5a).
//!
//! TODO(plan U2, U3, U4): the next-start texts of UI §10.3 (after a send, a
//! sitting's work in progress, a plate not marked "engraving completed") belong
//! to those screens and their records (A4's pending-broadcast record, A9, S5, S6).

/// UI §6: the footer's tagline.
pub const FOOTER_TAGLINE: &str = "Cold keys stay on your signers and plates";

/// UI §10.3: a crash's first sentence, verbatim.
pub const CRASH_HEADLINE: &str = "Refugium Wallet stopped unexpectedly.";

/// UI §10.3: a start failure's first sentence, verbatim.
pub const START_FAILURE_HEADLINE: &str = "Refugium Wallet could not start on this computer.";

/// UI §10.3: the hint added to a crash within a few seconds of the first frame
/// when hardware graphics were in use, on Linux and Windows. Never added to a
/// start failure.
pub const SOFTWARE_RENDER_HINT: &str = "Try starting it with --software-render.";

/// UI §10.3: on Linux a start failure "points to running `mr-gui --diagnostic`
/// from a terminal". The spec fixes the pointer, not its words; these words are
/// the shell milestone's, to be confirmed by the UI owner (U0).
pub const LINUX_DIAGNOSTIC_POINTER: &str = "To see why, run mr-gui --diagnostic from a terminal.";

/// Addendum G-4: the missing-library guidance's lead-in. Words to be confirmed
/// by the UI owner (U0), like [`LINUX_DIAGNOSTIC_POINTER`].
pub const MISSING_LIBRARIES_LEAD: &str =
    "These system libraries are missing (Debian or Ubuntu package / Fedora package):";

/// The details line: the version and, when known, the source location.
fn details(version: &str, location: Option<&str>) -> String {
    match location {
        Some(at) => format!("Version {version}, at {at}"),
        None => format!("Version {version}"),
    }
}

/// The crash message (UI §10.3). `software_hint` is the launcher's decision
/// (addendum G-4: hardware graphics in use, a crash within a few seconds of the
/// first frame, Linux or Windows).
pub fn crash_message(version: &str, location: Option<&str>, software_hint: bool) -> String {
    let mut m = format!("{CRASH_HEADLINE}\n\n{}", details(version, location));
    if software_hint {
        m.push_str("\n\n");
        m.push_str(SOFTWARE_RENDER_HINT);
    }
    m
}

/// The start-failure message (UI §10.3). `missing` lists the sonames the
/// launcher found missing (addendum G-4 step 1), each named with its packages.
pub fn start_failure_message(
    version: &str,
    location: Option<&str>,
    linux: bool,
    missing: &[&str],
) -> String {
    let mut m = format!("{START_FAILURE_HEADLINE}\n\n{}", details(version, location));
    if !missing.is_empty() {
        m.push_str("\n\n");
        m.push_str(MISSING_LIBRARIES_LEAD);
        for soname in missing {
            m.push_str("\n  ");
            m.push_str(soname);
            if let Some((deb, fedora)) = packages_for(soname) {
                m.push_str(&format!(" ({deb} / {fedora})"));
            }
        }
    }
    if linux {
        m.push_str("\n\n");
        m.push_str(LINUX_DIAGNOSTIC_POINTER);
    }
    m
}

/// The Debian and Fedora packages that ship a runtime soname (addendum G-8).
///
/// Debian names checked against Ubuntu 24.04's `dpkg -S` where installed; the
/// full list is re-derived mechanically in CI on the G-17 distros (addendum G-8).
pub fn packages_for(soname: &str) -> Option<(&'static str, &'static str)> {
    Some(match soname {
        "libX11.so.6" => ("libx11-6", "libX11"),
        "libX11-xcb.so.1" => ("libx11-xcb1", "libX11-xcb"),
        "libXcursor.so.1" => ("libxcursor1", "libXcursor"),
        "libXi.so.6" => ("libxi6", "libXi"),
        "libxkbcommon.so.0" => ("libxkbcommon0", "libxkbcommon"),
        "libxkbcommon-x11.so.0" => ("libxkbcommon-x11-0", "libxkbcommon-x11"),
        "libxcb-xkb.so.1" => ("libxcb-xkb1", "libxcb"),
        "libwayland-client.so.0" => ("libwayland-client0", "libwayland-client"),
        "libwayland-cursor.so.0" => ("libwayland-cursor0", "libwayland-cursor"),
        "libwayland-egl.so.1" => ("libwayland-egl1", "libwayland-egl"),
        "libEGL.so.1" => ("libegl1", "libglvnd-egl"),
        "libGL.so.1" => ("libgl1", "libglvnd-glx"),
        "libfontconfig.so.1" => ("libfontconfig1", "fontconfig"),
        _ => return None,
    })
}

/// "Continue to <place>" on the Node screen (UI §4.2.1 "Connected", D24-E16;
/// PROVISIONAL P-2): the place the start screen.
pub const CONTINUE_START: &str = "Continue to the start screen";
/// The place Create (UI §8.3).
pub const CONTINUE_CREATE: &str = "Continue to Create a Refugium";
/// The place Restore (UI §12.1).
pub const CONTINUE_RESTORE: &str = "Continue to Open a Refugium from its plates";
/// The place Balance.
pub const CONTINUE_DASHBOARD: &str = "Continue to Dashboard";
/// The place Receive.
pub const CONTINUE_RECEIVE: &str = "Continue to Receive";
/// The place Send.
pub const CONTINUE_SEND: &str = "Continue to Send";
/// The place Plates (screens plan A2, coordinator ruling 2026-11-19: the
/// built `CONTINUE_*` pattern).
pub const CONTINUE_PLATES: &str = "Continue to Plates";
/// The place Signers (same ruling).
pub const CONTINUE_SIGNERS: &str = "Continue to Signers";
/// The place Settings (same ruling).
pub const CONTINUE_SETTINGS: &str = "Continue to Settings";

/// T-NV-01: the page of every unbuilt target (SP-13).
pub const NV_UNBUILT: &str = "Not in this version yet.";
/// T-NV-02: the button on an unbuilt page.
pub const NV_CLOSE: &str = "Close";
/// T-FW-01: the title of "Finding your way".
pub const FW_TITLE: &str = "Finding your way in Refugium Wallet";
/// T-FW-02: its lead.
pub const FW_LEAD: &str = "Everything starts at the dashboard. The rail (on the left, or along the top in a narrow window) takes you to the five places of your Refugium. A click on a cell takes you into one wallet. The path at the top of a wallet screen, or the Esc key, takes you back up.";
/// T-FW-03 to T-FW-15, in order: each item is a bold name (up to and
/// including its first full stop) and a line (the rest).
pub const FW_ITEMS: [&str; 13] = [
    "Dashboard: home. Every time you open your Refugium you land here. It shows each refuge on one time line, and what needs you next.",
    "Plates. Every plate of your Refugium and when it was last checked. The Recovery manual button is at the top of this page.",
    "Signers. Which signer has each wallet's policy registered, as this app recorded it.",
    "Node. Your Bitcoin Core node. The mark at the end of the rail says whether it is synced: amounts and addresses need it.",
    "Settings. This computer's settings: Help while you learn, and rows for the Recovery manual and the glossary.",
    "Any cell opens its wallet. Click a cell to open that wallet: its balance, its wait or its date, and what you can do with it. Empty cells open too.",
    "Recheck balance. Reads this Refugium from your node again. The time of the last read is beside it.",
    "Receive. Pick a refuge, and Refugium opens the wallet that takes deposits now, with its next address.",
    "How Refugium works. The short tour of Refugium. The Recovery manual and the glossary open from it too.",
    "The path: where you are. All refuges, then the refuge, then the epoch. Click All refuges to go back to the dashboard, or the refuge's name to go back with its row picked out.",
    "Esc goes up one level. From an action to its wallet, from a wallet to the dashboard.",
    "This wallet's actions. Refresh the wait and Move forward each open a screen of two steps: what changes, then save for signing. When you finish, you come back to this wallet.",
    "Send. Sends from this wallet only, the same way: build, save for signing, then back here.",
];

/// An item of [`FW_ITEMS`] split into its bold name and its line: the name is
/// the text up to and including the first ". ".
pub fn fw_item(item: &str) -> (&str, &str) {
    match item.find(". ") {
        Some(i) => (&item[..=i], &item[i + 2..]),
        None => (item, ""),
    }
}

/// The dashboard's "How Refugium works" button (SP-6).
pub const HOW_REFUGIUM_WORKS: &str = "How Refugium works";
/// The "Recovery manual" button and rows (SP-13).
pub const RECOVERY_MANUAL: &str = "Recovery manual";
/// The "Glossary" rows and entries (SP-13).
pub const GLOSSARY: &str = "Glossary";
/// The "Finding your way" entry (SP-13).
pub const FINDING_YOUR_WAY: &str = "Finding your way";

/// T-HD-01: the definition card's eyebrow (C9-10 item 3).
pub const HD_EYEBROW: &str = "DEFINITION";
/// The one defined word of v1, as the card names it (C9-10 item 1).
pub const HD_WORD: &str = "refuge";
/// The first whole-word "refuge" or "refuges" (any case) in `text`: its byte range (C9-10
/// item 1: the one defined word of v1, whose first occurrence on a screen is underlined).
pub fn first_defined_word(text: &str) -> Option<std::ops::Range<usize>> {
    let lower = text.to_lowercase();
    if lower.len() != text.len() {
        return None;
    }
    let bytes = lower.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric();
    let mut from = 0;
    while let Some(i) = lower[from..].find("refuge") {
        let start = from + i;
        let mut end = start + "refuge".len();
        if bytes.get(end) == Some(&b's') {
            end += 1;
        }
        let before = start == 0 || !word(bytes[start - 1]);
        let after = bytes.get(end).is_none_or(|c| !word(*c));
        if before && after {
            return Some(start..end);
        }
        from = start + "refuge".len();
    }
    None
}

/// B-14: the explainer's last line (C9-9 item 1), shown with definitions On and Off.
pub const EXPLAINER_LINE: &str = "Turned off the definitions of Refugium words? Turn them back on in Settings, under Help while you learn.";
/// The explainer's close button, by its accessible name (T-NV-02).
pub const EXPLAINER_CLOSE: &str = NV_CLOSE;
/// The three-panel intro in the "How Refugium works" modal (walk intro, Brian 2026-11-22):
/// the title of panel one.
pub const INTRO_1_TITLE: &str = "One backup, many wallets";
/// Panel one's sentence.
pub const INTRO_1_TEXT: &str = "One set of plates backs up every wallet in the grid.";
/// The title of panel two.
pub const INTRO_2_TITLE: &str = "Each row is a refuge";
/// Panel two's sentence.
pub const INTRO_2_TEXT: &str =
    "A refuge says who can spend, and when: you any time, your heir after a date or a wait.";
/// The title of panel three.
pub const INTRO_3_TITLE: &str = "Each column is an epoch";
/// Panel three's sentence.
pub const INTRO_3_TEXT: &str =
    "Before a wallet opens to your heir, Move forward or Refresh the wait to keep the coins yours.";
/// The accessible names of the three drawings.
pub const INTRO_1_DRAWING: &str = "Plates feeding a grid of wallets";
/// Panel two's drawing.
pub const INTRO_2_DRAWING: &str =
    "A refuge row: you any time, then your heir after a date or a wait";
/// Panel three's drawing.
pub const INTRO_3_DRAWING: &str = "An amber cell, an arrow, then a newer cell";
/// The Settings page's kicker and title (C9-10 item 5).
pub const SETTINGS_KICKER: &str = "SETTINGS";
/// The Settings page's title.
pub const SETTINGS_TITLE: &str = "Settings";
/// B-24: the card's heading.
pub const HELP_HEADING: &str = "Help while you learn";
/// B-25: the switch's label.
pub const HELP_SWITCH: &str = "Show definitions of Refugium words";
/// B-26: the switch's description.
pub const HELP_SWITCH_DESC: &str = "Words such as refuge carry a dotted underline. Point at one, or tab to it, to see what it means.";
/// B-27: the hint line.
pub const HELP_KEPT: &str =
    "Kept on this computer, for every Refugium you open here. Never on a plate or a backup.";
/// The switch's two states.
pub const STATE_ON: &str = "On";
/// The switch's two states.
pub const STATE_OFF: &str = "Off";
/// The Settings rows that open the Recovery manual and the glossary pages (the chevron is drawn).
pub const ROW_MANUAL: &str = "Recovery manual";
/// The Settings row that opens the glossary page.
pub const ROW_GLOSSARY: &str = "Glossary";
/// B-29: the off modal's title.
pub const OFF_TITLE: &str = "Definitions are off";
/// B-30: its body.
pub const OFF_BODY: &str =
    "Words such as refuge no longer show what they mean when you point at them or tab to them.";
/// Its bold line.
pub const OFF_HOW: &str = "To turn them back on";
/// B-31: its first step.
pub const OFF_STEP_1: &str = "Choose Settings in the menu.";
/// B-32: its second step.
pub const OFF_STEP_2: &str =
    "Under Help while you learn, turn on Show definitions of Refugium words.";
/// Its secondary button.
pub const OFF_TURN_BACK_ON: &str = "Turn them back on";
/// Its primary button.
pub const OFF_KEEP_OFF: &str = "Keep them off";

/// T-SH-02: the crumb's first part (SP-5).
pub const ALL_REFUGES: &str = "All refuges";
/// T-SH-03's keycap (SP-5 E22: top right of the screen, as the boards draw it).
pub const ESC_KEY: &str = "Esc";
/// T-SH-03's words after the keycap.
pub const ESC_HINT: &str = "up one level";
/// T-SD-01: Send's crumb part and title.
pub const SEND_TITLE: &str = "Send";
/// A wallet screen's subtitle after `<GLOSS e>` (SP-8 item 1).
pub const MAIN_WALLET_SUFFIX: &str = " · Main wallet";

/// `<GLOSS e>` (SP-2) of `<E>` `epoch`: "<E> (epoch e in mr)".
pub fn gloss(epoch: &str, e: u64) -> String {
    format!("{epoch} (epoch {e} in mr)")
}

/// Companion text for the six Restore screens in their rail order.
pub const RECOVERY_GUIDE: [&str; 6] = [
    "Connect to the Bitcoin Core node for this Refugium and wait for it to sync.",
    "Enter the mr1 strings from the Refugium plate. If your kit notes include a card digest, enter it in the digest field.",
    "Use a separate entry for each key plate. Keep the mk1 strings engraved on the same plate together.",
    "Enter each available seat check from the kit notes in its own entry. These let mr check the keys against the seats assigned at minting.",
    "Run Check. Read mr’s result and any warnings. If a seat could not be tied, review the key plates and seat checks before using a receive address.",
    "Review the watch-wallet details and follow the progress in Bitcoin Core. When Watching appears, choose Open your Refugium to see the dashboard.",
];

/// Words used on the wallet, recovery and transaction screens.
pub const GLOSSARY_ENTRIES: [(&str, &str); 9] = [
    (
        "Refuge",
        "A row in the dashboard. Its policy specifies who can spend and under what conditions.",
    ),
    (
        "Epoch",
        "A position on a refuge’s time line. A cell opens the wallet for that refuge and epoch.",
    ),
    (
        "Absolute lock",
        "A calendar mark identifies a condition tied to a particular date or block height.",
    ),
    (
        "Relative lock",
        "A stopwatch identifies a wait measured from a deposit’s confirmation. Different deposits can finish their waits at different times.",
    ),
    (
        "Move forward",
        "Build a transaction that moves confirmed coins to the target epoch shown in the review.",
    ),
    (
        "Refresh the wait",
        "Build a transaction that returns coins to the same wallet. The new deposit’s wait starts when it confirms.",
    ),
    (
        "Seat check",
        "A value from the kit notes that lets mr check whether a key plate matches a seat in the minted Refugium.",
    ),
    (
        "Watch wallet",
        "The wallet in Bitcoin Core that tracks the Refugium’s addresses, balances and transactions.",
    ),
    (
        "PSBT",
        "A partially signed Bitcoin transaction. Refugium exports an unsigned PSBT for signing with your signer.",
    ),
];
