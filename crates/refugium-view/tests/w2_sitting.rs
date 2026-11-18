//! W2 (design/SPEC_w2_mr_gui_sitting.md §W2-21), `w2_sitting.rs`: one test per
//! TRACE row of mr-gui's side of the sitting that runs in the model suite
//! (the TRACE file of W2 indexes them). Phase D adds the first row.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::process::Command;

/// The workspace root (this crate's manifest is two levels below it).
fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Row `w2_sitting_deleted` (§W2-14): the Sitting build is gone: no `sitting`
/// feature on mr-gui, no file of it tracked, no check script.
#[test]
fn w2_sitting_deleted() {
    let root = workspace_root();
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let meta = Command::new(&cargo)
        .args(["metadata", "--locked", "--format-version", "1", "--no-deps"])
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(meta.status.success(), "cargo metadata failed");
    let meta: serde_json::Value = serde_json::from_slice(&meta.stdout).unwrap();
    let pkg = meta["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == "mr-gui")
        .expect("mr-gui is a workspace package");
    let features = pkg["features"].as_object().unwrap();
    assert!(
        !features.contains_key("sitting"),
        "mr-gui still has the feature `sitting`"
    );

    let ls = Command::new("git")
        .args(["ls-files", "crates/mr-gui"])
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(ls.status.success(), "git ls-files failed");
    let ls = String::from_utf8(ls.stdout).unwrap();
    let left: Vec<&str> = ls
        .lines()
        .filter(|p| {
            p.starts_with("crates/mr-gui/src/sitting/")
                || *p == "crates/mr-gui/ui/sitting.slint"
                || (p.starts_with("crates/mr-gui/tests/sitting_") && p.ends_with(".rs"))
        })
        .collect();
    assert!(left.is_empty(), "Sitting files still tracked: {left:?}");

    assert!(
        !root.join("scripts/sitting-feature-check.sh").exists(),
        "scripts/sitting-feature-check.sh still exists"
    );
}
