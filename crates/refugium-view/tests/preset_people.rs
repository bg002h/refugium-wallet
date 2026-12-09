//! H-11: choosing a Create preset pre-fills step 2's People rows, one row per
//! participant the preset's policy has, each with its role ticked.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::create::{CreateModel, Role};

/// The roles of every row, in row order (one ticked role each).
fn shape(m: &CreateModel) -> Vec<Vec<Role>> {
    m.participants().into_iter().map(|id| m.roles(id)).collect()
}

#[test]
fn h11_prefilled_rows_have_blank_names_and_no_letters() {
    let mut m = CreateModel::new();
    assert!(m.start_toggle_preset("2of3-heir").is_ok());
    for id in m.participants() {
        assert_eq!(m.name(id), "");
        for r in m.roles(id) {
            assert!(m.kit_letters(id, r).is_empty());
        }
    }
}

#[test]
fn h11_build_my_own_is_unchanged() {
    let m = CreateModel::new();
    assert_eq!(shape(&m), vec![vec![Role::Creator]]);
}
