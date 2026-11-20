//! The wallet screen's actions card (SP-8 "Action lines and states", B3b): the four buttons, each
//! on or off with its line or reason; the extra button of Receive's T-WS-16. Display only.

use super::label::{Floor, Reading};
use super::texts;
use crate::balance::FirstEpoch;
use crate::dashboard::format::epoch_title;
use crate::epoch::Kind;

/// What the actions card is drawn from.
#[derive(Clone, Debug)]
pub struct ActionsInput<'a> {
    /// `<R>`.
    pub refuge: &'a str,
    /// Epoch e of the wallet.
    pub e: u64,
    /// `None` while a read with amounts exists; else the panel's text (SP-6).
    pub no_read: Option<&'a str>,
    /// The wallet's label read, when it reads.
    pub reading: Option<&'a Reading>,
    /// The wallet's receive descriptor (`wsh(` or `tr(`).
    pub descriptor: &'a str,
    /// Whether the wallet has one or more confirmed counted outputs.
    pub confirmed_coins: bool,
    /// d(k).
    pub d: &'a FirstEpoch,
    /// The epoch's kind; `None` when d(k) is refused.
    pub kind: Option<Kind>,
    /// Whether the kept export lists a member of refuge k at an epoch other than 0.
    pub later_member: bool,
    /// The built taproot text (Q-12).
    pub taproot_text: &'a str,
    /// The built no-any-time text (Q-13).
    pub no_any_time_text: &'a str,
}

/// One button of the card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Control {
    /// The button's label.
    pub label: String,
    /// On, or off (drawn at 0.5).
    pub enabled: bool,
    /// Its line when on, its reason when off (beside it); empty for Receive and Send when on.
    pub line: String,
    /// Receive's T-WS-16 button T-WS-17: the deposit epoch it opens.
    pub open_epoch: Option<(String, u64)>,
    /// T-WS-18, under T-WS-16.
    pub note: Option<String>,
}

/// The card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Actions {
    /// Receive, Send, Refresh the wait, Move forward, in this order.
    pub controls: Vec<Control>,
    /// T-WS-15.
    pub foot: String,
    /// mr's panel shows once, under the buttons, above the foot (d(k) refused).
    pub panel: bool,
}

/// The four buttons of wallet (k, e).
pub fn actions(input: &ActionsInput<'_>) -> Actions {
    let _ = input;
    Actions::default()
}
