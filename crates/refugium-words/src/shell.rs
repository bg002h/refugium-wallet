//! Words moved out of `refugium-view`'s `texts.rs` (SP-2.2: the items that follow the move rule).

/// UI §6: the footer's tagline.
pub const FOOTER_TAGLINE: &str = "Cold keys stay on your signers and plates";

/// UI §10.3: a crash's first sentence, verbatim.
pub const CRASH_HEADLINE: &str = "Refugium Wallet stopped unexpectedly.";

/// Addendum G-4: the missing-library guidance's lead-in. Words to be confirmed
/// by the UI owner (U0), like [`LINUX_DIAGNOSTIC_POINTER`].
pub const MISSING_LIBRARIES_LEAD: &str =
    "These system libraries are missing (Debian or Ubuntu package / Fedora package):";

/// The details line: the version and, when known, the source location.
pub fn details(version: &str, location: Option<&str>) -> String {
    match location {
        Some(at) => format!("Version {version}, at {at}"),
        None => format!("Version {version}"),
    }
}

/// "Continue to <place>" on the Node screen (UI §4.2.1 "Connected", D24-E16;
/// PROVISIONAL P-2): the place the start screen.
pub const CONTINUE_START: &str = "Continue to the start screen";

/// The place Create (UI §8.3).
pub const CONTINUE_CREATE: &str = "Continue to Create a Refugium";

/// The label of Start's button that opens a Refugium from its plates.
pub const OPEN_FROM_PLATES: &str = "Open a Refugium from its plates";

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

/// T-FW-01: the title of "Finding your way".
pub const FW_TITLE: &str = "Finding your way in Refugium Wallet";

/// T-FW-02: its lead.
pub const FW_LEAD: &str = "Everything starts at the dashboard. The rail (on the left, or along the top in a narrow window) takes you to the five places of your Refugium. A click on a cell takes you into one wallet. The path at the top of a wallet screen, or the Esc key, takes you back up.";

/// The dashboard's "How Refugium works" button (SP-6).
pub const HOW_REFUGIUM_WORKS: &str = "How Refugium works";

/// The "Glossary" rows and entries (SP-13).
pub const GLOSSARY: &str = "Glossary";

/// B-14: the explainer's last line (C9-9 item 1), shown with definitions On and Off.
pub const EXPLAINER_LINE: &str = "Turned off the definitions of Refugium words? Turn them back on in Settings, under Help while you learn.";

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

/// A wallet screen's subtitle after `<GLOSS e>` (SP-8 item 1).
pub const MAIN_WALLET_SUFFIX: &str = " · Main wallet";

/// `<GLOSS e>` (SP-2) of `<E>` `epoch`: "<E> (epoch e in mr)".
pub fn gloss(epoch: &str, e: u64) -> String {
    format!("{epoch} (epoch {e} in mr)")
}
