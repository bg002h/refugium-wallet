//! H-11: choosing a Create preset pre-fills step 2's People rows, one row per
//! participant the preset's policy has, each with its role ticked.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::create::{CreateModel, Role};

/// The roles of every row, in row order (one ticked role each).
fn shape(m: &CreateModel) -> Vec<Vec<Role>> {
    m.participants().into_iter().map(|id| m.roles(id)).collect()
}

fn owners_and_heirs(owners: usize, heirs: usize) -> Vec<Vec<Role>> {
    let mut v = vec![vec![Role::Creator]];
    v.extend((1..owners).map(|_| vec![Role::Cosigner]));
    v.extend((0..heirs).map(|_| vec![Role::Heir]));
    v
}

#[test]
fn h11_owner_heir_fills_one_owner_one_heir() {
    let mut m = CreateModel::new();
    assert!(m.choose_preset("owner-heir"));
    assert_eq!(shape(&m), owners_and_heirs(1, 1));
}

#[test]
fn h11_2of3_heir_fills_three_owners_one_heir() {
    let mut m = CreateModel::new();
    assert!(m.choose_preset("2of3-heir"));
    assert_eq!(shape(&m), owners_and_heirs(3, 1));
}

#[test]
fn h11_3of5_2heirs_fills_five_owners_two_heirs() {
    let mut m = CreateModel::new();
    assert!(m.choose_preset("3of5-2heirs"));
    assert_eq!(shape(&m), owners_and_heirs(5, 2));
}

#[test]
fn h11_tr_presets_fill_like_their_wsh_forms() {
    for (name, o, h) in [
        ("owner-heir-tr", 1, 1),
        ("2of3-heir-tr", 3, 1),
        ("3of5-2heirs-tr", 5, 2),
    ] {
        let mut m = CreateModel::new();
        m.set_level(refugium_view::create::Level::Advanced);
        assert!(m.choose_preset(name), "{name}");
        assert_eq!(shape(&m), owners_and_heirs(o, h), "{name}");
    }
}

#[test]
fn h11_prefilled_rows_have_blank_names_and_no_letters() {
    let mut m = CreateModel::new();
    assert!(m.choose_preset("2of3-heir"));
    for id in m.participants() {
        assert_eq!(m.name(id), "");
        for r in m.roles(id) {
            assert!(m.kit_letters(id, r).is_empty());
        }
    }
}

#[test]
fn h11_rows_stay_editable() {
    let mut m = CreateModel::new();
    assert!(m.choose_preset("owner-heir"));
    let ids = m.participants();
    m.set_name(ids[1], "Ben");
    assert_eq!(m.name(ids[1]), "Ben");
    assert!(m.tick_row_role(ids[1], Role::Heir, false));
    assert!(m.roles(ids[1]).is_empty());
    assert!(m.tick_row_role(ids[1], Role::Heir, true));
    let extra = m.add_participant();
    assert_eq!(m.participants().len(), 3);
    m.remove_participant(extra);
    m.remove_participant(ids[1]);
    assert_eq!(shape(&m), owners_and_heirs(1, 0));
}

#[test]
fn h11_a_different_preset_before_editing_replaces_the_rows() {
    let mut m = CreateModel::new();
    assert!(m.choose_preset("owner-heir"));
    assert!(m.choose_preset("3of5-2heirs"));
    assert_eq!(shape(&m), owners_and_heirs(5, 2));
    assert!(m.choose_preset("owner-heir"));
    assert_eq!(shape(&m), owners_and_heirs(1, 1));
}

#[test]
fn h11_a_different_preset_after_editing_keeps_the_rows() {
    // Today's behaviour for a switch with edits: the rows are not touched.
    let mut m = CreateModel::new();
    assert!(m.choose_preset("2of3-heir"));
    let ids = m.participants();
    m.set_name(ids[0], "Ann");
    assert!(m.choose_preset("owner-heir"));
    // Owner and heir has no Co-signer seat, so today's switch unticks the
    // Co-signers (their rows stay, empty); nothing else moves.
    assert_eq!(
        shape(&m),
        vec![vec![Role::Creator], vec![], vec![], vec![Role::Heir]]
    );
    assert_eq!(m.name(m.participants()[0]), "Ann");
}

#[test]
fn h11_build_my_own_is_unchanged() {
    let mut m = CreateModel::new();
    m.choose_build_my_own();
    assert_eq!(shape(&m), vec![vec![Role::Creator]]);
}
