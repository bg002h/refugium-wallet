//! Scan real public mr/mk strings, using the same Restore inputs used by Check.
#![allow(clippy::unwrap_used, clippy::expect_used)]
#[allow(dead_code)]
mod support;
use refugium_node::node::{Network, Node};
use refugium_view::restore::{MAX_SCAN_BYTES, RestoreModel};
use support::{CARD, PLATE0, PLATE1, SC0, SC1};

fn node() -> Node {
    Node::new(Network::signet(), "/unused-cookie".into())
}

#[test]
fn scan_shuffled_parts_and_duplicate_without_editing_other_fields() {
    let n = node();
    let mut m = RestoreModel::new();
    let p: Vec<_> = PLATE0.split_whitespace().collect();
    let status = m.scan_public_records(&n, p[1]).unwrap();
    assert!(status.contains("Read 1 code so far."), "{status}");
    assert!(
        m.scan_public_records(&n, p[1])
            .unwrap()
            .contains("1 already entered")
    );
    let status=m.scan_public_records(&n,&format!("# Refugium public kit v1\r\n--seat-check {SC1}\r\n{PLATE1}\n{CARD}\n{}\ncard digest: 0af3092ecc3e776c\n{SC0}",p[0])).unwrap();
    assert!(
        status.ends_with("Read 7 of 8 codes. Still needed: code 1 (Wallet birth)."),
        "{status}"
    );
    let keys = m.plate_values();
    assert_eq!(keys.len(), 2);
    assert!(keys.contains(&PLATE0.to_string()) && keys.contains(&PLATE1.to_string()));
    assert_eq!(m.seat_check_values().len(), 2);
    assert_eq!(m.card_values(), [CARD]);
}

#[test]
fn scan_conflicts_and_private_data_leave_all_fields_intact() {
    let n = node();
    let mut m = RestoreModel::new();
    m.scan_public_records(&n, CARD).unwrap();
    for bad in [
        "--seat-check deadbeef:@1=sc:c6f0-01a3-fdf9-223b-2add-585d-e558-1757",
        "card digest: 0000000000000000",
        "ms1dummy",
        "not public",
        "mk1garbage",
        "# Refugium public kit v77",
    ] {
        assert!(m.scan_public_records(&n, &format!("{SC0}\n{bad}")).is_err());
        assert_eq!(m.card_values(), [CARD]);
        assert!(m.seat_check_values().is_empty());
        assert!(m.plates().is_empty());
    }
    assert!(
        m.scan_public_records(&n, &" ".repeat(MAX_SCAN_BYTES + 1))
            .is_err()
    );
    m.scan_public_records(&n, SC0).unwrap();
    assert!(m.scan_public_records(&n, &SC1.replace("@1", "@0")).is_err());
    assert_eq!(m.seat_check_values().len(), 1);
}

#[test]
fn scan_keeps_existing_manual_fields_and_refuses_to_replace_mistyped_plate() {
    let n = node();
    let mut m = RestoreModel::new();
    m.edit_card(CARD);
    let i = m.add_plate();
    m.edit_plate(i, "mk1invalid");
    assert!(m.scan_public_records(&n, SC0).is_err());
    assert_eq!(m.plate_values(), ["mk1invalid"]);
    assert!(m.seat_check_values().is_empty());
    m.edit_plate(i, PLATE0);
    let result = m.scan_public_records(&n, SC0).unwrap();
    assert!(result.contains("code 4 (Seat check P)"), "{result}");
    assert!(m.plate_values().contains(&PLATE0.to_owned()));
}

#[test]
fn scan_multipart_card_reverse_order_and_refuse_mixing_singleton() {
    let n = node();
    let mut m = RestoreModel::new();
    let card = mr_codec::card::decode_string(CARD, mr_codec::Network::Signet).unwrap();
    let chunks = mr_codec::chunked::encode_card_chunked(
        &card.header,
        card.descriptor(),
        mr_codec::Network::Signet,
        Some(2),
    )
    .unwrap();
    m.scan_public_records(&n, &chunks[1]).unwrap();
    assert!(m.scan_public_records(&n, CARD).is_err());
    m.scan_public_records(&n, &chunks[0]).unwrap();
    assert_eq!(m.card_values(), chunks);
}

#[test]
fn scan_rejects_conflicting_part_of_an_existing_chunk_group() {
    use mk_codec::string_layer::{
        StringLayerHeader, decode, decode_string, encode_with_chunk_set_id,
    };
    let n = node();
    let mut m = RestoreModel::new();
    let original = PLATE0.split_whitespace().next().unwrap();
    let header = StringLayerHeader::from_5bit_symbols(decode_string(original).unwrap().data())
        .unwrap()
        .0;
    let StringLayerHeader::Chunked { chunk_set_id, .. } = header else {
        panic!("fixture must have two parts")
    };
    let other = decode(&PLATE1.split_whitespace().collect::<Vec<_>>()).unwrap();
    let foreign = encode_with_chunk_set_id(&other, chunk_set_id).unwrap();
    m.scan_public_records(&n, original).unwrap();
    let error = m.scan_public_records(&n, &foreign[0]).unwrap_err();
    assert!(error.contains("same part"));
    assert_eq!(m.plate_values(), [original]);
}

#[test]
fn scan_does_not_record_a_wrong_mint_check_or_duplicate_a_seat_line() {
    let n = node();
    let mut m = RestoreModel::new();
    let seat_line = format!(
        "seat key: seat @0 (letter A): origin path m/270028'/1'/0', xpub {}, fingerprint 9a6a2580",
        support::REC0.split_once(']').unwrap().1
    );
    let values = format!("{CARD}\n{PLATE0}\n{PLATE1}\n{seat_line}");
    m.scan_public_records(&n, &values).unwrap();
    assert_eq!(m.plate_values().len(), 2);
    let wrong = SC0.replace("c0f3", "c0f4");
    let error = m.scan_public_records(&n, &wrong).unwrap_err();
    assert!(error.contains("seat @0 differs"));
    assert!(m.seat_check_values().is_empty());
    m.scan_public_records(&n, SC0).unwrap();
}

#[test]
fn scan_refuses_held_fields_and_busy_node() {
    let mut n = node();
    let mut m = RestoreModel::new();
    m.hold(refugium_view::restore::HeldInputs {
        card: vec![CARD.into()],
        digest: String::new(),
        plates: vec![],
        seat_checks: vec![],
        born: None,
    });
    assert!(m.scan_public_records(&n, SC0).is_err());
    m.release_held();
    let _connect = n.begin_connect(&|| "/unused-cookie".into()).unwrap();
    assert!(m.scan_public_records(&n, CARD).is_err());
    assert!(m.card_values().is_empty());
}

// Refusals found untested by the rw#248 s2 review (each fails with its guard disabled).
fn flip(s: &str) -> String {
    let mut b = s.as_bytes().to_vec();
    let i = b.len() - 3;
    b[i] = if b[i] == b'q' { b'p' } else { b'q' };
    String::from_utf8(b).unwrap()
}

#[test]
fn red_damaged_key_part_refused() {
    let n = node();
    let mut m = RestoreModel::new();
    let first = PLATE0.split_whitespace().next().unwrap();
    assert_eq!(
        m.scan_public_records(&n, &flip(first)).unwrap_err(),
        "Key part has a transcription error. Rescan the original copy."
    );
    assert!(m.plates().is_empty());
}
#[test]
fn red_two_set_ids_in_checks_refused() {
    let n = node();
    let mut m = RestoreModel::new();
    let other = SC1.replace("52f7710efc8c50c5", "d4b55973d663a7a1");
    assert_eq!(
        m.scan_public_records(&n, &format!("{SC0}\n{other}"))
            .unwrap_err(),
        "Seat checks name different Refugium sets."
    );
    assert!(m.seat_check_values().is_empty());
}
#[test]
fn red_check_of_other_set_refused_with_card() {
    let n = node();
    let mut m = RestoreModel::new();
    m.scan_public_records(&n, CARD).unwrap();
    let other = SC1.replace("52f7710efc8c50c5", "d4b55973d663a7a1");
    assert!(m.scan_public_records(&n, &other).is_err());
    assert!(m.seat_check_values().is_empty());
}
#[test]
fn red_check_for_absent_seat_refused() {
    let n = node();
    let mut m = RestoreModel::new();
    m.scan_public_records(&n, CARD).unwrap();
    let absent = SC1.replace("@1", "@9");
    assert_eq!(
        m.scan_public_records(&n, &absent).unwrap_err(),
        "A seat check belongs to another set or names an absent seat."
    );
}
#[test]
fn red_two_digests_refused() {
    let n = node();
    let mut m = RestoreModel::new();
    m.scan_public_records(&n, "card digest: 0af3092ecc3e776c")
        .unwrap();
    assert_eq!(
        m.scan_public_records(&n, "card digest: 0af3092ecc3e776d")
            .unwrap_err(),
        "This digest conflicts with the card digest already entered."
    );
}
#[test]
fn red_key_plate_two_seat_labels_refused() {
    let n = node();
    let mut m = RestoreModel::new();
    m.scan_public_records(&n, &format!("@0={PLATE0}")).unwrap();
    assert!(m.scan_public_records(&n, &format!("@1={PLATE0}")).is_err());
}
#[test]
fn red_two_different_seat_lines_refused() {
    let n = node();
    let mut m = RestoreModel::new();
    let a = format!(
        "seat key: seat @0 (letter A): origin path m/270028'/1'/0', xpub {}, fingerprint 9a6a2580",
        support::REC0.split_once(']').unwrap().1
    );
    let b = format!(
        "seat key: seat @0 (letter A): origin path m/270028'/1'/0', xpub {}, fingerprint 9a6a2580",
        support::REC1.split_once(']').unwrap().1
    );
    m.scan_public_records(&n, &a).unwrap();
    assert_eq!(
        m.scan_public_records(&n, &b).unwrap_err(),
        "Conflicting public key lines for the same seat."
    );
}

/// The signet card of UI spec 8.3's example (preset `none`): another wallet's card over the
/// same two keys, so its set id differs from `CARD`'s.
const OTHER_CARD: &str =
    "mr1ppgqs30yd2rzqqgl74anyqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmkjra00f9wjrukv";

fn chunks_of(card: &str, count: usize) -> Vec<String> {
    let card = mr_codec::card::decode_string(card, mr_codec::Network::Signet).unwrap();
    mr_codec::chunked::encode_card_chunked(
        &card.header,
        card.descriptor(),
        mr_codec::Network::Signet,
        Some(count),
    )
    .unwrap()
}

#[test]
fn red_key_plate_that_fits_no_seat_refused() {
    let n = node();
    let mut m = RestoreModel::new();
    m.scan_public_records(&n, CARD).unwrap();
    // Seat @0's own plate, labelled as seat @1's: the wallet's policy, but no seat it fits.
    let e = m
        .scan_public_records(&n, &format!("@1={PLATE0}"))
        .unwrap_err();
    assert!(e.contains("fits no seat"), "{e}");
    assert!(m.plates().is_empty());
}

#[test]
fn red_seat_key_line_that_does_not_fit_the_card_refused() {
    let n = node();
    let mut m = RestoreModel::new();
    m.scan_public_records(&n, CARD).unwrap();
    // Seat @0's key and fingerprint written as seat @1's line (the path names seat @1).
    let line = format!(
        "seat key: seat @1 (letter B): origin path m/270028'/1'/1', xpub {}, fingerprint 9a6a2580",
        support::REC0.split_once(']').unwrap().1
    );
    let e = m.scan_public_records(&n, &line).unwrap_err();
    assert!(e.contains("does not fit this card's seat @1"), "{e}");
    assert!(m.plates().is_empty());
}

#[test]
fn red_former_format_seat_check_refused() {
    let n = node();
    let mut m = RestoreModel::new();
    // Five groups of four digits: the form of kit notes printed before the current check.
    let former = "52f7710efc8c50c5:@0=sc:c400-b6d1-75c8-f0f0-9bec";
    let e = m.scan_public_records(&n, former).unwrap_err();
    assert!(e.contains("Former-format"), "{e}");
    assert!(m.seat_check_values().is_empty());
}

#[test]
fn red_key_parts_with_two_part_counts_refused() {
    use mk_codec::string_layer::{
        StringLayerHeader, decode, decode_string, encode_with_chunk_set_id,
    };
    let n = node();
    let mut m = RestoreModel::new();
    let original = PLATE0.split_whitespace().next().unwrap();
    let header = StringLayerHeader::from_5bit_symbols(decode_string(original).unwrap().data())
        .unwrap()
        .0;
    let StringLayerHeader::Chunked {
        chunk_set_id,
        total_chunks,
        ..
    } = header
    else {
        panic!("fixture must have two parts")
    };
    // The same key group id, carrying more policy stubs, so framed in more parts.
    let mut longer = decode(&PLATE0.split_whitespace().collect::<Vec<_>>()).unwrap();
    longer
        .policy_id_stubs
        .extend((1..=8u8).map(|b| [b, b, b, b]));
    let longer = encode_with_chunk_set_id(&longer, chunk_set_id).unwrap();
    assert_ne!(
        longer.len(),
        usize::from(total_chunks),
        "fixture needs another part count"
    );
    m.scan_public_records(&n, original).unwrap();
    let e = m.scan_public_records(&n, &longer[0]).unwrap_err();
    assert!(e.contains("Conflicting part counts"), "{e}");
    assert_eq!(m.plate_values(), [original]);
}

#[test]
fn red_card_parts_of_another_wallet_refused() {
    let n = node();
    let mut m = RestoreModel::new();
    let mine = chunks_of(CARD, 2);
    let other = chunks_of(OTHER_CARD, 2);
    m.scan_public_records(&n, &mine[0]).unwrap();
    let e = m.scan_public_records(&n, &other[1]).unwrap_err();
    assert!(e.contains("different group"), "{e}");
    assert_eq!(m.card_values(), [mine[0].clone()]);
}

/// R3's panel numbers the parts of a card that has several (MOH R-48).
#[test]
fn moh_p_r3_panel_names_missing_card_part() {
    let n = node();
    let mut m = RestoreModel::new();
    let mine = chunks_of(CARD, 2);
    let line = m.scan_public_records(&n, &mine[1]).unwrap();
    assert!(line.contains("code 2 (Wallet card, part 1 of 2)"), "{line}");
    assert!(
        !line.contains("code 3 (Wallet card, part 2 of 2)"),
        "{line}"
    );
}

#[test]
fn a_card_alone_does_not_establish_the_network() {
    for network in [mr_codec::Network::Signet, mr_codec::Network::Main] {
        assert!(mr_codec::card::decode_string(CARD, network).is_ok());
    }
    let testnet = Node::new(Network::testnet4(), "/unused-cookie".into());
    let mut model = RestoreModel::new();
    model.scan_public_records(&testnet, CARD).unwrap();
    let error = model
        .scan_public_records(
            &testnet,
            "wallet birth: signet 301234 2026-12-14 Owner and Heir",
        )
        .unwrap_err();
    assert!(
        error.contains("signet") && error.contains("testnet4"),
        "{error}"
    );
}

#[test]
fn repeated_birth_lines_share_the_scan_record_budget() {
    let n = node();
    let line = "wallet birth: signet 301234 2026-12-14 Owner and Heir\n";
    let mut m = RestoreModel::new();
    assert!(m.scan_public_records(&n, &line.repeat(2048)).is_ok());
    assert!(m.scan_public_records(&n, &line.repeat(2049)).is_err());
}

/// Create's finish holds the lists read only, and every way out gives the holder's own back open:
/// after a refused finish (its note shows), after a second hold of the same card, and after a clear.
#[test]
fn rw146_every_way_out_of_the_hold_opens_the_lists() {
    let n = node();
    for (way, note) in [("release", true), ("release", false), ("clear", false)] {
        let mut m = RestoreModel::new();
        let i = m.add_plate();
        m.edit_plate(i, PLATE0);
        for _ in 0..2 {
            m.hold(refugium_view::restore::HeldInputs {
                card: vec![CARD.into()],
                digest: String::new(),
                plates: vec![support::PLATE1.into()],
                seat_checks: vec![SC1.into()],
                born: None,
            });
        }
        if note {
            m.set_finish_note(Some("refused".into()));
        }
        assert_eq!(
            (m.add_plate(), m.add_seat_check()),
            (usize::MAX, usize::MAX)
        );
        assert!(!m.edit_plate(0, PLATE0) && !m.edit_plate(usize::MAX, PLATE0));
        assert!(!m.edit_seat_check(0, SC0) && !m.edit_seat_check(usize::MAX, SC0));
        assert!(m.scan_public_records(&n, SC0).is_err());
        assert_eq!(m.plates()[0].text(), support::PLATE1);
        assert_eq!(m.seat_checks()[0].text(), SC1);
        if way == "clear" {
            m.clear();
            assert_eq!((m.add_plate(), m.add_seat_check()), (0, 0), "{way}");
        } else {
            m.release_held();
            assert_eq!(m.plates()[0].text(), PLATE0);
            assert_eq!((m.add_plate(), m.add_seat_check()), (1, 0), "{way}");
        }
        assert_eq!(m.finish_note(), None, "{way}");
    }
}
