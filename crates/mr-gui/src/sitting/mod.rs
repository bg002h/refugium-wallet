//! The Sitting build (W-14 stage 4): the offline Make a root screen. Compiled
//! only with the `sitting` feature, which the online build never enables.
#![cfg(feature = "sitting")]
#![deny(clippy::unwrap_used, clippy::expect_used)]

pub mod files;
pub mod root;
pub mod texts;
