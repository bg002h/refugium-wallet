//! Rows of the kits gaps that need no new name (plan rows P-B37 on).
#![allow(clippy::unwrap_used, clippy::expect_used)]
mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}
use std::collections::BTreeMap;

use miniscript::bitcoin::bip32::{DerivationPath, Fingerprint, Xpub};
use mr_codec::Network;
use refugium_view::kits::people::{Names, NamesNeed};
use refugium_view::kits::{KitsModel, OpenKits};
use refugium_view::saveload::format::Record;
use support::kits::*;

/// What `mr upgrade` printed for a shared path (public test seeds, signet).
const KEYED: &str = include_str!("fixtures/kits_gaps/keyed_no_fp.txt");
/// A kit of an older `mr`, with a holder name that `mr` refuses today: it must stay readable.
const SHARED_LETTER: &str = include_str!("fixtures/kits_gaps/shared_letter.txt");
const KEYS: &str = include_str!("fixtures/kits_gaps/keys.txt");

/// One wallet as Restore holds it.
struct Held {
    card: Vec<String>,
    /// Plates without a label; `with` fingerprint or as `--privacy-preserving` makes them.
    plates: Vec<String>,
    checks: Vec<String>,
}

fn held(print: &str, with: bool) -> Held {
    let mut card: Vec<String> = print
        .lines()
        .filter_map(|l| l.strip_prefix("  "))
        .filter(|l| l.starts_with("mr1"))
        .map(str::to_owned)
        .collect();
    let mut seen = Vec::new();
    card.retain(|c| {
        !seen.contains(c) && {
            seen.push(c.clone());
            true
        }
    });
    let decoded = mr_codec::chunked::decode_strings(&card, Network::Signet).unwrap();
    let (mut held, mut xs) = (vec![], vec![]);
    for line in KEYS.lines() {
        // `@0 [fp/path]xpub`
        let (origin, xpub) = line.split_once('[').unwrap().1.split_once(']').unwrap();
        let (fp, path) = origin.split_once('/').unwrap();
        let x: Xpub = xpub.parse().unwrap();
        let path: DerivationPath = path.parse().unwrap();
        let fp: Fingerprint = fp.parse().unwrap();
        held.push((with.then_some(fp), path));
        xs.push(x);
    }
    // Each plate names the wallet that all the keys make.
    let ties =
        mr_codec::ties::CardTies::of_card_with(&decoded, &|i| xs.get(usize::from(i)).copied())
            .unwrap();
    let plates: Vec<String> = (0u8..)
        .zip(held.into_iter().zip(&xs))
        .map(|(i, ((fp, path), x))| {
            let k = mk_codec::KeyCard::new(ties.for_seat(i), fp, path, *x);
            mk_codec::encode(&k).unwrap().join(" ")
        })
        .collect();
    let id = decoded.set_id();
    let checks = (0..xs.len())
        .map(|i| {
            let sc = mr_codec::render::seat_check_xpubs(id.as_bytes(), i as u8, &xs);
            format!("{}:@{i}={sc}", id.to_hex())
        })
        .collect();
    Held {
        card,
        plates,
        checks,
    }
}

fn records(h: &Held, notes: Option<String>) -> Vec<Record> {
    let digest = mr_codec::chunked::decode_strings(&h.card, Network::Signet)
        .unwrap()
        .digest()
        .to_hex();
    let mut v = vec![
        record(CARD_TEXT, h.card.join("\n")),
        record(CARD_DIGEST, digest),
        record(NETWORK, "signet"),
    ];
    v.extend(h.plates.iter().map(|p| record(PLATE, p.clone())));
    v.extend(h.checks.iter().map(|c| record(SEAT_CHECK, c.clone())));
    v.extend(notes.map(|n| record(KIT_NOTES, n)));
    v
}

fn names(of: &[(u8, &str)]) -> Names {
    Names {
        by_seat: of
            .iter()
            .map(|(s, n)| (*s, (*n).to_owned()))
            .collect::<BTreeMap<_, _>>(),
        owner: 0,
        one_person: Default::default(),
    }
}

fn seats(m: &KitsModel) -> Vec<(String, Vec<u8>)> {
    m.people()
        .iter()
        .map(|p| (p.name.clone(), p.seats().into_iter().collect()))
        .collect()
}

/// Restore's Check: verify, then export (restore/check.rs).
fn restore_check(h: &Held) -> (i32, i32, usize) {
    use mr_codec::api::{
        self, ExportRequest, KeyRequest, ScriptedIo, SeatCheckRequest, VerifyRequest,
    };
    let (card, keys, checks) = (h.card.clone(), h.plates.clone(), h.checks.clone());
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            let net = Network::Signet;
            let sc: Vec<_> = checks
                .iter()
                .map(|c| mr_codec::seatcheck::parse(c).unwrap())
                .collect();
            let mut v = VerifyRequest::default();
            v.card = card.clone();
            v.keys = KeyRequest {
                keys: keys.clone(),
                ..Default::default()
            };
            v.seat_checks = SeatCheckRequest {
                seat_check: sc.clone(),
            };
            let a = api::verify(v, net, &mut ScriptedIo::new("")).code();
            let e = ExportRequest {
                card,
                keys: KeyRequest {
                    keys,
                    ..Default::default()
                },
                seat_checks: SeatCheckRequest { seat_check: sc },
                height: Some(331_300),
                time: Some(1_797_805_524),
                ..Default::default()
            };
            let x = api::export(e, net, &mut ScriptedIo::new(""));
            let n = x.result.as_ref().map(|(_, d)| d.len()).unwrap_or(0);
            (i32::from(a), i32::from(x.code()), n)
        })
        .unwrap()
        .join()
        .unwrap()
}

const ABC: [(u8, &str); 3] = [(0, "ann"), (1, "ben"), (2, "cas")];

#[test]
fn kits_unlabelled_key_by_check_number() {
    let mut h = held(KEYED, false);
    assert_eq!(restore_check(&h), (0, 0, 2), "Restore's Check passes");
    let open = |h: &Held| KitsModel::open(&records(h, None), seams(), Some(&names(&ABC)), false);
    let m = open(&h).unwrap_or_else(|e| panic!("{e:?}"));
    // Each person's kit holds the two other keys, at their own seats.
    for (i, p) in m.people().iter().enumerate() {
        let own = p.lowest_seat();
        for c in m.cards(i).iter().skip(1) {
            let seat = c.seat.unwrap();
            assert_ne!(seat, own);
            assert_eq!(c.strings.join(" "), h.plates[usize::from(seat)]);
        }
    }
    // The plates in another order: the same seats.
    let first = h.plates.clone();
    h.plates.rotate_left(1);
    let n = open(&h).unwrap_or_else(|e| panic!("{e:?}"));
    for i in 0..3 {
        assert_eq!(m.cards(i), n.cards(i));
    }
    // As Restore's Check takes them: the plates in capitals, the check numbers without the
    // set id. Each key is cleaned before it is seated, and the same seats come out.
    let typed = h.checks.clone();
    for c in &mut h.checks {
        let (set, rest) = c.split_once(':').unwrap();
        assert!(set.len() == 16 && rest.starts_with('@'), "{c}");
        *c = rest.to_owned();
    }
    h.plates = first.iter().map(|p| p.to_uppercase()).collect();
    let t = open(&h).unwrap_or_else(|e| panic!("{e:?}"));
    for i in 0..3 {
        assert_eq!(m.cards(i), t.cards(i));
    }
    h.checks = typed;
    // One check number short: its key is seated by nothing, not by what is left over.
    h.plates = first;
    h.checks.remove(1);
    let Err(OpenKits::Missing(miss)) = open(&h) else {
        panic!("opened")
    };
    let miss: Vec<_> = miss.iter().map(|m| (m.seat, m.key, m.check)).collect();
    assert_eq!(miss, [(1, true, true)]);
}

#[test]
fn kits_one_letter_one_seed_unless_shown() {
    // The card says its three seats' letters; ask people through the page.
    let mut h = held(SHARED_LETTER, false);
    let need = |h: &Held| match KitsModel::open(&records(h, None), seams(), None, false) {
        Err(OpenKits::Names {
            need: NamesNeed::Missing,
            seeds,
        }) => seeds
            .iter()
            .map(|s| (s.letter, s.seats.clone()))
            .collect::<Vec<_>>(),
        Err(e) => panic!("{e:?}"),
        Ok(_) => panic!("opened"),
    };
    let two = vec![('A', vec![0]), ('A', vec![1]), ('C', vec![2])];
    // The plates show no fingerprint, the card does: two seeds.
    for (i, p) in h.plates.iter_mut().enumerate() {
        *p = format!("@{i}={p}");
    }
    assert_eq!(need(&h), two);
    // The plates show them too.
    assert_eq!(need(&held(SHARED_LETTER, true)), two);
}

#[test]
fn kits_shared_letter_named_by_notes() {
    let h = held(SHARED_LETTER, true);
    let m = KitsModel::open(
        &records(&h, Some(SHARED_LETTER.into())),
        seams(),
        None,
        false,
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(
        seats(&m),
        [
            ("bob".to_owned(), vec![1]),
            ("cara".into(), vec![2]),
            ("al/ice&co".into(), vec![0])
        ]
    );
    // A name of the notes that the request does not take: written with `-`, kept on the page.
    let text = m.request().expect("a request").to_text();
    assert!(text.contains("\nseed A al-ice-co\n"), "{text}");
    assert!(text.contains("\nseed A bob\n"), "{text}");
}

#[test]
fn kits_shared_letter_kept_in_record() {
    use refugium_view::kits::moves::Move;
    use refugium_view::kits::record::Keep;
    let h = held(SHARED_LETTER, true);
    let mut r = records(&h, None);
    let mut m = KitsModel::open(&r, seams(), Some(&names(&ABC)), false).unwrap();
    do_move(&mut m, Move::Keep(Keep::Later));
    let want = seats(&m);
    r.push(record(0x0013, m.record().to_bytes()));
    // The names are not asked again.
    let again = KitsModel::open(&r, seams(), None, false).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(seats(&again), want);
    assert_eq!(want.len(), 3);
}

#[test]
fn kits_new_kit_not_after_moved() {
    use refugium_view::kits::moves::{Move, Refusal};
    use refugium_view::kits::record::GoneHow;
    for how in [GoneHow::Lost, GoneHow::Destroyed] {
        let mut m = family_model();
        let person = who(&m, "bob");
        do_move(&mut m, Move::Gone { person, how });
        let mut before = family_model();
        do_move(&mut before, Move::Gone { person, how });
        let got = try_move(&mut before, &Move::NewKit { person });
        assert_eq!(got.is_ok(), how == GoneHow::Destroyed, "{got:?}");
        do_move(&mut m, Move::Moved);
        let bytes = m.record().to_bytes();
        assert_eq!(
            try_move(&mut m, &Move::NewKit { person }),
            Err(Refusal::NoMove),
            "{how:?}"
        );
        assert_eq!(m.record().to_bytes(), bytes);
    }
}

#[test]
fn kits_check_file_after_the_kit_is_closed() {
    use refugium_view::kits::moves::Move;
    use refugium_view::kits::record::{GivenWord, GoneHow, Pack};
    let dir = scratch("kits_check_file_after_the_kit_is_closed");
    let mut m = family_model();
    let request = save_request(&mut m, &dir);
    let person = who(&m, "bob");
    let file = check_file(&m, &request, 'F', 2).to_text();
    check_seed(&mut m, &request, 'F', 2);
    tick_all(&mut m, person);
    do_move(&mut m, Move::PageMade { person });
    let says = |m: &KitsModel| {
        let before = m.record().to_bytes();
        let text = m.read_check(file.as_bytes()).unwrap_err().text();
        assert_eq!(m.record().to_bytes(), before);
        text
    };
    // Still open: the request is used up.
    assert!(
        says(&m).starts_with("This kit request is used up"),
        "{}",
        says(&m)
    );
    let want = |w: &str| {
        format!(
            "This check file is for SEED F, and bob's kit is {w}. Nothing was marked. An extra seed plate is a full secret. Destroy it, or use it for that person's kit."
        )
    };
    do_move(
        &mut m,
        Move::Packed {
            person,
            how: Pack::Bag,
            bag: "1".into(),
        },
    );
    assert_eq!(says(&m), want("packed"));
    do_move(
        &mut m,
        Move::Given {
            person,
            word: GivenWord::Title,
        },
    );
    assert_eq!(says(&m), want("given"));
    do_move(&mut m, Move::Moved);
    // No kit is made here any more, so the plate is of no use for one (KP-98).
    let destroy = |w: &str| {
        format!(
            "This check file is for SEED F, and bob's kit is {w}. Nothing was marked. An extra seed plate is a full secret. Destroy it."
        )
    };
    assert_eq!(says(&m), destroy("an old kit"));
    let mut m = family_model();
    let request = save_request(
        &mut m,
        &scratch("kits_check_file_after_the_kit_is_closed_2"),
    );
    let file = check_file(&m, &request, 'F', 2).to_text();
    do_move(
        &mut m,
        Move::Gone {
            person,
            how: GoneHow::Destroyed,
        },
    );
    let got = m.read_check(file.as_bytes()).unwrap_err().text();
    assert_eq!(got, want("gone"));
    do_move(&mut m, Move::Moved);
    let got = m.read_check(file.as_bytes()).unwrap_err().text();
    assert_eq!(got, destroy("gone"));
}

#[test]
fn kits_card_too_long() {
    let m = family_model();
    let got = m.plans(who(&m, "bob"), 1, 32_734).unwrap_err();
    assert_eq!(
        got,
        "bob's kit has a card that is too long for one load of the SeedHammer, so no file was saved for it. Choose Print bob's cards and keys instead: they are checked here in the same way."
    );
}
