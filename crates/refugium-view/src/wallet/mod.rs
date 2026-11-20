//! The wallet (k, e) of the screens plan (SP-2, SP-8): which descriptor is it, how its receive
//! label reads (waits, dates, floors, coin openings) and, in later steps, the epoch kinds and
//! the wallet screen's content. Pure functions over text and numbers; no clock, no node.

pub mod label;

pub use label::{
    Card, Classes, Dates, Floor, Lead, Lock, Part, PartKind, Reading, Subtitle, classes,
    days_to_date, read_label, wallet_descriptor, wallet_open_height,
};
