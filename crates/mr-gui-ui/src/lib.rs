//! The module `slint::include_modules!` generates from `ui/app.slint` (in
//! `crates/mr-gui-ui/ui`).
//!
//! The generated module is exempt from Clippy groups because linting it takes
//! minutes on one thread. It can contain generated unwraps (G-5a). Keep all
//! hand-written Rust outside this module.
// The whole crate is generated code (build.rs holds the only hand-written
// Rust and keeps its own deny). Clippy's lint passes over the generated module
// cost minutes single-threaded, so every clippy group is allowed here.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::cargo)]
slint::include_modules!();
