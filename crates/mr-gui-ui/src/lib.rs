//! The module `slint::include_modules!` generates from `ui/app.slint` (kept in
//! `crates/mr-gui/ui`).
//!
//! This is the one crate of the workspace that does NOT deny
//! `clippy::unwrap_used` and `clippy::expect_used`: the generated code emits
//! `.unwrap()` (addendum G-5a; plan A0). Write no hand-written code here.
slint::include_modules!();
