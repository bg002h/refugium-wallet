//! Studio factory phase 0 (SP-2): where the crates keep their files after the split.
//! One test per TRACE row; later steps add their rows to this file.

use std::path::Path;

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// SP-2.1: the skin's sources live in `crates/mr-gui-ui/ui`, none in the old place (mr-gui, then ui).
#[test]
fn p0_skin_ui_lives_in_mr_gui_ui() {
    let root = root();
    assert!(
        root.join("crates/mr-gui-ui/ui/app.slint").is_file(),
        "crates/mr-gui-ui/ui/app.slint missing"
    );
    assert!(
        !root.join("crates/mr-gui").join("ui").exists(),
        "the old skin directory (mr-gui, then ui) still exists"
    );
}

/// SP-2.3: `Route` lives in `refugium-bridge`; `refugium_view::route` re-exports the same type.
#[test]
fn p0_route_lives_in_bridge() {
    use std::any::TypeId;
    assert_eq!(refugium_bridge::route::Route::ALL.len(), 27);
    assert_eq!(
        TypeId::of::<refugium_bridge::route::Route>(),
        TypeId::of::<refugium_view::route::Route>(),
        "the two Route paths are two types"
    );
}
