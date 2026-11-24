//! Compiles the Slint UI with every image and font embedded (addendum G-2).
//! The `.slint` sources stay in `crates/mr-gui/ui` (the tests of mr-gui read
//! them there); the git stamp for `mr-gui --version` stays in mr-gui's build
//! script, so a commit does not recompile this crate.
#![deny(clippy::unwrap_used, clippy::expect_used)]

fn main() {
    // Live preview (scripts/dev-live-preview.sh) makes the program read its UI
    // from disk at run time: development only, never a shipped binary. Any
    // value of the variable counts as set.
    println!("cargo:rerun-if-env-changed=SLINT_LIVE_PREVIEW");
    if std::env::var_os("SLINT_LIVE_PREVIEW").is_some()
        && !std::env::var("PROFILE").is_ok_and(|p| p == "debug")
    {
        panic!(
            "SLINT_LIVE_PREVIEW is set in a non-debug build: a live-preview binary reads its UI \
             from disk and must never ship. Unset SLINT_LIVE_PREVIEW (live preview is for \
             scripts/dev-live-preview.sh only)."
        );
    }
    let mut config = slint_build::CompilerConfiguration::new()
        .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);
    // Element ids and type names for the testing API (addendum G-19, G-20) in
    // the dev and test profiles only (cargo's PROFILE is "debug" for both);
    // release builds carry none.
    println!("cargo:rerun-if-env-changed=PROFILE");
    if std::env::var("PROFILE").is_ok_and(|p| p == "debug") {
        config = config.with_debug_info(true);
    }
    let entry = "../mr-gui/ui/app.slint";
    if let Err(e) = slint_build::compile_with_config(entry, config) {
        eprintln!("slint compile failed: {e}");
        std::process::exit(1);
    }
}
