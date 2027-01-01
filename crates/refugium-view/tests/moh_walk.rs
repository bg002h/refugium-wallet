//! MOH (design/SPEC_minimal_owner_heir.md): the Open walk's W1 to W4 lines. Test names are the
//! TRACE names of design/PLAN_minimal_owner_heir.md.
#![allow(clippy::unwrap_used, clippy::expect_used)]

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
        "Use a new or empty device, and no other unless its own seed is backed up. Type the 24 words from seed C's backup page into the signing device."
    );
    assert!(!l.contains("mr-sitting child"));
    assert_eq!(w.seed_command(SeedScreen::Load('C')), None, "no command");
    let w = owner_heir("sitting", "later", true);
    assert_eq!(
        w.seed_instruction(SeedScreen::Load('C')),
        "Use a new or empty device, and no other unless its own seed is backed up. Scan the CompactSeedQR on seed C's backup page with the signing device, or type its 24 words."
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
        "Use a new or empty device, and no other unless its own seed is backed up. Type the 24 words from seed B's backup page into the signing device. Use another device than the one for seed A: two keys on one device protect no more than one."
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
        "On the offline computer, regrow seed B from root 1's backup with this command. Load it on a new or empty device, and on no other unless its own seed is backed up. Use another device than the one for seed A: two keys on one device protect no more than one."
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
        Some(
            "The device holds another seed or passphrase. Load seed C on a new or empty device. Do not wipe this one unless its own seed is backed up."
        )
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
            "The device holds another seed or passphrase. If seed C has a passphrase, type it on the device and look again. If not, load seed C on a new or empty device. Do not wipe this one unless its own seed is backed up."
        )
    );
    // Another seed's switch does not show on this seed's line.
    assert_eq!(
        on.answer_fp('B', false).as_deref(),
        Some(
            "The device holds another seed or passphrase. Load seed B on a new or empty device. Do not wipe this one unless its own seed is backed up."
        )
    );
}

// ---- W15: R5 on a restored wallet (spec 5.3) ---------------------------------------------

use refugium_view::restore::device::{DeviceSetup, Fp, Spends};

/// The restore set's card (API spec 8.2): an owner-heir template, seat @0 (letter B, fingerprint
/// 9a6a2580) spends any time and seat @1 (letter P, fingerprint 5d388376) after block 1,260,000.
const RCARD: &str = "mr1ppgpq30xqqzpgyy0l27ejqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmk8ftvxvvlyll7l";

fn restored() -> DeviceSetup {
    DeviceSetup::from_card(&[RCARD.to_owned()], "signet").expect("an owner-heir card")
}

/// R-14 (W2r): the 8 characters typed match a seat's fingerprint from the card and lead to W3
/// for that seat; root 1's fingerprint matches no seat; there are no seat buttons.
#[test]
fn moh_r5_w2r_matches_fingerprint_to_seat() {
    let d = restored();
    assert_eq!(d.seats().len(), 2);
    assert_eq!(d.seats()[0].fp, "9a6a2580");
    assert_eq!(d.seats()[1].fp, "5d388376");
    assert_eq!(d.seats()[0].spends, Spends::Any);
    assert_eq!(d.seats()[1].spends, Spends::After(1_260_000));
    assert_eq!(
        d.check_fingerprint("9a6a2580"),
        Fp::Seat(0, "This device spends any time.".to_owned())
    );
    assert_eq!(
        d.check_fingerprint("5d388376"),
        Fp::Seat(1, "This device spends after block 1,260,000.".to_owned())
    );
    // Root 1's fingerprint is no seat's: both no-match lines.
    assert_eq!(
        d.check_fingerprint("0a1b2c3d"),
        Fp::NoMatch([
            "No seat of this wallet has fingerprint 0A1B2C3D.".to_owned(),
            "Look at the 8 characters on the device again and compare them with what you typed. If the seed has a passphrase, type it on the device and look again. Do not wipe this device: it may hold the only copy of a seed. If it still does not match, use another device, one that is new or empty, and load your seed there."
                .to_owned()
        ])
    );
    // W2r offers Check and Back only: no seat buttons, no catch-all.
    assert_eq!(
        refugium_view::restore::device::W2R_BUTTONS,
        ["Check", "Back"]
    );
}

/// R-15 (W1g): each W1g command's `--letters` is the letter the card's seat map gives that seat,
/// the same letter the sitting gave (create's own W1 command for that seed).
#[test]
fn moh_r5_w1g_letter_equals_sitting_letter() {
    let d = restored();
    let rows = d.w1g_rows();
    assert_eq!(rows.len(), 2);
    // Create's Walk, for a card whose seat map is B then P.
    let keys = [0u8, 1].into_iter().collect();
    let create = Walk::new(WalkInput {
        seeds: vec![
            seed('B', "Ann", Some(1), "sitting"),
            seed('P', "Ben", Some(1), "sitting"),
        ],
        refuges: vec![WalkRefuge {
            name: "Owner and Heir".to_owned(),
            epoch: 0,
            first_address: String::new(),
            seat_letters: vec!['B', 'P'],
            paths: vec![WalkPath {
                quorum: mr_codec::paths::Quorum::Sets(vec![[0u8].into_iter().collect()]),
                keys,
                locked: false,
            }],
        }],
        hot: None,
        phone_label: None,
        connected: false,
        skip: false,
        network: "signet".to_owned(),
        words_qr: false,
        unchecked_warn: false,
    });
    for r in &rows {
        assert_eq!(
            create.seed_command(SeedScreen::Load(r.letter)).as_deref(),
            Some(r.command.as_str()),
            "the restored command is the sitting's for letter {}",
            r.letter
        );
    }
    // The letters come from the seat map (B and P), not from the row order (A and B).
    assert_eq!(rows[0].letter, 'B');
    assert_eq!(rows[1].letter, 'P');
    assert_eq!(rows[0].spends, "Spends any time");
    assert_eq!(rows[1].spends, "Spends after block 1,260,000");
}

/// R-55 (RW-10): no rw holder-visible text holds "KEEP; DO NOT LOAD"; W1r, W1g and E15's texts
/// name "ROOT 1" and "SEED <L>".
#[test]
fn moh_texts_name_root_1_and_seed_pages() {
    fn scan(dir: &std::path::Path, hits: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                scan(&p, hits);
            } else if matches!(p.extension().and_then(|x| x.to_str()), Some("rs" | "slint"))
                && std::fs::read_to_string(&p)
                    .unwrap()
                    .contains("KEEP; DO NOT LOAD")
            {
                hits.push(p.display().to_string());
            }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut hits = Vec::new();
    for c in [
        "refugium-view/src",
        "refugium-words/src",
        "refugium-bridge/src",
        "mr-gui/src",
        "mr-gui-ui/ui",
    ] {
        scan(&root.join(c), &mut hits);
    }
    assert!(hits.is_empty(), "the old plate title stands in {hits:?}");
    let d = restored();
    let (q, answers) = d.w1r();
    assert!(
        answers[0].contains("SEED B") && answers[0].contains("SEED P"),
        "{answers:?}"
    );
    assert!(answers[2].contains("ROOT 1"), "{answers:?} {q}");
    assert!(refugium_view::restore::device::W1G_LINE.contains("ROOT 1"));
    assert!(
        refugium_view::create::texts::W2_R_02.contains("ROOT 1: OFFLINE COMPUTER ONLY"),
        "E15's root 1 line names the new title"
    );
}

/// R-59 (RW-17): the typed fingerprint, upper case with a space, matches; "deadbeef" shows both
/// no-match lines; "7c1e2a9" and "7c1e2a9g" show the format line.
#[test]
fn moh_w2r_typed_fingerprint() {
    let d = restored();
    assert_eq!(
        d.check_fingerprint("9A6A 2580"),
        Fp::Seat(0, "This device spends any time.".to_owned())
    );
    assert_eq!(
        d.check_fingerprint(" 5D38 8376 "),
        d.check_fingerprint("5d388376")
    );
    assert!(
        matches!(d.check_fingerprint("5d388376"), Fp::Seat(1, ref l) if l.contains("1,260,000"))
    );
    let line = "Type the 8 characters, 0 to 9 and A to F, that the device shows.";
    for bad in ["7c1e2a9", "7c1e2a9g", "", "9a6a25800", "9a6a 258"] {
        assert_eq!(
            d.check_fingerprint(bad),
            Fp::Format(line.to_owned()),
            "{bad:?}"
        );
    }
    assert!(
        matches!(d.check_fingerprint("deadbeef"), Fp::NoMatch(ref l) if l[0].ends_with("DEADBEEF."))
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
    assert_eq!(
        line,
        w.seed_text(SeedScreen::Load('B'))
            + " Use another device than the one for seed A: two keys on one device protect no more than one.",
        "today's W1 text plus the other device"
    );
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
        "Use a new or empty device, and no other unless its own seed is backed up. Type the 24 words from seed A's backup page into the signing device. Use another device than the one for seed B: two keys on one device protect no more than one.",
        "a seed made in the sitting keeps the page line"
    );
}

/// R-68 (W-UNIX-1 sweep, rewalk 1): the refusal for a bad chain reference and the "first deadline
/// is too close" line name a date, never a Unix time (Brian's standing rule, 2026-12-13).
#[test]
fn moh_w_unix_1_sweep_texts_show_dates() {
    use refugium_node::node::Tip;
    use refugium_view::create::sitting::ChainRef;
    use refugium_view::create::texts::FIRST_ADDRESS_TOO_CLOSE;
    let mut m = refugium_view::create::CreateModel::new();
    let err = m
        .preview_offline_chain(&ChainRef {
            tip: Tip {
                blocks: 1,
                mediantime: 0,
            },
            node: None,
            typing_confirmed: false,
        })
        .unwrap_err();
    assert!(!err.to_lowercase().contains("unix"), "{err}");
    assert!(err.contains("date"), "{err}");
    assert!(
        !FIRST_ADDRESS_TOO_CLOSE.contains("<T>"),
        "a raw time is filled in"
    );
    assert!(FIRST_ADDRESS_TOO_CLOSE.contains("<date>"));
    assert!(!FIRST_ADDRESS_TOO_CLOSE.contains("median time"));
}

/// R-75 (W-DASH-1, rewalk 1 fold, review walkfix1 s1 I1 and s2 I1): the wallet Create's finish
/// holds is an owner-heir wallet too (its dashboard has no view switcher); a restored one and a
/// held one answer alike, and a held card of another shape is not one.
#[test]
fn moh_w_dash_1_held_owner_heir_wallet_is_owner_heir() {
    use refugium_node::node::Network;
    use refugium_view::restore::{HeldInputs, RestoreModel};
    let _ = Network::signet().bind_session();
    let held = |card: &str| {
        let mut m = RestoreModel::new();
        m.hold(HeldInputs {
            card: vec![card.to_owned()],
            digest: String::new(),
            plates: vec![],
            seat_checks: vec![],
            born: None,
        });
        assert!(m.held());
        m
    };
    assert!(held(RCARD).is_owner_heir(), "a held owner-heir wallet");
    let mut restored = RestoreModel::new();
    let _ = restored.edit_card(RCARD);
    assert!(!restored.held() && restored.is_owner_heir());
    assert!(
        held(RCARD).device_setup().is_none(),
        "a held wallet has no device setup (its own held() exclusion stays)"
    );
}

#[test]
fn skp_walk_other_device() {
    for (grown, brought, qr, skip) in [
        (false, false, false, false),
        (true, false, false, false),
        (false, true, false, false),
        (false, false, true, false),
        (false, false, false, true),
    ] {
        let mut c = seed('C', "Brian", grown.then_some(1), "sitting");
        c.brought = brought;
        let mut i = input(vec![c, seed('B', "Brian", None, "sitting")], qr);
        i.skip = skip;
        let r = &mut i.refuges[0];
        r.seat_letters = vec!['B', 'C'];
        r.paths[0].keys = [0, 1].into();
        let w = Walk::new(i);
        for (l, other) in [('B', 'C'), ('C', 'B')] {
            let screen = SeedScreen::Load(l);
            let suffix = format!(
                " Use another device than the one for seed {other}: two keys on one device protect no more than one."
            );
            let line = w.seed_instruction(screen);
            assert!(line.ends_with(&suffix), "{line}");
            assert!(!w.seed_text(screen).contains(&suffix));
            assert!(!w.seed_more(screen).is_some_and(|s| s.contains(&suffix)));
        }
    }
    let mut i = input(
        vec![
            seed('C', "Anna", None, ""),
            seed('B', "Anna", None, ""),
            seed('A', "Anna", None, ""),
        ],
        false,
    );
    let mut heir = i.refuges[0].paths[0].clone();
    heir.keys = [2].into();
    heir.quorum = mr_codec::paths::Quorum::Sets(vec![[2].into()]);
    i.refuges[0].paths[0].keys = [0, 1].into();
    i.refuges[0].paths.push(heir);
    let w = Walk::new(i.clone());
    assert!(
        !w.seed_instruction(SeedScreen::Load('C'))
            .contains("Use another device")
    );
    i.refuges[0].paths[0].keys.insert(2);
    let line = Walk::new(i).seed_instruction(SeedScreen::Load('A'));
    assert!(line.ends_with(" Use another device than the ones for seeds B and C: two keys on one device protect no more than one."),"{line}");
}
