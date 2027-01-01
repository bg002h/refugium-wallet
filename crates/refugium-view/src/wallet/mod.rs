//! The wallet (k, e) of the screens plan (SP-2, SP-8): which descriptor is it, how its receive
//! label reads (waits, dates, floors, coin openings) and the wallet screen's content. Pure
//! functions over text and numbers; no clock, no node.

pub mod actions;
pub mod label;
pub mod picker;
pub mod screen;
pub mod texts;
pub mod who;

pub use actions::{Actions, ActionsInput, Control, actions};
pub use label::{
    Card, Classes, Dates, Floor, Lead, Lock, Part, PartKind, Passed, Reading, Subtitle, classes,
    days_to_date, read_label, wallet_descriptor, wallet_open_height,
};
pub use picker::{
    ChoiceInput, Picker, PickerRow, PickerRowKind, ReceiveEntry, choice_text, picker_row,
};
pub use screen::{
    ActivityRow, Coin, LANE_SPAN, Lane, Note, Visual, WalletInput, WalletScreen, wallet_screen,
};
pub use who::{Others, others};
pub mod locked;
