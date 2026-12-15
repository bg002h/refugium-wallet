//! MOH (design/SPEC_minimal_owner_heir.md): the view-model rows of the CREATE lane.
//! Test names are the TRACE names of design/PLAN_minimal_owner_heir.md.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::create::menu::path::PathKind;
use refugium_view::create::menu::seeds::{Make, SeedKind};
use refugium_view::create::menu::{Band, RefugeId};
use refugium_view::create::{CreateModel, Role, RowId};

fn add_path(m: &mut CreateModel, r: RefugeId, ticked: &[RowId], kind: PathKind) {
    m.open_picker(r);
    for t in ticked {
        m.picker_tick(*t, true);
    }
    m.picker_choose(kind);
    m.picker_add().expect("the path is added");
}

/// The kind-by-kind default (spec D1): a Creator and an Heir seed start Grown, a Cosigner and an
/// Emergency seed start Drawn.
fn expected(kind: SeedKind) -> Make {
    match kind {
        SeedKind::Creator | SeedKind::Heir => Make::Grown,
        SeedKind::Cosigner | SeedKind::Emergency => Make::Draws,
    }
}

/// The seeds of `m` with their make, in seed order, as (kind, make).
fn makes(m: &CreateModel) -> Vec<(SeedKind, Option<Make>)> {
    m.build_seeds()
        .into_iter()
        .map(|s| (s.kind, m.seed_make(s)))
        .collect()
}

/// R-1 (spec D1, A4): every preset card seeds each row by its kind; Build my own keeps Drawn.
#[test]
fn moh_a4_every_preset_seeds_default_by_kind() {
    let presets = CreateModel::new().offered_presets();
    assert!(presets.contains(&"owner-heir"));
    for preset in presets {
        let mut m = CreateModel::new();
        m.start_toggle_preset(preset).unwrap();
        let rows = makes(&m);
        assert!(!rows.is_empty(), "{preset} has seeds");
        for (kind, make) in rows {
            assert_eq!(make, Some(expected(kind)), "{preset}: a {kind:?} seed");
        }
    }
    // Build my own: every kind starts Drawn.
    let mut m = CreateModel::new();
    let a = m.people()[0];
    let b = m.add_person();
    m.tick_role(b, Role::Cosigner, true);
    let c = m.add_person();
    m.tick_role(c, Role::Heir, true);
    let vault = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, vault, &[a, b], PathKind::Multisig);
    add_path(&mut m, vault, &[c], PathKind::PrimaryHeir);
    let rows = makes(&m);
    for kind in [SeedKind::Creator, SeedKind::Cosigner, SeedKind::Heir] {
        assert!(
            rows.iter().any(|(k, _)| *k == kind),
            "a {kind:?} seed exists"
        );
    }
    for (kind, make) in rows {
        assert_eq!(make, Some(Make::Draws), "Build my own: a {kind:?} seed");
    }
}

/// R-31 (spec D1): the quorum presets seed by kind too.
#[test]
fn moh_d1_quorum_presets_default_by_kind() {
    let mut m = CreateModel::new();
    m.start_toggle_preset("2of3-heir").unwrap();
    let rows = makes(&m);
    let count = |k: SeedKind| rows.iter().filter(|(kind, _)| *kind == k).count();
    assert_eq!(count(SeedKind::Creator), 1);
    assert_eq!(count(SeedKind::Cosigner), 2);
    assert_eq!(count(SeedKind::Heir), 1);
    for (kind, make) in &rows {
        assert_eq!(*make, Some(expected(*kind)), "2of3-heir: a {kind:?} seed");
    }

    let mut m = CreateModel::new();
    m.start_toggle_preset("3of5-2heirs").unwrap();
    let rows = makes(&m);
    let count = |k: SeedKind| rows.iter().filter(|(kind, _)| *kind == k).count();
    assert_eq!(count(SeedKind::Creator), 1);
    assert_eq!(count(SeedKind::Cosigner), 4);
    assert_eq!(count(SeedKind::Heir), 2);
    for (kind, make) in &rows {
        assert_eq!(*make, Some(expected(*kind)), "3of5-2heirs: a {kind:?} seed");
    }
}
