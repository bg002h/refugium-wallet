//! The creator side of scripts/recovery-drill.sh. All entropy is public test data.
use super::*;
use mr_codec::api::{self, ExportRequest, KeyRequest, ScriptedIo};
use mr_codec::seeds::{Seed, SeedLanguage};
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

/// Deterministic, distinct practice rolls for B and D in the independent sitting.
pub(super) fn drawn(letter: u8) -> (String, Seed) {
    use sha2::{Digest, Sha256};
    let mut entropy: [u8; 32] =
        Sha256::digest(format!("public recovery drill seat {letter}")).into();
    entropy[0] = (entropy[0] & 15) | letter << 4;
    let rolls = (4..256)
        .map(|i| {
            if entropy[i / 8] & (128 >> (i % 8)) == 0 {
                'T'
            } else {
                'H'
            }
        })
        .collect();
    (
        rolls,
        Seed::from_entropy(SeedLanguage::English, &entropy, "").unwrap(),
    )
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
        title: String,
        filename: String,
    },
    Public {
        record_label: String,
        prefix: &'static str,
    },
}

pub(super) fn copy_and_check(
    m: &CreateModel,
    layout: Layout,
    sitting: &mut Sitting,
    items: &[(String, String, String)],
    words: &BTreeMap<String, String>,
    hot_title: &str,
) {
    let dir = layout.dir();
    std::fs::create_dir(&dir).unwrap();
    let mut expected = BTreeMap::new();
    let mut public = BTreeMap::new();
    // This independent distribution contract comes from the three fixture roles.
    // No expected recipient, seed or seat is inferred from the produced inventory.
    for (i, (owner, letter)) in [("Alice", 'B'), ("Bob", 'C'), ("Carol", 'D')]
        .into_iter()
        .enumerate()
    {
        let kit = format!("{owner}'s kit");
        let folder = dir.join(owner.to_ascii_lowercase());
        std::fs::create_dir(&folder).unwrap();
        let export = m.public_kit(i).expect("recipient's public kit");
        assert_eq!(export.title, kit);
        export.save_new(&folder.join("public-kit.txt")).unwrap();
        public.insert(kit.clone(), (folder, export));
        let (label, slot, title, filename) = if i == 0 && layout == Layout::Root {
            (
                format!("Root 1 plate, {kit}"),
                "root 1".into(),
                "KEEP; DO NOT LOAD".into(),
                "root.txt".into(),
            )
        } else {
            (
                format!("Seed {letter} plate, {kit}"),
                format!("seed {letter}"),
                format!("SEED {letter}"),
                format!("{letter}.txt"),
            )
        };
        expected.insert(
            (kit.clone(), label),
            ExpectedCopy::Seed {
                slot,
                title,
                filename,
            },
        );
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
    let hot = hot_title.strip_prefix("HOT SEED ").unwrap();
    expected.insert(
        (
            "Alice's kit".into(),
            format!("Phone wallet seed plate ({hot_title})"),
        ),
        ExpectedCopy::Seed {
            slot: format!("hot {hot}"),
            title: hot_title.into(),
            filename: "phone.txt".into(),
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
        let (folder, export) = &public[kit];
        let prompt = format!("{kit} · {label} · paper: ");
        sitting.wait_for(&format!("{prompt}Press Q"));
        let transcribed = match copy {
            ExpectedCopy::Seed {
                slot,
                title,
                filename,
            } => {
                assert_eq!(value, &slot, "wrong seed slot under {label}");
                let copy = &words[&title];
                std::fs::write(folder.join(filename), copy).unwrap();
                copy.clone()
            }
            ExpectedCopy::Public {
                record_label,
                prefix,
            } => {
                sitting.send("q");
                let record = sitting.displayed_record(&format!("{prompt}{prefix}"));
                let exported = export
                    .records
                    .iter()
                    .find(|r| r.label == record_label)
                    .expect("correctly labelled physical part in the recipient's public kit");
                assert_eq!(
                    record, exported.value,
                    "physical and exported copies differ for {kit} / {label}"
                );
                sitting.send(""); // dismiss the displayed record, return to its check prompt
                record
            }
        };
        sitting.send("");
        sitting.send(&transcribed);
    }
    assert!(expected.is_empty());
}

pub(super) fn issuer_receipts(
    m: &CreateModel,
    layout: Layout,
    hb: &mr_codec::sitting::handback::HandBack,
) {
    issuer_files(m, &layout.dir(), hb);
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
        let keys = api::record_plates(src.card.clone(), src.keys, MrNetwork::Signet).unwrap();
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
