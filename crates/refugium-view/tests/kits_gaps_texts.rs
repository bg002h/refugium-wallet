//! Rows of the kits gaps that test a new function of the page's model.
#![allow(clippy::unwrap_used, clippy::expect_used)]
mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}
use refugium_view::kits::moves::Move;
use refugium_view::kits::people::{NamesNeed, from_names, name_refusal, request_name, seeds};
use refugium_view::kits::record::{Form, GoneHow};
use refugium_view::kits::{Missing, missing_text};
use support::kits::*;

fn miss(
    seat: u8,
    letter: char,
    name: Option<&str>,
    shared: bool,
    key: bool,
    check: bool,
) -> Missing {
    Missing {
        seat,
        letter,
        name: name.map(str::to_owned),
        shared,
        key,
        check,
    }
}

#[test]
fn kits_missing_list() {
    let got = missing_text(&[
        miss(1, 'E', None, false, true, true),
        miss(2, 'F', Some("bob"), false, true, false),
        miss(5, 'A', Some("ann"), true, false, true),
        miss(6, 'A', None, true, true, true),
    ]);
    assert_eq!(
        got,
        "Kits need everyone's public key and check number. Missing: SEED E: key, check number; SEED F (bob): key; SEED A, seat @5 (ann): check number; SEED A, seat @6: key, check number. Open Restore and add them from your key plates or your kit notes."
    );
}

#[test]
fn kits_name_refused() {
    for name in [
        "bacon flag gas slice summer they",
        "xprv123456789012345678901234",
    ] {
        assert!(name_refusal(name).is_some());
    }
    assert_eq!(name_refusal("bacon flag gas slice summer"), None);
    for ok in [
        "Bob",
        "O'Brien-Ray, Jr. (2_x)",
        "O\u{2019}Neil",
        "\u{410}\u{43d}\u{43d}\u{430}",
        " Bob ",
        "",
        &"x".repeat(64),
    ] {
        assert_eq!(name_refusal(ok), None, "{ok}");
    }
    let sign = |c: &str| {
        Some(format!(
            "A name here can have letters, digits, spaces and these signs: . , ' - \u{2019} _ ( ). Take out {c}."
        ))
    };
    assert_eq!(name_refusal("Bob & Sue"), sign("&"));
    assert_eq!(name_refusal("al/ice"), sign("/"));
    assert_eq!(
        name_refusal(&"x".repeat(65)).as_deref(),
        Some("A name here has at most 64 characters. This one has 65.")
    );
    // Every name the check takes, the request's reader takes, and the other way round.
    for c in (0u32..0x3000)
        .filter_map(char::from_u32)
        .filter(|c| !c.is_whitespace() && !c.is_control())
    {
        let name = format!("a{c}b");
        let text = format!(
            "refugium-kit-request 1\nrequest {}\nnetwork signet\nset 7158f72c1db9fe83\ncard 55b66637ab9baa9d\nseeds 1\nseed F {name}\nkey @2 0d9dbf98 m/270028'/1'/2' tpubDCytpUXawMApMn6CTyFkqrfhgR24YfgzRrChqX4LDAq99PpEEand4c7PMgtWMQVJHLgA48bjBd7qzqAH37SYCKaJXCgXzrChCdmwM7CwZkE\nend\n",
            "0".repeat(32)
        );
        let taken = mr_codec::sitting::kit_files::read_request(text.as_bytes()).is_ok();
        assert_eq!(name_refusal(&name).is_none(), taken, "{c:?}");
    }
    assert_eq!(request_name("al/ice&co"), "al-ice-co");
    assert_eq!(request_name(&"x".repeat(70)).len(), 64);
    // At KP-04 the seed with the refused name is pointed at; nobody is made.
    let s = seeds(&['F', 'C'], &[None, None]);
    let names = refugium_view::kits::people::Names {
        by_seat: [(0, "Bob".to_owned()), (1, "C&A".to_owned())].into(),
        ..Default::default()
    };
    assert_eq!(
        from_names(&names, &s, &Default::default()),
        Err(NamesNeed::Refused(1, sign("&").unwrap()))
    );
}

#[test]
fn kits_seed_by_known_fingerprints() {
    let fp = |s: &str| Some(s.parse().unwrap());
    let of = |l: &[char], f: &[_]| seeds(l, f).into_iter().map(|s| s.seats).collect::<Vec<_>>();
    assert_eq!(of(&['A', 'A'], &[None, None]), [vec![0, 1]]);
    assert_eq!(of(&['A', 'A'], &[fp("00000001"), None]), [vec![0, 1]]);
    assert_eq!(
        of(&['A', 'A'], &[fp("00000001"), fp("00000001")]),
        [vec![0, 1]]
    );
    assert_eq!(
        of(&['A', 'A'], &[fp("00000001"), fp("00000002")]),
        [vec![0], vec![1]]
    );
    assert_eq!(of(&['A', 'B'], &[None, None]), [vec![0], vec![1]]);
}

#[test]
fn kits_print_list() {
    let m = family_model();
    let bob = who(&m, "bob");
    let (name, text) = m.print_list(bob).unwrap();
    assert_eq!(name, "refugium-kit-print-7158f72c-bob-2.txt");
    let cards = m.cards(bob);
    let mut want = String::from("bob: cards and keys, Refugium 7158f72c\n");
    for (k, (card, what)) in cards
        .iter()
        .zip([
            "the wallet card",
            "alice's key",
            "fay's key",
            "cara's key",
            "dan's key",
            "eve's key",
            "gus's key",
            "hal's key",
        ])
        .enumerate()
    {
        want += &format!("\nCARD {}/8: {what}\n{}\n", k + 1, card.strings.join("\n"));
    }
    assert_eq!(cards.len(), 8);
    assert_eq!(text, want);
    println!("{}", text.lines().take(24).collect::<Vec<_>>().join("\n"));
}

#[test]
fn kits_plans_for_whom() {
    let mut m = family_model();
    let all = m.plan_people();
    assert_eq!(all.len(), 8, "nobody's kit is made yet");
    let (bob, fay, cara, dan) = (
        who(&m, "bob"),
        who(&m, "fay"),
        who(&m, "cara"),
        who(&m, "dan"),
    );
    do_move(
        &mut m,
        Move::ChangeForm {
            person: bob,
            form: Form::Paper,
        },
    );
    do_move(
        &mut m,
        Move::OldBag {
            person: fay,
            sealed: true,
        },
    );
    do_move(
        &mut m,
        Move::Gone {
            person: cara,
            how: GoneHow::Lost,
        },
    );
    do_move(
        &mut m,
        Move::Brought {
            person: dan,
            seat: 4,
        },
    );
    let want: Vec<usize> = all
        .into_iter()
        .filter(|i| ![bob, fay, cara, dan].contains(i))
        .collect();
    assert_eq!(m.plan_people(), want);
    // Back to steel: a plan again.
    do_move(
        &mut m,
        Move::ChangeForm {
            person: bob,
            form: Form::Steel,
        },
    );
    assert!(m.plan_people().contains(&bob));
}

#[test]
fn kits_no_new_kit_button_after_moved() {
    use refugium_view::kits::record::Role;
    use refugium_view::kits::states::State;
    assert_eq!(
        State::Gone.button(Role::Heir, false),
        Some("Make a new kit")
    );
    assert_eq!(State::Gone.button(Role::Heir, true), None);
}
