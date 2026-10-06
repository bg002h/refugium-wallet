//! Compiles the Slint UI with every image and font embedded (addendum G-2).
#![deny(clippy::unwrap_used, clippy::expect_used)]

fn main() {
    let mut config = slint_build::CompilerConfiguration::new()
        .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);
    // Element ids and type names for the testing API (addendum G-19, G-20) in
    // the dev and test profiles only (cargo's PROFILE is "debug" for both);
    // release builds carry none.
    println!("cargo:rerun-if-env-changed=PROFILE");
    if std::env::var("PROFILE").is_ok_and(|p| p == "debug") {
        config = config.with_debug_info(true);
    }
    if let Err(e) = slint_build::compile_with_config("ui/app.slint", config) {
        eprintln!("slint compile failed: {e}");
        std::process::exit(1);
    }
}
