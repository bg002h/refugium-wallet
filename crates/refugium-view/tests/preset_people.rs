//! H-11: choosing a Create preset pre-fills step 2's People rows, one row per
//! participant the preset's policy has, each with its role ticked.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::create::{CreateModel, Role};

#[path = "support/taproot.rs"]
mod taproot;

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

// ---- restored from 12e93ea5 (RW-1 port, on the plane) ----

/// The roles of every person of the plane, in the order added.
fn plane_shape(m: &CreateModel) -> Vec<Vec<Role>> {
    m.people()
        .into_iter()
        .map(|id| m.person_roles(id))
        .collect()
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
    assert!(m.start_toggle_preset("owner-heir").is_ok());
    assert_eq!(plane_shape(&m), owners_and_heirs(1, 1));
}

#[test]
fn h11_2of3_heir_fills_three_owners_one_heir() {
    let mut m = CreateModel::new();
    assert!(m.start_toggle_preset("2of3-heir").is_ok());
    assert_eq!(plane_shape(&m), owners_and_heirs(3, 1));
}

#[test]
fn h11_3of5_2heirs_fills_five_owners_two_heirs() {
    let mut m = CreateModel::new();
    assert!(m.start_toggle_preset("3of5-2heirs").is_ok());
    assert_eq!(plane_shape(&m), owners_and_heirs(5, 2));
}

#[test]
fn h11_tr_presets_fill_like_their_wsh_forms() {
    for (wsh, o, h) in [
        ("owner-heir", 1, 1),
        ("2of3-heir", 3, 1),
        ("3of5-2heirs", 5, 2),
    ] {
        let mut m = CreateModel::new();
        m.set_level(refugium_view::create::Level::Advanced);
        assert!(m.start_toggle_preset(wsh).is_ok(), "{wsh}");
        let m = taproot::as_taproot(&m, wsh);
        assert_eq!(plane_shape(&m), owners_and_heirs(o, h), "{wsh}-tr");
    }
}

#[test]
fn h11_rows_stay_editable() {
    let mut m = CreateModel::new();
    assert!(m.start_toggle_preset("owner-heir").is_ok());
    let ids = m.people();
    m.set_person_name(ids[1], "Ben");
    assert_eq!(m.person_name(ids[1]), "Ben");
    m.tick_role(ids[1], Role::Helper, true);
    assert!(m.person_roles(ids[1]).contains(&Role::Helper));
    m.tick_role(ids[1], Role::Helper, false);
    assert_eq!(m.person_roles(ids[1]), [Role::Heir]);
    let extra = m.add_person();
    assert_eq!(m.people().len(), 3);
    m.remove_person(extra);
    assert_eq!(m.people().len(), 2);
    // A signer of a catalog refuge stays until its refuge is removed (S4-3).
    assert!(m.remove_person_reason(ids[1]).is_some());
    m.remove_person(ids[1]);
    assert_eq!(m.people().len(), 2);
}
