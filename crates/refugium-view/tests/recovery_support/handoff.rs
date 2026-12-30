//! The creator side of scripts/recovery-drill.sh. All entropy is public test data.
use super::*;
use mr_codec::api::{self, ExportRequest, KeyRequest, Network as MrNetwork, ScriptedIo};
use refugium_view::create::menu::{path::Field, seeds::Make};
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Layout {
    Independent,
    Root,
}

pub(super) fn configure(m: &mut CreateModel, v: RefugeId, people: [RowId; 3], layout: Layout) {
    add_path(m, v, &people, PathKind::Decaying);
    let path = m.paths(v)[0];
    m.set_path_keys(path, 3);
    m.set_path_keys_after(path, 2);
    m.set_field(path, Field::DecayWait, "6");
    for seed in m.build_seeds() {
        let grown = layout == Layout::Root && seed.person != people[1];
        m.set_seed_make(seed, if grown { Make::Grown } else { Make::Draws });
    }
    let summary = m.path_row(path);
    assert_eq!(
        summary.contains("After the decay wait, the root alone meets the threshold"),
        layout == Layout::Root,
        "{summary}"
    );
    if layout == Layout::Root {
        assert!(
            summary.contains("one additional signature is needed"),
            "{summary}"
        );
    }
}

impl Layout {
    pub(super) fn dir(self) -> PathBuf {
        PathBuf::from(
            std::env::var_os("RW_DRILL_DIR").expect("recovery-drill.sh scratch directory"),
        )
        .join(match self {
            Self::Root => "root",
            Self::Independent => "independent",
        })
    }
}

enum ExpectedCopy {
    Seed {
        slot: String,
    },
    Public {
        record_label: String,
        prefix: &'static str,
    },
}

/// The driver's `<Owner>-kit.txt` files: kit title -> (label, typed string) rows, in file order.
pub(crate) type KitFiles = BTreeMap<String, Vec<(String, String)>>;

/// Read every `<Owner>-kit.txt` the PTY driver wrote ("kit <title>", then `label TAB string`).
pub(crate) fn read_kit_files(dir: &std::path::Path) -> KitFiles {
    let mut kits = KitFiles::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        assert!(name.ends_with("-kit.txt"), "unexpected driver file {name}");
        let text = std::fs::read_to_string(&path).unwrap();
        let mut lines = text.lines();
        let title = lines
            .next()
            .and_then(|l| l.strip_prefix("kit "))
            .unwrap_or_else(|| panic!("{name} does not start with a kit line"))
            .to_owned();
        let rows = lines
            .map(|l| {
                let (label, value) = l.split_once('\t').expect("label TAB string");
                (label.to_owned(), value.to_owned())
            })
            .collect();
        assert!(kits.insert(title, rows).is_none(), "{name}: duplicate kit");
    }
    kits
}

/// The secret strings in the driver's kit files: every seed, root and phone-wallet plate.
pub(crate) fn secret_strings(items: &[(String, String, String)], kits: &KitFiles) -> Vec<String> {
    let is_slot = |v: &str| match v.split_once(' ') {
        Some(("seed" | "hot", l)) => l.len() == 1,
        Some(("root", n)) => n.parse::<u8>().is_ok(),
        _ => false,
    };
    items
        .iter()
        .filter(|(_, _, value)| is_slot(value))
        .map(|(kit, label, _)| kit_string(kits, kit, label).to_owned())
        .collect()
}

fn kit_string<'a>(kits: &'a KitFiles, kit: &str, label: &str) -> &'a str {
    kits.get(kit)
        .and_then(|rows| rows.iter().find(|(l, _)| l == label))
        .map(|(_, v)| v.as_str())
        .unwrap_or_else(|| panic!("the driver's kit file for {kit} has no string for {label}"))
}

/// The inventory (`core.inventory`, spec 4.4: the `.kits.json` bytes) and the driver's
/// `<Owner>-kit.txt` strings, against the one expected map of this layout. With no layout (the
/// example shape) there is no map: every mr1 and mk1 string a kit file holds must equal a record
/// of that kit's public kit. `hot` is the phone wallet's letter, read from the receipt.
pub(super) fn check_inventory(
    m: &CreateModel,
    layout: Option<Layout>,
    items: &[(String, String, String)],
    kits: &KitFiles,
    hot: &str,
) {
    let published = |kit: &str| {
        (0..3)
            .map_while(|i| m.public_kit(i))
            .find(|k| k.title == kit)
            .unwrap_or_else(|| panic!("no public kit titled {kit}"))
    };
    assert_eq!(
        kits.values().map(Vec::len).sum::<usize>(),
        items.len(),
        "the driver's kit files and the inventory differ in size"
    );
    for (kit, label, _) in items {
        kit_string(kits, kit, label);
    }
    let Some(layout) = layout else {
        for (kit, rows) in kits {
            let export = published(kit);
            for (label, value) in rows {
                if value.starts_with("mr1") || value.starts_with("mk1") {
                    assert!(
                        export.records.iter().any(|r| &r.value == value),
                        "{kit} / {label}: not a record of the public kit"
                    );
                }
            }
        }
        return;
    };
    let mut expected = BTreeMap::new();
    // This independent distribution contract comes from the three fixture roles.
    // No expected recipient, seed or seat is inferred from the produced inventory.
    for (owner, letter) in [("Alice", 'B'), ("Bob", 'C'), ("Carol", 'D')] {
        let kit = format!("{owner}'s kit");
        let (label, slot) = if owner == "Alice" && layout == Layout::Root {
            (format!("Root 1 plate, {kit}"), "root 1".to_owned())
        } else {
            (
                format!("Seed {letter} plate, {kit}"),
                format!("seed {letter}"),
            )
        };
        expected.insert((kit.clone(), label), ExpectedCopy::Seed { slot });
        expected.insert(
            (kit.clone(), format!("{kit}, the card · part 1 of 1")),
            ExpectedCopy::Public {
                record_label: "Refugium card · part 1 of 1".into(),
                prefix: "mr1",
            },
        );
        for (seat, other) in ['B', 'C', 'D']
            .into_iter()
            .enumerate()
            .filter(|(_, c)| *c != letter)
        {
            for part in 1..=2 {
                expected.insert(
                    (
                        kit.clone(),
                        format!("{kit}, key {other} · part {part} of 2"),
                    ),
                    ExpectedCopy::Public {
                        record_label: format!("Key {other} · seat @{seat} · part {part} of 2"),
                        prefix: "mk1",
                    },
                );
            }
        }
    }
    expected.insert(
        (
            "Alice's kit".into(),
            format!("Phone wallet seed plate (HOT SEED {hot})"),
        ),
        ExpectedCopy::Seed {
            slot: format!("hot {hot}"),
        },
    );
    assert_eq!(
        items.len(),
        expected.len(),
        "missing or extra physical copy in the inventory"
    );
    for (kit, label, value) in items {
        let copy = expected
            .remove(&(kit.clone(), label.clone()))
            .unwrap_or_else(|| panic!("unexpected or duplicate copy: {kit} / {label}"));
        let typed = kit_string(kits, kit, label);
        match copy {
            ExpectedCopy::Seed { slot } => {
                assert_eq!(value, &slot, "wrong seed slot under {label}");
                assert!(
                    matches!(typed.split_whitespace().count(), 12 | 24),
                    "{kit} / {label}: not a seed phrase"
                );
            }
            ExpectedCopy::Public {
                record_label,
                prefix,
            } => {
                let export = published(kit);
                let exported = export
                    .records
                    .iter()
                    .find(|r| r.label == record_label)
                    .expect("correctly labelled physical part in the recipient's public kit");
                assert!(typed.starts_with(prefix), "{kit} / {label}: {typed}");
                assert_eq!(
                    typed, exported.value,
                    "physical and exported copies differ for {kit} / {label}"
                );
            }
        }
    }
    assert!(expected.is_empty());
}

/// The exact file set of each holder folder under `layout.dir()` (the recover phase reads
/// holders.rs `check_files`): public-kit.txt and the holder's seed files, nothing else.
pub(super) fn check_holder_files(layout: Layout) {
    let dir = layout.dir();
    let root = layout == Layout::Root;
    for (who, mut want) in [
        (
            "alice",
            vec![
                "phone.txt",
                "public-kit.txt",
                if root { "root.txt" } else { "B.txt" },
            ],
        ),
        ("bob", vec!["C.txt", "public-kit.txt"]),
        ("carol", vec!["D.txt", "public-kit.txt"]),
    ] {
        let mut have: Vec<String> = std::fs::read_dir(dir.join(who))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        have.sort();
        want.sort_unstable();
        assert_eq!(have, want, "the files of {who}'s folder");
    }
}

/// PD-3 (route 2): the wallet-side files of one A or B wallet the window imported, written under
/// `out` (`issued.json`, `phone-accounts.json`, and `<who>/public-kit.txt` for alice, bob and
/// carol from `public_kit(i)`). The helper-side seed files come from the PTY driver.
#[allow(dead_code)] // used by the mr-gui same-window case only; regtest_recovery shares this module
pub(crate) fn wallet_files(m: &CreateModel, result: &std::path::Path, out: &std::path::Path) {
    let file: serde_json::Value = serde_json::from_slice(&std::fs::read(result).unwrap()).unwrap();
    assert_eq!(file["format"], "refugium-offline-result-2");
    let hb =
        mr_codec::sitting::handback::parse(file["core"]["handback"].as_str().unwrap().as_bytes())
            .expect("the delivered hand-back parses");
    std::fs::create_dir_all(out).unwrap();
    issuer_files(m, out, &hb);
    for (i, who) in ["alice", "bob", "carol"].into_iter().enumerate() {
        let folder = out.join(who);
        std::fs::create_dir_all(&folder).unwrap();
        m.public_kit(i)
            .expect("recipient's public kit")
            .save_new(&folder.join("public-kit.txt"))
            .unwrap();
    }
}

fn issuer_files(
    m: &CreateModel,
    dir: &std::path::Path,
    hb: &mr_codec::sitting::handback::HandBack,
) {
    // Keep the creator's actual issued addresses with the test funder, outside the kit.
    let src = m.finish_source().unwrap();
    let issued = big(|| {
        let keys = api::record_plates(
            src.card.clone(),
            src.keys,
            MrNetwork::Signet,
            api::PlateUse::Cut,
        )
        .unwrap();
        let req = ExportRequest {
            card: src.card,
            keys: KeyRequest {
                keys,
                ..Default::default()
            },
            height: Some(324700),
            time: Some(1790985000),
            ..Default::default()
        };
        let ds = api::export(req, MrNetwork::Signet, &mut ScriptedIo::new(""))
            .result
            .unwrap()
            .1;
        let ds: Vec<_> = ds.iter().filter(|d| !d.discovery).collect();
        assert_eq!(ds.len(), 2);
        assert!(!ds[0].change && ds[1].change);
        ds.iter()
            .map(|d| {
                mr_codec::export::addresses(&d.descriptor, [0, 1], MrNetwork::Regtest).unwrap()
            })
            .collect::<Vec<_>>()
    });
    std::fs::write(
        dir.join("issued.json"),
        serde_json::to_vec(&issued).unwrap(),
    )
    .unwrap();
    // Independent of both recovery routes. No parent or index travels with the holder.
    let keys = &hb.hot.as_ref().unwrap().keys;
    std::fs::write(
        dir.join("phone-accounts.json"),
        serde_json::to_vec(keys).unwrap(),
    )
    .unwrap();
}
