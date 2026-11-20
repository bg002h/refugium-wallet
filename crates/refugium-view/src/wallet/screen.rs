//! The wallet screen's content (SP-8 items 1, 2, 4 and 5): what a wallet (k, e) shows from its
//! label, its counted outputs and the latest read's epoch values. Display only.

use crate::balance::FirstEpoch;
use crate::epoch::Kind;

/// One counted output of the wallet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Coin {
    /// Its amount in satoshis.
    pub sats: u64,
    /// Its confirmations (0 = unconfirmed).
    pub confirmations: u64,
}

/// What the wallet screen is drawn from.
#[derive(Clone, Debug)]
pub struct WalletInput<'a> {
    /// `<R>`: refuge k's title part, as written.
    pub refuge: &'a str,
    /// Epoch e.
    pub e: u64,
    /// The wallet's receive label.
    pub label: &'a str,
    /// Whether the card's roles are known (the plain line's words).
    pub roles_known: bool,
    /// The wallet's counted outputs.
    pub coins: &'a [Coin],
    /// The latest read's tip.
    pub blocks: u64,
    /// The latest read's median time.
    pub mediantime: u64,
    /// The epoch's kind; `None` when d(k) is refused.
    pub kind: Option<Kind>,
    /// d(k).
    pub d: &'a FirstEpoch,
    /// Whether Move forward has a target (SP-8 item 2).
    pub move_target: bool,
}

/// A note (SP-8 item 2).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Note {
    /// The heading, when the note has one (T-WS-04).
    pub heading: Option<String>,
    /// The body.
    pub body: String,
    /// Solid (open, due) rather than outlined (inside the lead).
    pub solid: bool,
}

/// The wallet screen's content.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WalletScreen {
    /// `<R>`.
    pub title: String,
    /// "<GLOSS e> · Main wallet · <KIND>".
    pub subtitle: String,
    /// The plain line; `None` when the rule reads none (the label then shows unfolded).
    pub plain: Option<String>,
    /// The label (under "Show details", or unfolded when `plain` is `None`).
    pub label: String,
    /// The one note by kind, or the due note.
    pub note: Option<Note>,
    /// The wait or date card's lines.
    pub card: Vec<String>,
    /// The deposits lead's lines (wait wallets only).
    pub deposits: Vec<String>,
    /// One row per counted output, newest first.
    pub rows: Vec<String>,
    /// `<CONFIRMED>` in satoshis.
    pub confirmed: u64,
    /// `<UNCONFIRMED>` in satoshis.
    pub unconfirmed: u64,
}

/// What wallet (k, e) shows.
pub fn wallet_screen(input: &WalletInput<'_>) -> WalletScreen {
    let _ = input;
    WalletScreen::default()
}
