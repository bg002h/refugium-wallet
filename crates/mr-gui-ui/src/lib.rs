//! The module `slint::include_modules!` generates from `ui/app.slint` (kept in
//! `crates/mr-gui/ui`).
//!
//! This is the one crate of the workspace that does NOT deny
//! `clippy::unwrap_used` and `clippy::expect_used`: the generated code emits
//! `.unwrap()` (addendum G-5a; plan A0). Write no hand-written code here.
// The whole crate is generated code (build.rs holds the only hand-written
// Rust and keeps its own deny). Clippy's lint passes over the generated module
// cost minutes single-threaded, so every clippy group is allowed here.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::cargo)]
slint::include_modules!();
