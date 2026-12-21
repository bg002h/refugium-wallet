//! Studio factory phase 0 (SP-2.2): how the ten `texts.rs` files and `variants.rs` re-export the words
//! that moved to `refugium-words`. One test per TRACE row.

use std::path::Path;

fn src(rel: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(rel))
        .unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The ten `texts.rs` files (path under `src`) and the `refugium-words` module each re-exports.
const TEXTS: [(&str, &str); 10] = [
    ("texts.rs", "shell"),
    ("balance/texts.rs", "balance"),
    ("create/texts.rs", "create"),
    ("dashboard/texts.rs", "dashboard"),
    ("dashboard/grid/texts.rs", "grid"),
    ("restore/texts.rs", "restore"),
    ("saveload/texts.rs", "saveload"),
    ("send/texts.rs", "send"),
    ("wallet/texts.rs", "wallet"),
    ("wizard/texts.rs", "wizard"),
];

/// SP-2.2: each of the ten files has `pub use refugium_words::<file>::*;` as its first item after the
/// module comment (the leading `//!` lines; a plain comment and an `#[allow(unused_imports)]` on the
/// re-export of an empty module do not count as items).
#[test]
fn words_reexport_is_first_item() {
    let mut bad = Vec::new();
    for (rel, module) in TEXTS {
        let text = src(rel);
        let first = text.lines().skip_while(|l| l.starts_with("//!")).find(|l| {
            !l.trim().is_empty()
                && !l.starts_with("//")
                && !l.starts_with("#[allow(unused_imports)]")
        });
        let want = format!("pub use refugium_words::{module}::*;");
        if first != Some(want.as_str()) {
            bad.push(format!("{rel}: first item is not {want}"));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// SP-2.2: `variants.rs:19` is the re-export, and no second copy of the constant is left in the file.
#[test]
fn variants_button_label_is_reexported() {
    let text = src("variants.rs");
    let want = "pub use refugium_words::variants::BUTTON_LABEL;";
    assert_eq!(
        text.lines().nth(18),
        Some(want),
        "variants.rs:19 is not {want}"
    );
    assert!(
        !text.contains("const BUTTON_LABEL"),
        "variants.rs still holds a copy of BUTTON_LABEL"
    );
}
