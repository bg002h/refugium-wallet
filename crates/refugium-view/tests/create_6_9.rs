//! Create steps 6 to 9 (the Create 6-9 spec and plan): the model rows.
//! Each test function carries its TRACE or plan row name. Fixtures are in `support/c69.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/c69.rs"]
mod c69;
#[allow(dead_code)]
#[path = "support/menu_records.rs"]
mod menu_records;
#[path = "support/port_compat.rs"]
mod port_compat;
#[allow(dead_code)]
mod support;

use c69::{bmo_minted, preset_minted};
use refugium_view::create::walk::{
    CountRecord, DeviceRecord, RcvCondition, Screen, SeedScreen, Walk, WalkInput, WalkPath,
    WalkRecord, WalkRefuge, WalkSeed,
};

// ---- phase A ------------------------------------------------------------------

// ---- phase B: seams and helpers -------------------------------------------------

// ---- phase B rows: step 6 ----------------------------------------------------------

// ---- phase B rows: step 7 ----------------------------------------------------------

// ---- phase C rows: step 8 Register signers -------------------------------------------

// ---- phase D rows: step 9 First address ------------------------------------------------

// ---- rw#170 s1 I-1/I-2 rows: the chained "done" rule (architect-rw170-done-rule R-1 to R-4) ----

// ---- fold rw181: the waiting line names only buttons that are on the page --------------------

// ---- rw#241 review fold (s2 I6): rw#240's step-9 checks on a combined preset set ---------------

// ---- rw#241 s1 I1 ruling (architect-rw241-i1-1204, option B): one checked wallet per card ------

// restored imports (RW-1 port)

// ---- restored from 12e93ea5 (RW-1 port) ----

// ---- phase A ------------------------------------------------------------------

// ---- phase B rows: step 6 ----------------------------------------------------------

// ---- phase B rows: step 7 ----------------------------------------------------------

// ---- rw#170 s1 I-1/I-2 rows: the chained "done" rule (architect-rw170-done-rule R-1 to R-4) ----

// ---- rw#241 review fold (s2 I6): rw#240's step-9 checks on a combined preset set ---------------

// ---- rw#241 s1 I1 ruling (architect-rw241-i1-1204, option B): one checked wallet per card ------

// ---- RW-2 group C: the Open walk (spec 3.3.2 to 3.3.7, counting rule 3.3.4) -----------

fn wseed(letter: char, person: &str) -> WalkSeed {
    WalkSeed {
        letter,
        person: person.to_owned(),
        label: format!("SEED {letter}"),
        fp: "0a1b2c3d".to_owned(),
        root: None,
        brought: false,
        passphrase: false,
        device: String::new(),
    }
}

fn wsets(v: &[&[u8]]) -> mr_codec::paths::Quorum {
    mr_codec::paths::Quorum::Sets(v.iter().map(|s| s.iter().copied().collect()).collect())
}

fn wpath(v: &[&[u8]], locked: bool) -> WalkPath {
    WalkPath {
        quorum: wsets(v),
        keys: v.iter().flat_map(|s| s.iter().copied()).collect(),
        locked,
    }
}

fn wrefuge(name: &str, letters: &str, paths: Vec<WalkPath>) -> WalkRefuge {
    WalkRefuge {
        name: name.to_owned(),
        epoch: 0,
        first_address: format!("tb1q{}0", name.to_lowercase()),
        seat_letters: letters.chars().collect(),
        paths,
    }
}

fn winput(seeds: Vec<WalkSeed>, refuges: Vec<WalkRefuge>) -> WalkInput {
    WalkInput {
        seeds,
        refuges,
        hot: None,
        phone_label: None,
        connected: false,
        skip: false,
        network: "signet".to_owned(),
        words_qr: false,
        unchecked_warn: false,
    }
}

fn abc() -> Vec<WalkSeed> {
    vec![wseed('A', "Ann"), wseed('B', "Bo"), wseed('C', "Cy")]
}

/// Answers OP-FP and OP-ADDR "matches" for seed `l` at refuge `k`.
fn wcount(w: &mut Walk, l: char, k: usize) {
    assert!(w.answer_fp(l, true).is_none());
    assert!(w.answer_addr(l, k, true).is_some());
}

#[test]
fn rv_locked_heir_alone_lifts_owner_heir() {
    let r = wrefuge(
        "Family",
        "AB",
        vec![wpath(&[&[0]], false), wpath(&[&[1]], true)],
    );
    let mut w = Walk::new(winput(abc(), vec![r]));
    assert!(!w.limit_lifted(0));
    wcount(&mut w, 'B', 0);
    assert!(
        w.limit_lifted(0),
        "the heir's locked path counts alone (D20, DS-11)"
    );
}

#[test]
fn rv_fp_mismatch_not_counted() {
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let mut w = Walk::new(winput(abc(), vec![r]));
    assert_eq!(
        w.answer_fp('A', false).as_deref(),
        Some(
            "The device holds another seed or passphrase. Load seed A on a new or empty device. Do not wipe this one unless its own seed is backed up."
        )
    );
    assert!(w.answer_addr('A', 0, true).is_none());
    assert!(!w.is_counted('A', 0));
    assert!(!w.limit_lifted(0), "the address match alone counts nothing");
}

#[test]
fn rv_open_address_differs_not_counted() {
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let mut w = Walk::new(winput(abc(), vec![r]));
    w.answer_fp('A', true);
    assert_eq!(
        w.answer_addr('A', 0, false).as_deref(),
        Some(
            "This device's address for Savings differs, so it does not count toward spending. Its fingerprint matched. On the device, pick the registration of Savings made just now (not an older one, and on signet), show its first address again and compare; if it still differs, register again. Send nothing to Savings until this device shows the same address."
        )
    );
    assert!(
        !w.is_counted('A', 0),
        "\"No, it is different\" counts nothing"
    );
    assert!(!w.limit_lifted(0));
    // A brought seed adds its sentence.
    let mut seeds = abc();
    seeds[0].brought = true;
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let mut w = Walk::new(winput(seeds, vec![r]));
    w.answer_fp('A', true);
    let t = w.answer_addr('A', 0, false).unwrap();
    assert!(t.ends_with(
        " If this device held this seed before the sitting, the words typed in the sitting may differ from it: load the sitting's backup on a new or empty device, and not on this one unless its own seed is backed up."
    ));
}

#[test]
fn rv_open_address_match_counts() {
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let mut w = Walk::new(winput(abc(), vec![r]));
    w.answer_fp('A', true);
    assert!(!w.is_counted('A', 0), "not before the address answer");
    assert!(w.answer_addr('A', 0, true).is_some());
    assert!(w.is_counted('A', 0), "counted on Yes");
    assert!(w.limit_lifted(0));
}

#[test]
fn rv_open_load_texts_after_skip() {
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let mut input = winput(abc(), vec![r]);
    let plain = Walk::new(input.clone());
    let t = plain.seed_text(SeedScreen::Load('A'));
    assert!(t.contains("from its backup SEED A."), "{t}");
    input.skip = true;
    let w = Walk::new(input);
    assert_eq!(
        w.seed_text(SeedScreen::Load('A')),
        "Use a new or empty device, and no other unless its own seed is backed up: the seed you load replaces the one the device holds. Load seed A into Ann's signing device from the words written down at the sitting (shown once there, never checked). If seed A has a passphrase, set it on the device too. Type the words only on the device."
    );
    assert!(!w.seed_text(SeedScreen::Load('A')).contains("backup"));
    assert!(w.devices_intro().starts_with(
        "Backups were skipped in the sitting (test network): the only copy of each seed is the words written down there."
    ));
}

#[test]
fn rv_needed_never_names_phone_seed() {
    let mut seeds = abc();
    seeds.push(wseed('D', "Di"));
    let hot_only = wrefuge("Hot", "AD", vec![wpath(&[&[0, 1]], false)]);
    let mixed = wrefuge(
        "Mixed",
        "ADB",
        vec![wpath(&[&[0, 1]], false), wpath(&[&[0, 2]], false)],
    );
    let mut input = winput(seeds, vec![hot_only, mixed]);
    input.hot = Some('D');
    let mut w = Walk::new(input);
    wcount(&mut w, 'A', 0);
    assert!(!w.limit_lifted(0));
    assert_eq!(
        w.answer_addr('A', 0, true).as_deref(),
        Some(
            "Seed A's device is registered for Hot. Every way to spend from Hot also needs the phone wallet's key, which Refugium Wallet cannot check as a signing device: send only to the first address Receive shows."
        )
    );
    assert_eq!(
        w.receive_hot_text(0).as_deref(),
        Some(
            "Only the first address is shown: every way to spend from Hot needs the phone wallet's key, and Refugium Wallet cannot check a phone wallet as a signing device for Hot. Send only to this first address."
        )
    );
    assert!(w.needed(0, false).is_empty());
    // The second refuge has a path without the hot seat: its needed set is the other seed.
    assert_eq!(w.needed(1, false), vec!['A', 'B']);
    assert_eq!(
        w.answer_addr('A', 1, true).as_deref(),
        Some(
            "Seed A's device is registered for Mixed. Not enough to spend from Mixed yet: also register seed B (Bo)."
        )
    );
    assert!(w.receive_hot_text(1).is_none());
}

#[test]
fn rv_counted_text_names_lock_when_only_locked_path_counts() {
    let r = wrefuge(
        "Vault",
        "ABC",
        vec![wpath(&[&[0, 1]], false), wpath(&[&[2]], true)],
    );
    let mut w = Walk::new(winput(abc(), vec![r]));
    w.answer_fp('C', true);
    assert_eq!(
        w.answer_addr('C', 0, true).as_deref(),
        Some(
            "Seed C's device is registered for Vault. The registered devices can spend from Vault only after its time lock: Receive shows new addresses. To spend sooner, also register seed A (Ann) and seed B (Bo)."
        )
    );
    // Nothing unlocked is left to name: the last sentence is dropped.
    let r = wrefuge("Vault", "C", vec![wpath(&[&[0]], true)]);
    let mut w = Walk::new(winput(abc(), vec![r]));
    w.answer_fp('C', true);
    assert_eq!(
        w.answer_addr('C', 0, true).as_deref(),
        Some(
            "Seed C's device is registered for Vault. The registered devices can spend from Vault only after its time lock: Receive shows new addresses."
        )
    );
}

#[test]
fn rv_multisig_8_of_16_counts_by_groups() {
    let letters: Vec<char> = ('A'..='P').collect();
    let seeds: Vec<WalkSeed> = letters.iter().map(|c| wseed(*c, "Pat")).collect();
    let q = mr_codec::paths::Quorum::Groups {
        mand: Default::default(),
        groups: vec![(8, (0u8..16).collect())],
    };
    let r = WalkRefuge {
        name: "Council".to_owned(),
        epoch: 0,
        seat_letters: letters.clone(),
        first_address: "tb1qcouncil0".to_owned(),
        paths: vec![WalkPath {
            keys: (0u8..16).collect(),
            quorum: q,
            locked: false,
        }],
    };
    let mut w = Walk::new(winput(seeds, vec![r]));
    for l in &letters[..7] {
        wcount(&mut w, *l, 0);
    }
    assert!(!w.limit_lifted(0), "7 counted seeds keep the limit");
    wcount(&mut w, letters[7], 0);
    assert!(w.limit_lifted(0), "8 lift it");
}

#[test]
fn rv_open_node_screen_hidden_when_connected() {
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let mut input = winput(abc(), vec![r]);
    let w = Walk::new(input.clone());
    assert_eq!(w.screens()[0], Screen::Node);
    assert_eq!(
        w.node_screen(),
        Some((
            "Connect your node".to_owned(),
            vec!["Connect".to_owned(), "Skip".to_owned()]
        ))
    );
    input.connected = true;
    let w = Walk::new(input);
    assert!(!w.screens().contains(&Screen::Node));
    assert_eq!(w.screens()[0], Screen::Devices);
    assert_eq!(w.screen(), Screen::Devices);
    assert!(w.node_screen().is_none());
}

#[test]
fn rv_open_signing_devices_rows_three_states() {
    let mut seeds = abc();
    seeds[1].brought = true;
    seeds.push(wseed('D', "Di"));
    seeds.push(WalkSeed {
        root: Some(1),
        ..wseed('E', "Ed")
    });
    let r = wrefuge("Savings", "ABCE", vec![wpath(&[&[0, 1], &[2, 3]], false)]);
    let mut input = winput(seeds, vec![r]);
    input.hot = Some('D');
    let mut w = Walk::new(input);
    wcount(&mut w, 'C', 0);
    let rows = w.device_rows();
    let letters: Vec<char> = rows.iter().map(|r| r.letter).collect();
    assert_eq!(
        letters,
        vec!['A', 'B', 'C', 'E'],
        "no phone wallet, no root rows"
    );
    assert_eq!(rows[0].text, "Seed A, Ann: not on a device yet");
    assert_eq!(rows[0].buttons, vec!["Load and register"]);
    assert_eq!(
        rows[1].text,
        "Seed B, Bo: typed in at the sitting. If its own device still holds it, choose Register."
    );
    assert_eq!(rows[1].buttons, vec!["Register", "Load and register"]);
    assert_eq!(
        rows[2].text,
        "Seed C, Cy: on a device, registered for Savings"
    );
    assert_eq!(
        rows[2].buttons,
        vec![
            "Register another refuge",
            "This device no longer holds seed C"
        ]
    );
}

#[test]
fn rv_open_load_and_register_texts() {
    // T9 (MOH W1 to W4): the instruction lines; the old texts are the More texts.
    let mut seeds = abc();
    seeds[2].root = Some(2);
    seeds[2].passphrase = true;
    let r0 = wrefuge("Savings", "AB", vec![wpath(&[&[0, 1]], false)]);
    let r1 = wrefuge("Spare", "AC", vec![wpath(&[&[0]], false)]);
    let w = Walk::new(winput(seeds, vec![r0, r1]));
    assert_eq!(
        w.seed_instruction(SeedScreen::Load('A')),
        "Use a new or empty device, and no other unless its own seed is backed up. Type the 24 words from seed A's backup page into the signing device."
    );
    assert_eq!(
        w.seed_more(SeedScreen::Load('A')).as_deref(),
        Some(
            "Use a new or empty device, and no other unless its own seed is backed up: the seed you load replaces the one the device holds. Load seed A into Ann's signing device from its backup SEED A. On the device, choose to restore an existing seed and type the words from the backup, in order, never its ms1 string; if the backup holds only its ms1 string, decode it to words on the offline computer first, as its kit note says. If seed A has a passphrase, set it on the device too. Type the words only on the device, never on this computer or a phone. This also tests the backup."
        )
    );
    assert_eq!(
        w.seed_instruction(SeedScreen::Load('C')),
        "On the offline computer, regrow seed C from root 2's backup with this command. Load it on a new or empty device, and on no other unless its own seed is backed up."
    );
    assert_eq!(
        w.seed_command(SeedScreen::Load('C')).as_deref(),
        Some("mr-sitting child --network signet --letters C")
    );
    assert_eq!(
        w.seed_more(SeedScreen::Load('C')).as_deref(),
        Some(
            "Seed C grows from root 2, and root 2's plate is never loaded on a device. On the offline computer, run: mr-sitting child --network signet --letters C. Type root 2's plate when it asks, and root 2's passphrase if it has one, and type the words it prints for seed C into the device (a new or empty one, and no other unless its own seed is backed up), with seed C's passphrase if it has one. If root 2's passphrase begins or ends with a space or a tab, add --passphrase-exact to that command."
        )
    );
    assert_eq!(
        w.seed_instruction(SeedScreen::Reg('A', 1)),
        "Register Spare on the device: open its registration file or QR code, and accept it."
    );
    assert_eq!(w.seed_more(SeedScreen::Reg('A', 1)), None, "W3 has no More");
    assert_eq!(
        w.seed_instruction(SeedScreen::Addr('A', 0)),
        "On the device, show the first address of Savings (index 0). Does it show this one? tb1qsavings0"
    );
    assert_eq!(
        w.seed_instruction(SeedScreen::Fp('A')),
        "On the device, show its master key fingerprint. Does it show 0a1b2c3d?"
    );
    // OP-REG once per refuge that has a seat of the seed, not once per seed.
    assert_eq!(
        w.seed_screens('A', false),
        vec![
            SeedScreen::Load('A'),
            SeedScreen::Fp('A'),
            SeedScreen::Reg('A', 0),
            SeedScreen::Addr('A', 0),
            SeedScreen::Counted('A', 0),
            SeedScreen::Reg('A', 1),
            SeedScreen::Addr('A', 1),
            SeedScreen::Counted('A', 1),
        ]
    );
    assert_eq!(
        w.seed_screens('B', true),
        vec![
            SeedScreen::Fp('B'),
            SeedScreen::Reg('B', 0),
            SeedScreen::Addr('B', 0),
            SeedScreen::Counted('B', 0),
        ]
    );
    let mut w = w;
    w.answer_fp('A', true);
    let t = w.reg_refused_text('A', 1);
    assert!(t.starts_with("The signer refused it."), "{t}");
    assert!(t.ends_with(
        " This device's fingerprint matched. If it says the policy is too large or not supported, this device type cannot hold Spare: register Spare on another type of device."
    ));
}

#[test]
fn rv_open_counted_text_forms_one_and_three() {
    let r = wrefuge(
        "Savings",
        "ABC",
        vec![wpath(&[&[0, 1], &[0, 2], &[1, 2]], false)],
    );
    let mut w = Walk::new(winput(abc(), vec![r]));
    w.answer_fp('A', true);
    assert_eq!(
        w.answer_addr('A', 0, true).as_deref(),
        Some(
            "Seed A's device is registered for Savings. Not enough to spend from Savings yet: also register seed B (Bo)."
        ),
        "form three"
    );
    w.answer_fp('B', true);
    assert_eq!(
        w.answer_addr('B', 0, true).as_deref(),
        Some(
            "Seed B's device is registered for Savings. The registered devices can now spend from Savings: Receive shows new addresses."
        ),
        "form one"
    );
}

#[test]
fn rv_needed_names_first_path_first_set_by_seat_order() {
    // Two paths tie at two seeds: the first path wins.
    let r = wrefuge(
        "Tie",
        "ABCD",
        vec![wpath(&[&[0, 1]], false), wpath(&[&[2, 3]], false)],
    );
    let mut seeds = abc();
    seeds.push(wseed('D', "Di"));
    let w = Walk::new(winput(seeds.clone(), vec![r]));
    assert_eq!(w.needed(0, false), vec!['A', 'B']);
    assert_eq!(w.needed_text(&['A', 'B']), "seed A (Ann) and seed B (Bo)");
    assert_eq!(
        w.needed_text(&['A', 'B', 'C']),
        "seed A (Ann), seed B (Bo) and seed C (Cy)"
    );
    assert_eq!(w.needed_text(&['A']), "seed A (Ann)");
    // Within one path the first minimal set by seat order wins; a shorter set of a later path
    // beats a longer set of an earlier one.
    let r = wrefuge(
        "Order",
        "ABCD",
        vec![wpath(&[&[0, 2], &[1, 2]], false), wpath(&[&[3]], false)],
    );
    let w = Walk::new(winput(seeds.clone(), vec![r]));
    assert_eq!(w.needed(0, false), vec!['D']);
    let r = wrefuge("Order", "ABCD", vec![wpath(&[&[0, 2], &[1, 2]], false)]);
    let w = Walk::new(winput(seeds, vec![r]));
    assert_eq!(w.needed(0, false), vec!['A', 'C']);
}

#[test]
fn rv_device_no_longer_holds_clears_counts() {
    let r0 = wrefuge("One", "A", vec![wpath(&[&[0]], false)]);
    let r1 = wrefuge("Two", "A", vec![wpath(&[&[0]], false)]);
    let mut w = Walk::new(winput(abc(), vec![r0, r1]));
    w.answer_fp('A', true);
    w.answer_addr('A', 0, true);
    w.answer_addr('A', 1, true);
    assert!(w.limit_lifted(0) && w.limit_lifted(1));
    w.clear_device('A');
    assert!(!w.is_counted('A', 0) && !w.is_counted('A', 1));
    assert!(
        !w.limit_lifted(0) && !w.limit_lifted(1),
        "every refuge, not one"
    );
    assert!(
        w.record()
            .devices
            .iter()
            .all(|d| d.letter != 'A' || d.counts.is_empty())
    );
}

#[test]
fn rv_phone_step_text_and_rows() {
    let mut input = winput(abc(), vec![]);
    assert!(Walk::new(input.clone()).phone_screen(&[]).is_none());
    input.hot = Some('D');
    input.phone_label = Some("HOT SEED L".to_owned());
    let rows: Vec<String> = [86, 84, 49, 44]
        .iter()
        .map(|a| format!("BIP {a}: tb1qexample{a}"))
        .collect();
    let mut w = Walk::new(input.clone());
    let p = w.phone_screen(&rows).unwrap();
    assert_eq!(p.title, "Phone wallet");
    assert_eq!(
        p.text,
        "Type the words from the backup titled HOT SEED L into your phone wallet app, as a restored wallet. Which of these does the app show as its first receive address?"
    );
    assert_eq!(p.rows, rows);
    assert_eq!(p.none_label, "None of these");
    assert_eq!(p.buttons, vec!["Skip"]);
    assert!(!p.text.contains("Where do they go?"), "W2_W_01 removed");
    assert!(!p.text.contains("waits for"), "the T_EN_03 gate is removed");
    assert_eq!(
        w.answer_phone(None),
        "Then the app uses another account or address type: set it to one of the four above, or type the words again."
    );
    assert_eq!(
        w.answer_phone(Some(86)),
        "Watching the phone wallet: its first address matches BIP 86."
    );
    assert_eq!(w.record().phone, "matched BIP 86");
    input.skip = true;
    let p = Walk::new(input).phone_screen(&rows).unwrap();
    assert_eq!(
        p.text,
        "Type the phone wallet's words written down at the sitting into your phone wallet app, as a restored wallet. Which of these does the app show as its first receive address?"
    );
}

#[test]
fn rv_test_receive_spend_three_states() {
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let mut input = winput(abc(), vec![r]);
    let mut w = Walk::new(input.clone());
    let t = w.test_screen();
    assert_eq!(t.title, "Test receive and spend");
    assert_eq!(
        t.text,
        "Available once the registered devices can spend from a refuge. Register them first."
    );
    assert_eq!(t.buttons, vec!["Skip"]);
    wcount(&mut w, 'A', 0);
    let t = w.test_screen();
    assert_eq!(t.text, "Connect a node first.");
    assert_eq!(t.buttons, vec!["Connect your node", "Skip"]);
    input.connected = true;
    let mut w = Walk::new(input.clone());
    wcount(&mut w, 'A', 0);
    let t = w.test_screen();
    assert_eq!(
        t.text,
        "Send a small amount to Savings's first address from another wallet, then spend it back with your signing devices: that checks the whole way before a real deposit. On signet, get test coins from a faucet."
    );
    assert_eq!(t.buttons, vec!["Open Receive", "Open Send", "Done", "Skip"]);
    input.network = "main".to_owned();
    let mut w = Walk::new(input);
    wcount(&mut w, 'A', 0);
    assert!(!w.test_screen().text.contains("faucet"));
}

#[test]
fn rv_finish_button_and_ready_note() {
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let w = Walk::new(winput(abc(), vec![r]));
    // Nothing of the walk is done: the finish gate is the import alone.
    let f = w.finish_screen(true);
    assert_eq!(f.button, "Open your Refugium");
    assert_eq!(f.ready_note, "Your Refugium is ready");
    assert!(f.enabled);
    assert!(!w.finish_screen(false).enabled);
}

#[test]
fn open_walk_screens_have_skip_and_back_model() {
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let w = Walk::new(winput(abc(), vec![r]));
    for s in w.seed_screens('A', false) {
        let b = w.seed_buttons(s);
        assert!(b.contains(&"Skip".to_owned()), "{s:?}: {b:?}");
        assert!(b.contains(&"Back".to_owned()), "{s:?}: {b:?}");
    }
    assert_eq!(
        w.seed_buttons(SeedScreen::Fp('A')),
        vec!["It matches", "It does not match", "Skip", "Back"]
    );
    assert_eq!(
        w.seed_buttons(SeedScreen::Addr('A', 0)),
        vec!["Yes, it matches", "No, it is different", "Skip", "Back"]
    );
}

#[test]
fn walk_resumes_at_first_screen_not_done_or_skipped() {
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let mut seeds = abc();
    seeds.push(wseed('D', "Di"));
    let mut input = winput(seeds, vec![r]);
    input.hot = Some('D');
    input.phone_label = Some("HOT SEED L".to_owned());
    let mut w = Walk::new(input.clone());
    assert_eq!(
        w.screens(),
        vec![
            Screen::Node,
            Screen::Devices,
            Screen::Phone,
            Screen::Test,
            Screen::Finish
        ]
    );
    w.skip();
    w.done();
    assert_eq!(w.screen(), Screen::Phone);
    assert_eq!(w.record().node, "skipped");
    let kept = WalkRecord::from_bytes(&w.record().to_bytes()).unwrap();
    let w2 = Walk::resume(input, kept);
    assert_eq!(
        w2.screen(),
        Screen::Phone,
        "not screen 1, and no skipped screen again"
    );
}

// Keeps the record types used by the save-file row in scope for this file.
#[allow(dead_code)]
fn _walk_types(_: CountRecord, _: DeviceRecord) {}

// ---- RW-2 group D: Receive per (k, e) (spec 3.3.8) ---------------------------------------

fn two_of_three(name: &str) -> WalkRefuge {
    wrefuge(
        name,
        "ABC",
        vec![wpath(&[&[0, 1], &[0, 2], &[1, 2]], false)],
    )
}

#[test]
fn rv_receive_first_only_until_path_counts() {
    let mut w = Walk::new(winput(abc(), vec![two_of_three("Savings")]));
    assert_eq!(w.receive_limit(0), Some(1), "index 0 only");
    let n = w.receive_note(0).unwrap();
    assert_eq!(n.condition, RcvCondition::None);
    assert_eq!(
        n.text,
        "Only the first address is shown: no signing device is registered for Savings yet, and spending from it needs registered devices that can complete one of its spending paths. Register them under Signing devices."
    );
    wcount(&mut w, 'A', 0);
    let n = w.receive_note(0).unwrap();
    assert_eq!(n.condition, RcvCondition::Part);
    assert_eq!(
        n.text,
        "Only the first address is shown: the devices registered for Savings so far (seed A (Ann)) cannot spend from it on their own. Also register seed B (Bo)."
    );
    assert_eq!(
        w.receive_limit(0),
        Some(1),
        "one of a 2-of-3 does not lift it"
    );
    wcount(&mut w, 'B', 0);
    assert!(w.receive_note(0).is_none());
    assert_eq!(w.receive_limit(0), None, "lifted after two");
}

#[test]
fn rv_epoch_change_reapplies_limit() {
    let mut w = Walk::new(winput(abc(), vec![two_of_three("Savings")]));
    wcount(&mut w, 'A', 0);
    wcount(&mut w, 'B', 0);
    assert_eq!(w.receive_limit(0), None);
    w.set_epoch(0, 0);
    assert_eq!(w.input().refuges[0].first_address, "tb1qsavings0");
    w.set_epoch(0, 1);
    assert!(w.input().refuges[0].first_address.is_empty());
    assert_eq!(w.seed_buttons(SeedScreen::Addr('A', 0)), ["Skip", "Back"]);
    assert!(w.answer_addr('A', 0, true).is_none());
    assert_eq!(
        w.receive_limit(0),
        Some(1),
        "the limit applies again at e+1"
    );
    let n = w.receive_note(0).unwrap();
    assert_eq!(n.condition, RcvCondition::Epoch);
    assert_eq!(
        n.text,
        "Savings moved to new addresses (a new lock period). Register its new spending rules on your devices and match its new first address; until then only its new first address is shown."
    );
    assert!(!w.is_counted('A', 0), "counts are keyed by epoch");
    // Counted again against the new address at e+1: the limit lifts.
    w.set_first_address(0, "tb1qsavings1");
    assert!(
        w.seed_text(SeedScreen::Addr('A', 0))
            .ends_with("tb1qsavings1")
    );
    wcount(&mut w, 'A', 0);
    wcount(&mut w, 'B', 0);
    assert_eq!(w.receive_limit(0), None);
}

#[test]
fn rv_receive_condition_precedence() {
    let mut seeds = abc();
    seeds.push(wseed('D', "Di"));
    let hot = wrefuge("Hot", "AD", vec![wpath(&[&[0, 1]], false)]);
    let moved = two_of_three("Moved");
    let none = two_of_three("None");
    let part = two_of_three("Part");
    let mut input = winput(seeds, vec![hot, moved, none, part]);
    input.hot = Some('D');
    let mut w = Walk::new(input);
    wcount(&mut w, 'A', 0);
    wcount(&mut w, 'A', 1);
    wcount(&mut w, 'A', 3);
    w.set_epoch(0, 1);
    w.set_epoch(1, 1);
    let cond = |k: usize| w.receive_note(k).unwrap().condition;
    assert_eq!(
        cond(0),
        RcvCondition::Hot,
        "HOT before EPOCH, NONE and PART"
    );
    assert_eq!(cond(1), RcvCondition::Epoch, "EPOCH before NONE");
    assert_eq!(cond(2), RcvCondition::None, "NONE before PART");
    assert_eq!(cond(3), RcvCondition::Part);
    for k in 0..4 {
        assert_eq!(w.receive_limit(k), Some(1), "index 0 only, refuge {k}");
    }
    assert!(w.receive_note(0).unwrap().text.starts_with(
        "Only the first address is shown: every way to spend from Hot needs the phone wallet's key"
    ));
}

#[test]
fn rv_receive_skip_sentence_added() {
    let mut input = winput(abc(), vec![two_of_three("Savings")]);
    let w = Walk::new(input.clone());
    assert_eq!(w.receive_note(0).unwrap().skip_note, None);
    input.skip = true;
    let w = Walk::new(input);
    let n = w.receive_note(0).unwrap();
    assert_eq!(
        n.skip_note.as_deref(),
        Some("Backups were skipped in the sitting (test network).")
    );
    assert_eq!(
        n.condition,
        RcvCondition::None,
        "under the condition, not instead of it"
    );
}

/// Ruling 12-09 on builder choice 4 (provisional, parked for Brian): a path with an empty key
/// set is never counted and never lifts the limit, whatever is registered.
#[test]
fn rv_keyless_path_never_counts_and_never_lifts_the_limit() {
    let keyless = wpath(&[&[]], false);
    let alone = wrefuge("Alone", "A", vec![keyless.clone()]);
    let mut w = Walk::new(winput(abc(), vec![alone]));
    assert!(!w.limit_lifted(0), "nothing registered, nothing lifted");
    w.answer_fp('A', true);
    w.answer_addr('A', 0, true);
    assert!(!w.limit_lifted(0), "a keyless path is not a way to spend");
    assert!(w.needed(0, false).is_empty(), "and it names nobody needed");
    // With a real path beside it, only the real path lifts the limit.
    let both = wrefuge("Both", "AB", vec![keyless, wpath(&[&[1]], false)]);
    let mut w = Walk::new(winput(abc(), vec![both]));
    w.answer_fp('A', true);
    w.answer_addr('A', 0, true);
    assert!(
        !w.limit_lifted(0),
        "seat 0 alone opens only the keyless path"
    );
    w.answer_fp('B', true);
    w.answer_addr('B', 0, true);
    assert!(w.limit_lifted(0), "the real path is covered");
}

/// The walk's page and its buttons (`WalkUi`): answers go to the walk, Back and Skip move inside
/// one seed's screens, a refused match leaves them with the walk's own sentence.
#[test]
fn rv_walk_ui_buttons_answer_the_walk() {
    use refugium_view::create::walk_ui::WalkUi;
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let mut w = Walk::new(winput(abc(), vec![r]));
    let mut ui = WalkUi::new();
    let at = |ui: &WalkUi, w: &Walk| ui.view(w, &[]);
    assert_eq!(at(&ui, &w).title, "Connect your node");
    let skip = at(&ui, &w)
        .buttons
        .iter()
        .position(|b| b == "Skip")
        .unwrap();
    ui.press(&mut w, &[], None, skip);
    assert_eq!(w.record().node, "skipped");
    assert_eq!(at(&ui, &w).title, "Signing devices");
    let load = at(&ui, &w).rows[0]
        .buttons
        .iter()
        .position(|b| b == "Load and register")
        .unwrap();
    ui.press(&mut w, &[], Some(0), load);
    // OP-LOAD, then OP-FP: "It matches" answers the walk and moves on.
    assert!(at(&ui, &w).buttons.contains(&"Back".to_owned()));
    ui.press(&mut w, &[], None, 0);
    assert_eq!(at(&ui, &w).buttons[0], "It matches");
    ui.press(&mut w, &[], None, 0);
    assert!(
        w.record()
            .devices
            .iter()
            .any(|d| d.letter == 'A' && d.fp_matched)
    );
    // Back returns one screen, and Back from the first leaves the seed's screens.
    let back = at(&ui, &w)
        .buttons
        .iter()
        .position(|b| b == "Back")
        .unwrap();
    ui.press(&mut w, &[], None, back);
    assert_eq!(at(&ui, &w).buttons[0], "It matches");
    // "It does not match" leaves with the walk's own sentence and clears the count.
    ui.press(&mut w, &[], None, 1);
    assert!(
        at(&ui, &w)
            .text
            .starts_with("The device holds another seed or passphrase.")
    );
    assert!(!w.record().devices.iter().any(|d| d.fp_matched));
}

/// The walk says "Seed <L>'s device is registered for <refuge>" only of a device that is counted
/// there: not after "No, it is different", not after Skip on any screen, and not on the way Back.
#[test]
fn rv_walk_ui_never_says_registered_of_an_uncounted_device() {
    use refugium_view::create::walk_ui::WalkUi;
    const CLAIM: &str = "device is registered for";
    fn press(ui: &mut WalkUi, w: &mut Walk, label: &str) {
        let v = ui.view(w, &[]);
        let b = v.buttons.iter().position(|b| b == label);
        let b = b.unwrap_or_else(|| panic!("no button {label:?} on {v:?}"));
        ui.press(w, &[], None, b);
    }
    // Two refuges, so that a screen follows the first refuge's; Ann alone spends from each.
    let start = || {
        let one = |n: &str| wrefuge(n, "A", vec![wpath(&[&[0]], false)]);
        let mut w = Walk::new(winput(abc(), vec![one("Savings"), one("Spare")]));
        let mut ui = WalkUi::new();
        press(&mut ui, &mut w, "Skip");
        ui.press(&mut w, &[], Some(0), 0);
        press(&mut ui, &mut w, "My device now holds my seed");
        (ui, w)
    };
    let mut said = Vec::new();
    let mut look = |case: &str, ui: &WalkUi, w: &Walk| {
        let text = ui.view(w, &[]).text;
        if text.contains(CLAIM) {
            said.push(format!("{case}: {text}"));
        }
    };

    let (mut ui, mut w) = start();
    for label in ["It matches", "Done", "No, it is different"] {
        press(&mut ui, &mut w, label);
    }
    assert!(!w.is_counted('A', 0));
    look("different", &ui, &w);
    let text = ui.view(&w, &[]).text;
    assert!(
        text.starts_with("This device's address for Savings differs"),
        "the walk's sentence stays on the next page: {text}"
    );

    // A mismatch is told too when the fingerprint screen was skipped.
    let (mut ui, mut w) = start();
    for label in ["Skip", "Done", "No, it is different"] {
        press(&mut ui, &mut w, label);
    }
    look("different, fingerprint skipped", &ui, &w);
    let text = ui.view(&w, &[]).text;
    let told = text.contains("This device's address for Savings differs");

    let (mut ui, mut w) = start();
    for _ in 0..3 {
        press(&mut ui, &mut w, "Skip");
    }
    assert!(w.record().devices.iter().all(|d| d.counts.is_empty()));
    look("skipped", &ui, &w);

    // From the second refuge's screens, Back passes over the first one's missing match too.
    let (mut ui, mut w) = start();
    while !ui.view(&w, &[]).text.contains("Spare") {
        press(&mut ui, &mut w, "Skip");
    }
    press(&mut ui, &mut w, "Back");
    look("back", &ui, &w);
    assert!(said.is_empty(), "{said:#?}");
    assert!(told, "the mismatch passed without a word");

    // A match still ends on the sentence.
    let (mut ui, mut w) = start();
    for label in ["It matches", "Done", "Yes, it matches"] {
        press(&mut ui, &mut w, label);
    }
    assert!(w.is_counted('A', 0));
    assert!(ui.view(&w, &[]).text.contains(CLAIM));
}

/// R52 (DS-16): on testnet4 the plan's network line is `testnet`; OP-LOAD-ROOT and the 2575
/// note print `--network testnet`, never `testnet4`, and the printed flag is one mr-sitting takes.
#[test]
fn rv_printed_sitting_commands_use_plan_network() {
    let mut root_seed = wseed('B', "Ann");
    root_seed.root = Some(1);
    let r = wrefuge("Savings", "B", vec![wpath(&[&[0]], false)]);
    let mut input = winput(vec![root_seed], vec![r]);
    input.network = "testnet".to_owned();
    let w = Walk::new(input);
    let t = w.seed_text(SeedScreen::Load('B'));
    assert!(
        t.contains("run: mr-sitting child --network testnet --letters B. Type root 1's plate"),
        "{t}"
    );
    assert!(!t.contains("testnet4"), "{t}");
    // s2 M-4: the printed command runs as printed (it stands alone before its full stop): the
    // arguments parse (a usage error is exit 64), and it goes on to ask for the root.
    let printed = t
        .split_once("run: ")
        .and_then(|(_, r)| r.split_once(". Type"))
        .map(|(c, _)| c.to_owned())
        .expect("the printed command");
    assert!(printed.starts_with("mr-sitting child "), "{printed}");
    // mr-sitting is Linux only (the mnemonic-refugium README: "the `mr-sitting` binary (Linux
    // only)"; it builds on libc, memlock and a pty), so no helper ships for Windows. The spawns
    // run where it ships (`cfg(target_os = "linux")`, with MR_SITTING_BIN set by the CI linux job and a missing
    // binary a failure there); the printed-text assertions run on every platform.
    #[cfg(target_os = "linux")]
    {
        let args: Vec<&str> = printed.split(' ').skip(1).collect();
        let bin = std::env::var("MR_SITTING_BIN").unwrap_or_else(|_| "mr-sitting".to_owned());
        let out = std::process::Command::new(&bin)
            .args(&args)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("mr-sitting runs");
        let err = String::from_utf8_lossy(&out.stderr);
        assert_ne!(out.status.code(), Some(64), "usage error: {printed}: {err}");
        assert!(!err.contains("a value is required"), "{printed}: {err}");
    }
    let note = refugium_view::create::CreateModel::compare_note("testnet4");
    assert!(
        note.contains("mr-sitting restore-sheet --network testnet --photo"),
        "{note}"
    );
    assert!(!note.contains("testnet4"), "{note}");
    #[cfg(target_os = "linux")]
    {
        let bin = std::env::var("MR_SITTING_BIN").unwrap_or_else(|_| "mr-sitting".to_owned());
        let status = std::process::Command::new(bin)
            .args(["child", "--network", "testnet", "--help"])
            .stdout(std::process::Stdio::null())
            .status()
            .expect("mr-sitting runs");
        assert!(
            status.success(),
            "mr-sitting child --network testnet --help"
        );
    }
}

/// 3.3.9 (DS-1, D1, D4, D6, D13, D14, D18): the pages dropped after the hand-back are not
/// reachable. The rail has six steps; steps 7 to 10 do not open, even on a Minted card; no
/// rail or page title names a dropped page.
#[test]
fn rv_dropped_pages_absent() {
    let dropped = [
        "Check and mint",
        "Backup kits",
        "Plate plan",
        "Engrave",
        "Closing sitting",
        "Backup status",
        "Register signers",
        "First address",
    ];
    for mut m in [bmo_minted(), preset_minted()] {
        assert_eq!(m.rail().len(), 6, "six steps");
        for n in 7..=10u8 {
            assert!(!m.open_step(n), "step {n} opens");
        }
        for item in m.rail() {
            assert!(!dropped.contains(&item.title), "rail: {}", item.title);
        }
        for n in 1..=6u8 {
            assert!(
                !dropped.contains(&m.page_title(n)),
                "page {n}: {}",
                m.page_title(n)
            );
        }
    }
}

#[test]
fn lw_test_payment() {
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], true)]);
    let mut input = winput(abc(), vec![r]);
    input.connected = true;
    let mut w = Walk::new(input.clone());
    wcount(&mut w, 'A', 0);
    let t = w.test_screen();
    assert_eq!(
        t.text,
        "Send a small amount to Savings's first address from another wallet and look whether it arrives. Spending cannot be tested yet: at first nobody can spend from Savings, and the small amount stays locked too. On signet, get test coins from a faucet."
    );
    assert_eq!(t.buttons, ["Open Receive", "Done", "Skip"]);
    input
        .refuges
        .push(wrefuge("Everyday", "B", vec![wpath(&[&[0]], false)]));
    let mut w = Walk::new(input);
    wcount(&mut w, 'A', 0);
    wcount(&mut w, 'B', 1);
    assert!(
        w.test_screen()
            .text
            .starts_with("Send a small amount to Everyday's first address")
    );
}
