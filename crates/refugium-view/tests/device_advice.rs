//! What the program says about wiping a signing device or loading a seed over the one it holds: the
//! device may hold the only copy of a seed, so no text says either without its condition.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;

use refugium_view::create::walk::{SeedScreen, Walk, WalkInput, WalkPath, WalkRefuge, WalkSeed};
use refugium_view::restore::device::{DeviceSetup, Fp};

/// The condition every such text names.
const BACKED_UP: &str = "its own seed is backed up";

/// The restore set's card (API spec 8.2): seat letters B and P.
const CARD: &str = "mr1ppgpq30xqqzpgyy0l27ejqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmk8ftvxvvlyll7l";

fn seed(letter: char, root: Option<u8>, device: &str) -> WalkSeed {
    WalkSeed {
        letter,
        person: "Ann".to_owned(),
        label: format!("SEED {letter}"),
        fp: "0a1b2c3d".to_owned(),
        root,
        brought: false,
        passphrase: false,
        device: device.to_owned(),
    }
}

fn walk(seeds: Vec<WalkSeed>, skip: bool, words_qr: bool) -> Walk {
    Walk::new(WalkInput {
        seeds,
        refuges: vec![WalkRefuge {
            name: "Savings".to_owned(),
            epoch: 0,
            first_address: "tb1qsavings0".to_owned(),
            seat_letters: vec!['A', 'B'],
            paths: vec![WalkPath {
                quorum: mr_codec::paths::Quorum::Sets(vec![[0u8, 1].into_iter().collect()]),
                keys: [0u8, 1].into_iter().collect(),
                locked: false,
            }],
        }],
        hot: None,
        phone_label: None,
        connected: false,
        skip,
        network: "signet".to_owned(),
        words_qr,
        unchecked_warn: false,
    })
}

/// A mistyped fingerprint after "A device that already holds my seed": the person may hold the only
/// copy of the seed, so the answer never says to wipe the device.
#[test]
fn a_mistyped_fingerprint_never_says_to_wipe_the_device() {
    let d = DeviceSetup::from_card(&[CARD.to_owned()], "signet").expect("an owner-heir card");
    assert!(matches!(d.check_fingerprint("5d388376"), Fp::Seat(1, _)));
    let Fp::NoMatch([first, second]) = d.check_fingerprint("5d388377") else {
        panic!("one wrong character matches no seat");
    };
    assert_eq!(first, "No seat of this wallet has fingerprint 5D388377.");
    assert_eq!(
        second,
        "Look at the 8 characters on the device again and compare them with what you typed. If the seed has a passphrase, type it on the device and look again. Do not wipe this device: it may hold the only copy of a seed. If it still does not match, use another device, one that is new or empty, and load your seed there."
    );
}

/// Every step that puts a seed into a device says, on that step and not behind More, which device.
#[test]
fn every_step_that_loads_a_seed_says_which_device() {
    let own = || vec![seed('A', None, "sitting"), seed('B', Some(1), "sitting")];
    let mut brought = own();
    brought[0].brought = true;
    let mut lines: Vec<(&str, String)> = Vec::new();
    for (what, w) in [
        ("words", walk(own(), false, false)),
        ("words QR", walk(own(), false, true)),
        ("backups skipped", walk(own(), true, false)),
        ("brought seed", walk(brought, false, false)),
    ] {
        for l in ['A', 'B'] {
            lines.push((what, w.seed_instruction(SeedScreen::Load(l))));
            lines.extend(w.seed_more(SeedScreen::Load(l)).map(|t| (what, t)));
        }
        lines.push((what, w.devices_more()));
        lines.push((what, w.reg_refused_text('A', 0)));
    }
    let mut brought = own();
    brought[0].brought = true;
    let mut w = walk(brought, false, false);
    lines.push((
        "another address, brought seed",
        w.answer_addr('A', 0, false).expect("the line"),
    ));
    let d = DeviceSetup::from_card(&[CARD.to_owned()], "signet").expect("an owner-heir card");
    lines.push(("regrown, restored", d.w1g_more()));
    lines.push((
        "regrown, restored",
        refugium_view::restore::device::W1G_LINE.to_owned(),
    ));
    lines.push((
        "the kit page",
        refugium_words::kits_page::TO_SPEND.to_owned(),
    ));
    lines.push((
        "the kit page without notes",
        refugium_words::kits_page::TO_SPEND_BARE.to_owned(),
    ));
    for (what, line) in &lines {
        // The Load step's older sentence says it as "one whose own seed is backed up".
        assert!(line.contains("own seed is backed up"), "{what}: {line}");
    }
    let page = refugium_view::restore::device::W1S_LINE;
    assert!(
        page.starts_with("Use a new or empty device. Loading a seed replaces the one the device holds now, and money of that seed is lost if its words are written down nowhere else."),
        "{page}"
    );
}

/// The sources' own texts, read whole: a new text that says "wipe" of a device fails here.
#[test]
fn no_text_says_to_wipe_a_device_without_its_condition() {
    fn scan(dir: &Path, found: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                scan(&p, found);
                continue;
            }
            if !matches!(p.extension().and_then(|x| x.to_str()), Some("rs" | "slint")) {
                continue;
            }
            for (i, line) in std::fs::read_to_string(&p).unwrap().lines().enumerate() {
                let said = line.contains('"') && !line.trim_start().starts_with("//");
                let wipes = line
                    .split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_'))
                    .any(|w| w.eq_ignore_ascii_case("wipe"));
                if said && wipes {
                    found.push(format!("{}:{}: {}", p.display(), i + 1, line.trim()));
                }
            }
        }
    }
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found = Vec::new();
    for c in [
        "refugium-words/src",
        "refugium-view/src",
        "mr-gui/src",
        "mr-gui-ui/ui",
    ] {
        scan(&crates.join(c), &mut found);
    }
    // Not of a signing device: the SeedHammer's payload, a sitting's sticks, freed memory.
    let other = [
        "wipe payload",
        "wipe rule",
        "wipe them in a sitting",
        "wipe the region",
        "cannot see the wipe",
    ];
    found.retain(|l| !other.iter().any(|o| l.contains(o)));
    assert!(found.len() >= 4, "the scan reads the texts: {found:#?}");
    for l in &found {
        assert!(
            l.contains(BACKED_UP) || l.contains("Do not wipe this device: it may hold the only"),
            "{l}"
        );
    }
}
