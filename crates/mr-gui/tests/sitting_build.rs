//! W-14 stage 4 (S4-4, S4-16, S4-17): what the built `mr-gui` binary holds.
//! The online build never holds the Sitting's texts; the `sitting` build holds
//! them (the control that the scan can see them). One test per build, so each
//! is `cfg`-selected by the feature.
#![deny(clippy::unwrap_used, clippy::expect_used)]

/// S4-T2 (the Letters heading).
const T2: &str = "Letters this root's plate names";
/// S4-T10 (`mr root`'s toss rule, a literal copy so the scan needs no import).
const T10: &str = "ONE DRAW = ONE PILL TOSSED: shake the bag, take one pill, toss it in your hand, type only the word facing up (never the other side), put the pill back; 22 draws";

fn binary_bytes() -> Vec<u8> {
    std::fs::read(env!("CARGO_BIN_EXE_mr-gui")).unwrap_or_else(|e| panic!("read mr-gui: {e}"))
}

fn holds(hay: &[u8], needle: &str) -> bool {
    let n = needle.as_bytes();
    hay.windows(n.len()).any(|w| w == n)
}

/// The Sitting's `.slint` sources: `ui/sitting.slint` and every `.slint` file in `ui/sitting/`.
#[cfg(feature = "sitting")]
fn sitting_slint_sources() -> Vec<(std::path::PathBuf, String)> {
    let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui");
    let mut paths = vec![ui.join("sitting.slint")];
    if let Ok(dir) = std::fs::read_dir(ui.join("sitting")) {
        paths.extend(
            dir.flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "slint")),
        );
    }
    paths
        .into_iter()
        .map(|p| {
            let text =
                std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("read {}: {e}", p.display()));
            (p, text)
        })
        .collect()
}

#[cfg(not(feature = "sitting"))]
#[test]
fn w14s4_online_binary_lacks_sitting_texts() {
    let b = binary_bytes();
    assert!(!holds(&b, T2), "the online binary holds S4-T2");
    assert!(!holds(&b, T10), "the online binary holds S4-T10");
}

#[cfg(feature = "sitting")]
#[test]
fn w14s4_sitting_binary_has_sitting_texts() {
    let b = binary_bytes();
    assert!(holds(&b, T2), "the sitting binary lacks S4-T2");
    assert!(holds(&b, T10), "the sitting binary lacks S4-T10");
    // The window gets both from Rust (`texts.rs`, mr-codec), never a `.slint` literal.
    for (path, text) in sitting_slint_sources() {
        assert!(!text.contains(T2), "{} holds S4-T2", path.display());
        assert!(!text.contains(T10), "{} holds S4-T10", path.display());
    }
}
