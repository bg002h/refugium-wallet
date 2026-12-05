//! The creator side of scripts/recovery-drill.sh. All entropy is public test data.
use super::*;
use mr_codec::api::{self, ExportRequest, KeyRequest, ScriptedIo};
use mr_codec::seeds::{Seed, SeedLanguage};
use refugium_view::create::menu::{path::Field, seeds::Make};
use serde_json::json;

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

pub(super) fn handoff(
    m: &CreateModel,
    layout: Layout,
    hb: &mr_codec::sitting::handback::HandBack,
    words: [&str; 3],
    root: &str,
    phone: &str,
) {
    let dir = PathBuf::from(
        std::env::var_os("RW_DRILL_DIR").expect("private scratch directory from recovery-drill.sh"),
    )
    .join(if layout == Layout::Root {
        "root"
    } else {
        "independent"
    });
    std::fs::create_dir(&dir).unwrap();
    let public = m.public_kit(0).expect("creator's public recovery kit");
    public.save_new(&dir.join("creator-kit.txt")).unwrap();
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
    let write = |name: &str, value: serde_json::Value| {
        std::fs::write(dir.join(name), serde_json::to_vec(&value).unwrap()).unwrap()
    };
    write("issued.json", json!(issued));
    // The root scenario gets no B or D child plate. Bob always keeps his own C.
    write(
        "plates.json",
        if layout == Layout::Root {
            json!({"root":root, "C":words[1]})
        } else {
            json!({"B":words[0], "C":words[1], "D":words[2]})
        },
    );
    let hot = hb.hot.as_ref().unwrap();
    write(
        "phone.json",
        json!({"plate":phone,"parent":hot.letter,"words":hot.words,"index":hot.index,"keys":hot.keys}),
    );
}
