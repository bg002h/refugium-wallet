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
        let condition = line.find(BACKED_UP);
        assert!(condition.is_some(), "{what}: {line}");
        // A person who acts on each sentence as it is read has the condition before the load.
        let loads = ["Load seed", "load each seed", "<first>"];
        let load = loads.iter().filter_map(|l| line.find(l)).min();
        assert!(load.is_none_or(|at| condition < Some(at)), "{what}: {line}");
    }
    let page = refugium_view::restore::device::W1S_LINE;
    assert!(
        page.starts_with("Use a new or empty device. Loading a seed replaces the one the device holds now, and money of that seed is lost if its words are written down nowhere else."),
        "{page}"
    );
}

/// Every source line of the program that holds a text and that `says` it, with its place.
fn texts_that(says: fn(&str) -> bool) -> Vec<String> {
    fn scan(dir: &Path, says: fn(&str) -> bool, found: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                scan(&p, says, found);
                continue;
            }
            if !matches!(p.extension().and_then(|x| x.to_str()), Some("rs" | "slint")) {
                continue;
            }
            for (i, line) in std::fs::read_to_string(&p).unwrap().lines().enumerate() {
                let text = line.contains('"') && !line.trim_start().starts_with("//");
                if text && says(line) {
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
        scan(&crates.join(c), says, &mut found);
    }
    found
}

/// A device that holds ROOT 1 may hold another seed too, or the only copy of ROOT 1: what must be
/// written down stands before the wiping.
#[test]
fn a_device_with_root_1_is_wiped_only_after_every_seed_is_written_down() {
    assert_eq!(
        refugium_words::restore::W1S_MORE,
        "A page titled ROOT 1 never goes on a signing device. If you loaded it, do not wipe the device yet: first make sure that every seed on it, and the words of ROOT 1, are written down elsewhere. Only then wipe it."
    );
}

/// A matched fingerprint is said as what it is, and the advice after it stays.
#[test]
fn a_matched_fingerprint_does_not_say_that_the_seed_is_right() {
    use refugium_words::{create, restore};
    let differs = "This device's address for Savings differs, so it does not count toward spending. Its fingerprint matched. On the device, pick the registration of Savings made just now (not an older one, and on signet), show its first address again and compare; if it still differs, register again. Send nothing to Savings until this device shows the same address.";
    assert_eq!(
        create::this_devices_address_for_differs_so("Savings", "signet"),
        differs
    );
    assert_eq!(
        restore::this_devices_address_for_differs_so_2("Savings", "signet"),
        differs
    );
    let refused = " This device's fingerprint matched. If it says the policy is too large or not supported, this device type cannot hold Savings: register Savings on another type of device.";
    assert_eq!(
        create::this_devices_fingerprint_matched_so_its("Savings"),
        refused
    );
    assert_eq!(
        restore::this_devices_fingerprint_matched_so_its_2("Refused.", "Savings"),
        format!("Refused.{refused}")
    );
    assert_eq!(
        texts_that(|l| l.contains("seed is right")),
        Vec::<String>::new()
    );
}

/// The words that tell to empty a device.
const EMPTY_IT: [&str; 3] = ["wipe", "reset", "erase"];

/// Whether the text has one of [`EMPTY_IT`] as a word, alone or behind a hyphen ("factory-reset").
fn says_to_empty(text: &str) -> bool {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .any(|w| EMPTY_IT.iter().any(|x| w.eq_ignore_ascii_case(x)))
}

/// The condition, or a "do not", stands before every word of [`EMPTY_IT`]: a person who acts on
/// each sentence as it is read has lost nothing yet.
fn condition_comes_first(text: &str) -> bool {
    let l = text.to_lowercase();
    EMPTY_IT
        .iter()
        .flat_map(|x| l.match_indices(x))
        .all(|(at, _)| {
            let before = &l[..at];
            before.ends_with("do not ")
                || before.contains(BACKED_UP)
                || before.contains("are written down elsewhere")
        })
}

#[test]
fn the_order_of_a_text_about_wiping_is_judged() {
    for good in [
        "Do not wipe this one unless its own seed is backed up.",
        "Make sure its own seed is backed up, only then wipe it.",
        "Do not wipe the device yet: first make sure that every seed on it is, and the words are written down elsewhere. Only then wipe it.",
    ] {
        assert!(condition_comes_first(good), "{good}");
    }
    for bad in [
        "Wipe it and load again.",
        "Wipe the device now. If it also holds another seed, do not wipe it unless its own seed is backed up.",
        "Wipe it, but not unless its own seed is backed up.",
        "Reset it, but not unless its own seed is backed up.",
        "Do a factory-reset of it, but not unless its own seed is backed up.",
    ] {
        assert!(says_to_empty(bad) && !condition_comes_first(bad), "{bad}");
    }
}

/// The sources' own texts, read whole: a new text that says to wipe, reset or erase a device
/// fails here.
#[test]
fn no_text_says_to_wipe_a_device_without_its_condition() {
    let mut found = texts_that(says_to_empty);
    // Not of a signing device: a call in the code, the SeedHammer's payload, a sitting's sticks,
    // freed memory.
    let other = [
        "KitReadbackBridge.reset()",
        "mr-sitting erase-sealed",
        "mr-sitting kit-wipe",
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
            l.contains(BACKED_UP)
                || l.contains("Do not wipe this device: it may hold the only")
                || l.contains("are written down elsewhere. Only then wipe it."),
            "{l}"
        );
        assert!(condition_comes_first(l), "the condition comes late: {l}");
    }
}
