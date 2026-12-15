//! MOH (design/SPEC_minimal_owner_heir.md): the Open walk's W1 to W4 lines. Test names are the
//! TRACE names of design/PLAN_minimal_owner_heir.md.

use refugium_view::create::walk::{SeedScreen, Walk, WalkInput, WalkPath, WalkRefuge, WalkSeed};

fn seed(letter: char, person: &str, root: Option<u8>, device: &str) -> WalkSeed {
    WalkSeed {
        letter,
        person: person.to_owned(),
        label: format!("SEED {letter}"),
        fp: "0a1b2c3d".to_owned(),
        root,
        brought: false,
        passphrase: false,
        device: device.to_owned(),
    }
}

fn input(seeds: Vec<WalkSeed>, words_qr: bool) -> WalkInput {
    let keys = [0u8, 1, 2].into_iter().collect();
    WalkInput {
        seeds,
        refuges: vec![WalkRefuge {
            name: "Savings".to_owned(),
            epoch: 0,
            first_address: "tb1qsavings0".to_owned(),
            seat_letters: vec!['A', 'B', 'C'],
            paths: vec![WalkPath {
                quorum: mr_codec::paths::Quorum::Sets(vec![[0u8, 1].into_iter().collect()]),
                keys,
                locked: false,
            }],
        }],
        hot: None,
        phone_label: None,
        connected: false,
        skip: false,
        network: "signet".to_owned(),
        words_qr,
        unchecked_warn: false,
    }
}

/// The owner-heir seeds: A is root 1's own seed made in the sitting (no backup page of its
/// own here), B and C grow from root 1 with the given `device` values.
fn owner_heir(b: &str, c: &str, words_qr: bool) -> Walk {
    Walk::new(input(
        vec![
            seed('A', "Ann", None, "sitting"),
            seed('B', "Ann", Some(1), b),
            seed('C', "Ben", Some(1), c),
        ],
        words_qr,
    ))
}

/// R-8 (A9 and W1): seed C's W1 line names its backup page, not `mr-sitting child`; with
/// `words_qr` false it types the words, with it true it scans the CompactSeedQR.
#[test]
fn moh_w1_grown_seed_with_own_page_loads_from_page() {
    let w = owner_heir("sitting", "later", false);
    let l = w.seed_instruction(SeedScreen::Load('C'));
    assert_eq!(
        l,
        "Type the 24 words from seed C's backup page into the signing device."
    );
    assert!(!l.contains("mr-sitting child"));
    assert_eq!(w.seed_command(SeedScreen::Load('C')), None, "no command");
    let w = owner_heir("sitting", "later", true);
    assert_eq!(
        w.seed_instruction(SeedScreen::Load('C')),
        "Scan the CompactSeedQR on seed C's backup page with the signing device, or type its 24 words."
    );
    // The line follows the accepted approval's switch kept in the input, through its bytes.
    let again = WalkInput::from_bytes(&w_input(&w).to_bytes()).unwrap();
    assert!(again.words_qr);
    assert_eq!(again.seeds[2].device, "later");
    // A seed with no page of its own is not told to read one.
    let w = owner_heir("sitting", "later", true);
    assert!(
        w.seed_instruction(SeedScreen::Load('B'))
            .starts_with("On the offline computer, regrow seed B")
    );
    // Seed B loaded later at the sitting's `l` has a page of its own.
    let w = owner_heir("later", "later", false);
    assert_eq!(
        w.seed_instruction(SeedScreen::Load('B')),
        "Type the 24 words from seed B's backup page into the signing device."
    );
}

fn w_input(w: &Walk) -> WalkInput {
    w.input().clone()
}

/// R-19 (W1, create): seed B grown: W1's regrow line and the command with its letter.
#[test]
fn moh_w1_grown_owner_seed_create_walk() {
    let w = owner_heir("sitting", "later", false);
    assert_eq!(
        w.seed_instruction(SeedScreen::Load('B')),
        "On the offline computer, regrow seed B from root 1's backup with this command."
    );
    assert_eq!(
        w.seed_command(SeedScreen::Load('B')).as_deref(),
        Some("mr-sitting child --network signet --letters B")
    );
    // The letter is the seed's, not its row's.
    let w2 = Walk::new(input(
        vec![
            seed('A', "Ann", None, "sitting"),
            seed('D', "Ann", Some(1), "sitting"),
        ],
        false,
    ));
    assert_eq!(
        w2.seed_command(SeedScreen::Load('D')).as_deref(),
        Some("mr-sitting child --network signet --letters D")
    );
    // The old Load text stays behind More; W3 has none.
    assert!(
        w.seed_more(SeedScreen::Load('B'))
            .unwrap()
            .contains("Seed B grows from root 1")
    );
    assert_eq!(w.seed_more(SeedScreen::Reg('B', 0)), None);
    assert_eq!(
        w.seed_instruction(SeedScreen::Reg('B', 0)),
        "Register Savings on the device: open its registration file or QR code, and accept it."
    );
}

/// R-25 (W2): the two mismatch lines with the seed's letter, by the passphrase state.
#[test]
fn moh_w2_mismatch_line_names_seed_and_passphrase() {
    let mut off = owner_heir("sitting", "later", false);
    assert_eq!(
        off.answer_fp('C', false).as_deref(),
        Some("The device holds another seed or passphrase. Wipe it and load seed C again.")
    );
    let mut seeds = vec![
        seed('A', "Ann", None, "sitting"),
        seed('B', "Ann", Some(1), "sitting"),
        seed('C', "Ben", Some(1), "later"),
    ];
    seeds[2].passphrase = true;
    let mut on = Walk::new(input(seeds, false));
    assert_eq!(
        on.answer_fp('C', false).as_deref(),
        Some(
            "The device holds another seed or passphrase. Type seed C's passphrase on it, or wipe it and load again."
        )
    );
    // Another seed's switch does not show on this seed's line.
    assert_eq!(
        on.answer_fp('B', false).as_deref(),
        Some("The device holds another seed or passphrase. Wipe it and load seed B again.")
    );
}

/// W1 (review rw#326 s1 I3): a brought seed (the holder's own seed, typed in at the sitting) keeps
/// today's W1 text: it has no backup page from the sitting and may be 12 words or an ms1 string.
/// A seed made in the sitting with its own page still gets the page line.
#[test]
fn moh_w1_brought_seed_keeps_todays_text() {
    let mut brought = seed('B', "Ann", None, "sitting");
    brought.brought = true;
    let w = Walk::new(input(
        vec![
            seed('A', "Ann", None, "sitting"),
            brought,
            seed('C', "Ben", Some(1), "later"),
        ],
        false,
    ));
    let line = w.seed_instruction(SeedScreen::Load('B'));
    assert_eq!(line, w.seed_text(SeedScreen::Load('B')), "today's W1 text");
    assert!(
        !line.contains("24 words from seed B's backup page"),
        "{line}"
    );
    assert_eq!(
        w.seed_more(SeedScreen::Load('B')),
        None,
        "nothing behind More"
    );
    assert_eq!(
        w.seed_instruction(SeedScreen::Load('A')),
        "Type the 24 words from seed A's backup page into the signing device.",
        "a seed made in the sitting keeps the page line"
    );
}
