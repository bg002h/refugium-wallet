//! Compiles the Slint UI with every image and font embedded (addendum G-2),
//! and stamps the git commit into `mr-gui --version` (process audit
//! 2026-10-06, Part 2 item A): `MR_GUI_GIT_COMMIT` is HEAD's 8-digit short
//! hash, with `-dirty` when a tracked file differs from HEAD, or `unknown`
//! when this crate is not built from its own git checkout (the Nix builds'
//! filtered source has no `.git`; a vendored copy inside another
//! repository; no `git` on the PATH). No dependency: it runs `git` and
//! falls back quietly.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let manifest = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default());
    let stamp = stamp(&manifest.join("../..")).unwrap_or_else(|| "unknown".to_owned());
    println!("cargo:rustc-env=MR_GUI_GIT_COMMIT={stamp}");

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

/// `git -C <root> <args>`, its trimmed stdout when it succeeds.
fn git(root: &Path, args: &[&str]) -> Option<String> {
    let o = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()?;
    o.status
        .success()
        .then(|| String::from_utf8_lossy(&o.stdout).trim().to_owned())
}

fn stamp(root: &Path) -> Option<String> {
    // Only this workspace's own checkout: a copy of the crate inside some
    // other repository must not take that repository's commit.
    let top = git(root, &["rev-parse", "--show-toplevel"])?;
    if Path::new(&top).canonicalize().ok()? != root.canonicalize().ok()? {
        return None;
    }
    // Re-run when HEAD moves (a commit, a checkout) or the index changes,
    // and when the sources the binary is built from change, so `-dirty`
    // follows an edit to them. A path that does not exist would re-run
    // this script on every build, so only existing ones are watched. In a
    // linked worktree HEAD and the index are its own, the refs live in the
    // common directory.
    let git_dir = PathBuf::from(git(root, &["rev-parse", "--absolute-git-dir"])?);
    let common = git(root, &["rev-parse", "--git-common-dir"]).map_or_else(
        || git_dir.clone(),
        |c| {
            let c = PathBuf::from(c);
            if c.is_absolute() { c } else { root.join(c) }
        },
    );
    let mut watch = vec![
        git_dir.join("HEAD"),
        git_dir.join("index"),
        common.join("packed-refs"),
    ];
    if let Some(r) = git(root, &["symbolic-ref", "-q", "HEAD"]) {
        watch.push(common.join(r));
    }
    watch.extend(
        [
            "Cargo.toml",
            "Cargo.lock",
            "crates/mr-gui/Cargo.toml",
            "crates/mr-gui/src",
            "crates/mr-gui/ui",
            "crates/refugium-view/Cargo.toml",
            "crates/refugium-view/src",
        ]
        .map(|p| root.join(p)),
    );
    for p in watch.iter().filter(|p| p.exists()) {
        println!("cargo:rerun-if-changed={}", p.display());
    }

    let hash = git(root, &["rev-parse", "--short=8", "HEAD"])?;
    if hash.len() != 8 || !hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return None;
    }
    // Tracked files only: an untracked file (cargo's own `.cargo-ok` in a
    // `cargo install --git` checkout) does not make the build dirty. No
    // optional locks, so a build never rewrites the index.
    let status = git(
        root,
        &[
            "--no-optional-locks",
            "status",
            "--porcelain",
            "--untracked-files=no",
        ],
    )?;
    Some(if status.is_empty() {
        hash
    } else {
        format!("{hash}-dirty")
    })
}
