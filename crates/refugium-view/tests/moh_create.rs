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

const NOW: u64 = 1_790_986_000;

/// The Owner and heir preset with its seeds as W1 leaves them (both Grown).
fn owner_heir() -> CreateModel {
    let mut m = CreateModel::new();
    m.set_now(NOW);
    m.start_toggle_preset("owner-heir").unwrap();
    m
}

fn seed_of(m: &CreateModel, kind: SeedKind) -> refugium_view::create::menu::seeds::SeedId {
    m.build_seeds()
        .into_iter()
        .find(|s| s.kind == kind)
        .expect("the seed")
}

/// The approval the sitting accepts for `m`'s plan: its `configuration`.
fn approval_configuration(m: &mut CreateModel) -> serde_json::Value {
    use refugium_node::node::{Network, Node, Tip};
    use refugium_view::create::RealApi;
    use refugium_view::create::sitting::ExportOutcome;
    let dir = std::env::temp_dir().join(format!("moh-create-{}-{}", std::process::id(), line!()));
    std::fs::create_dir_all(&dir).unwrap();
    m.choose_sitting_folder(dir);
    let node = Node::new(
        Network::signet(),
        std::path::PathBuf::from("/nonexistent/.cookie"),
    );
    assert!(matches!(
        m.export_plan(&node, &RealApi),
        ExportOutcome::Written(_)
    ));
    let tip = Tip {
        blocks: 200_000,
        mediantime: NOW - 600,
    };
    let v = m.preview_offline_sitting(tip).unwrap();
    m.accept_offline_preview(&v).unwrap();
    m.retained_offline_approval().unwrap().clone()
}

/// R-22 (A4, STOP-2 (a), STOP-4): the passphrase switch is per seed, the heir's too; the draft
/// and the approval's `sitting.make` entries carry it; root 1 has no entry.
#[test]
fn moh_a4_passphrase_switch_records_in_approval() {
    let mut m = owner_heir();
    let (creator, heir) = (seed_of(&m, SeedKind::Creator), seed_of(&m, SeedKind::Heir));
    assert!(
        !m.seed_passphrase(creator) && !m.seed_passphrase(heir),
        "off by default"
    );
    assert!(
        m.set_seed_passphrase(heir, true),
        "the heir's row has the switch"
    );
    assert!(m.seed_passphrase(heir) && !m.seed_passphrase(creator));
    assert!(!m.set_seed_passphrase(heir, true), "no change, no report");
    let flags = |v: &serde_json::Value| -> Vec<(String, bool)> {
        v["make"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| (e["seed"].to_string(), e["passphrase"].as_bool().unwrap()))
            .collect()
    };
    let draft: serde_json::Value = serde_json::from_slice(&m.to_draft()).unwrap();
    let in_draft = flags(&draft["sitting"]);
    assert_eq!(in_draft.len(), 2, "two seed rows and no root 1 entry");
    assert_eq!(in_draft.iter().filter(|(_, on)| *on).count(), 1);
    // The draft comes back with the switch.
    let mut back = CreateModel::new();
    assert!(back.from_draft(&m.to_draft()));
    assert!(back.seed_passphrase(seed_of(&back, SeedKind::Heir)));
    assert!(!back.seed_passphrase(seed_of(&back, SeedKind::Creator)));
    // The approval's configuration carries the same flags.
    m.set_sibling_tick(true);
    let a = approval_configuration(&mut m);
    assert_eq!(flags(&a["configuration"]["sitting"]), in_draft);
    // Turned off again: the flag goes back to false.
    let mut m = owner_heir();
    let heir = seed_of(&m, SeedKind::Heir);
    assert!(m.set_seed_passphrase(heir, true));
    assert!(m.set_seed_passphrase(heir, false));
    let draft: serde_json::Value = serde_json::from_slice(&m.to_draft()).unwrap();
    assert!(flags(&draft["sitting"]).iter().all(|(_, on)| !*on));
}

/// R-34 (A4): the words QR switch is a `words_qr` key of the `sitting` object in the draft and
/// the approval, beside `make`, `known` and `hot`; off by default, never under `make`.
#[test]
fn moh_a4_words_qr_switch_records_in_approval() {
    let mut m = owner_heir();
    assert!(!m.words_qr(), "off by default");
    let draft: serde_json::Value = serde_json::from_slice(&m.to_draft()).unwrap();
    assert_eq!(draft["sitting"]["words_qr"], serde_json::json!(false));
    m.set_words_qr(true);
    assert!(m.words_qr());
    let draft: serde_json::Value = serde_json::from_slice(&m.to_draft()).unwrap();
    assert_eq!(draft["sitting"]["words_qr"], serde_json::json!(true));
    assert!(
        draft["sitting"]["make"]
            .as_array()
            .unwrap()
            .iter()
            .all(|e| e.get("words_qr").is_none()),
        "not under make"
    );
    let mut back = CreateModel::new();
    assert!(back.from_draft(&m.to_draft()));
    assert!(back.words_qr());
    m.set_sibling_tick(true);
    let a = approval_configuration(&mut m);
    assert_eq!(
        a["configuration"]["sitting"]["words_qr"],
        serde_json::json!(true)
    );
}

/// P-W2 (A4): the three instruction variants of step 4.
#[test]
fn moh_p_a4_instruction_variants() {
    const BOTH: &str =
        "Both seeds grow from root 1, so one backup restores both. Press Export when ready.";
    const DRAWN: &str =
        "Grown seeds share root 1's backup; a Drawn seed gets its own. Press Export when ready.";
    const PASS: &str = "Grown seeds share root 1's backup, but a passphrase seed also needs its passphrase. Press Export when ready.";
    let mut m = owner_heir();
    let (creator, heir) = (seed_of(&m, SeedKind::Creator), seed_of(&m, SeedKind::Heir));
    let intro = |m: &CreateModel| m.step4_page().unwrap().intro;
    assert_eq!(intro(&m), BOTH, "both Grown, every switch off");
    assert!(m.set_seed_make(heir, Make::Draws));
    assert_eq!(intro(&m), DRAWN, "a Drawn row");
    assert!(m.set_seed_make(heir, Make::Grown));
    assert_eq!(intro(&m), BOTH);
    assert!(m.set_seed_passphrase(creator, true));
    assert_eq!(intro(&m), PASS, "a switch on, radios Grown");
    assert!(m.set_seed_make(heir, Make::Draws));
    assert_eq!(intro(&m), PASS, "the switch wins over a Drawn row");
    assert!(m.set_seed_passphrase(creator, false));
    assert_eq!(intro(&m), DRAWN);
}

/// R-39 (A5, W-5): the prefilled path is `<dir>/<owner> and <heir>.refugium`; the ten characters
/// `/ \ : * ? " < > |` and control characters in a name become `-`; an existing file gives the
/// first free " 2", " 3" before `.refugium`.
#[test]
fn moh_a5_default_path_and_free_name() {
    use refugium_view::saveload::model::default_save_path;
    let dir = std::env::temp_dir().join(format!("moh-a5-path-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    assert_eq!(
        default_save_path(&dir, "Owner", "Heir"),
        dir.join("Owner and Heir.refugium")
    );
    // Every character of the list, and a control character, becomes `-`.
    for bad in [
        '/', '\\', ':', '*', '?', '"', '<', '>', '|', '\u{7}', '\u{0}', '\n',
    ] {
        let name = format!("A{bad}B");
        assert_eq!(
            default_save_path(&dir, &name, "Heir"),
            dir.join("A-B and Heir.refugium"),
            "{bad:?}"
        );
    }
    // The first free number: the base name exists, then " 2" too.
    std::fs::write(dir.join("Owner and Heir.refugium"), b"x").unwrap();
    assert_eq!(
        default_save_path(&dir, "Owner", "Heir"),
        dir.join("Owner and Heir 2.refugium")
    );
    std::fs::write(dir.join("Owner and Heir 2.refugium"), b"x").unwrap();
    assert_eq!(
        default_save_path(&dir, "Owner", "Heir"),
        dir.join("Owner and Heir 3.refugium")
    );
    // A file of another case does not count as a collision where names are case-sensitive.
    #[cfg(target_os = "linux")]
    {
        std::fs::write(dir.join("ann and ben.refugium"), b"x").unwrap();
        assert_eq!(
            default_save_path(&dir, "Ann", "Ben"),
            dir.join("Ann and Ben.refugium")
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
