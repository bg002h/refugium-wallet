//! The title line's words (agent-reports/architect-title-line-texts.md §1 to §5,
//! rows W1 to W7 of architect-title-line-s1.md): a refuge's shape in words, the
//! disambiguator, the kit-note names, the member label's epoch and the shown and
//! spoken title lines.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod watch_support;

use mr_codec::Network;
use mr_codec::app::common::read_card_any_network;
use mr_codec::app::create::TEMPLATE_PRESETS;
use mr_codec::eval::{EpochAxis, Evaluator};
use mr_codec::paths::Quorum;
use mr_codec::template::{Keys, parse_template};
use refugium_view::balance::title::{
    kit_note_names, member_of, refuge_titles, shape_words, title_line, title_spoken,
};
use refugium_view::create::CARD_TITLES;
use watch_support::{big, descriptors};

/// `shape_words` of `template`, with the holder's roles known or not.
fn words(template: &str, roles_known: bool) -> String {
    let template = template.to_owned();
    big(move || {
        let tp = parse_template(&template, Keys::Synthetic, Network::Testnet).unwrap();
        let axis = EpochAxis {
            delta_height: template.contains("after(").then_some(52560),
            delta_time: None,
            anchor_height: None,
            anchor_time: None,
        };
        let ev = Evaluator::new(&tp.descriptor, axis, vec![]).unwrap();
        shape_words(&ev, roles_known)
    })
}

fn nested_heirs(n: usize) -> String {
    let mut inner = format!("and_v(v:pkh(@{n}),older({n}))");
    for i in (1..n).rev() {
        inner = format!("or_i(and_v(v:pkh(@{i}),older({i})),{inner})");
    }
    format!("wsh(or_d(pk(@0),{inner}))")
}

#[test]
fn shape_words_of_the_presets() {
    for (i, (name, template, _)) in TEMPLATE_PRESETS.iter().enumerate() {
        assert_eq!(
            words(template, true),
            CARD_TITLES[i / 2],
            "{name}, roles known"
        );
    }
    let unknown = [
        "Owner and heir or emergency key",
        "2-of-3 and heir or emergency key",
        "3-of-5 and two heirs or emergency keys",
    ];
    for (i, (name, template, _)) in TEMPLATE_PRESETS.iter().enumerate() {
        assert_eq!(
            words(template, false),
            unknown[i / 2],
            "{name}, roles unknown"
        );
    }
}

#[test]
fn shape_words_table() {
    // (template, roles known, roles unknown)
    let rows: [(&str, &str, &str); 12] = [
        (
            "wsh(and_v(v:pk(@0),older(65535)))",
            "Owner, wait 65,535 blocks (409 to 501 days)",
            "Locked at first, one way to spend",
        ),
        (
            "wsh(and_v(v:pk(@0),older(4194404)))",
            "Owner, wait 14 hours",
            "Locked at first, one way to spend",
        ),
        ("wsh(pk(@0))", "Owner", "Owner"),
        ("wsh(multi(2,@0,@1,@2))", "2-of-3", "2-of-3"),
        (
            "wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(26280)),and_v(v:pkh(@2),older(61215)))))",
            "Owner and two heirs",
            "Owner and two heirs or emergency keys",
        ),
        (
            "wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(26280)),and_v(v:multi(2,@2,@3),older(1000)))))",
            "Owner, 2-of-2 and heir",
            "Owner, 2-of-2 and heir or emergency key",
        ),
        (
            "wsh(and_v(v:multi(2,@0,@1),older(4320)))",
            "2-of-2, wait 4,320 blocks (27 to 33 days)",
            "Locked at first, one way to spend",
        ),
        (
            "wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(1)),or_i(and_v(v:pkh(@2),older(2)),and_v(v:pkh(@3),older(3))))))",
            "Owner and three heirs",
            "Owner and three heirs or emergency keys",
        ),
        (
            "wsh(or_i(and_v(v:pk(@0),older(65535)),and_v(v:pkh(@1),older(26280))))",
            "Owner, wait 65,535 blocks (409 to 501 days) and heir",
            "Locked at first, two ways to spend",
        ),
        (
            "wsh(or_d(multi(2,@0,@1,@2),and_v(v:pkh(@3),older(26280))))",
            "2-of-3 and heir",
            "2-of-3 and heir or emergency key",
        ),
        (
            "wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(1)),and_v(v:pkh(@2),older(2)))))",
            "Owner and two heirs",
            "Owner and two heirs or emergency keys",
        ),
        (
            "nested",
            "Owner and 10 heirs",
            "Owner and 10 heirs or emergency keys",
        ),
    ];
    for (template, known, unknown) in rows {
        let t = if template == "nested" {
            nested_heirs(10)
        } else {
            template.to_owned()
        };
        assert_eq!(words(&t, true), known, "{t}, roles known");
        assert_eq!(words(&t, false), unknown, "{t}, roles unknown");
    }
}

/// The `big` card of the Kits fixtures (7 of 15 keys and one heir key) is past
/// mr's cap of signing sets, so its first path is read as a group.
#[test]
fn shape_words_past_cap_of_the_big_card() {
    let card: Vec<String> = include_str!("goldens/kits/big.create.txt")
        .lines()
        .skip_while(|l| !(l.starts_with("card (") && l.ends_with("chunks):")))
        .skip(1)
        .take_while(|l| l.trim_start().starts_with("mr1"))
        .map(|l| l.trim().to_owned())
        .collect();
    big(move || {
        let c = read_card_any_network(&card, Network::Signet).unwrap();
        let shape = c.shape(0).unwrap();
        let ev = shape.evaluator();
        assert!(matches!(
            ev.member_key_sets(0, 0).unwrap()[0].1,
            Quorum::Groups { .. }
        ));
        assert_eq!(shape_words(ev, true), "7-of-15 and heir");
        assert_eq!(shape_words(ev, false), "7-of-15 and heir or emergency key");
    });
}

/// Past the cap the number needed is the seats every set needs and each group's
/// number.
#[test]
fn shape_words_past_cap_table() {
    let keys = |from: usize, to: usize| {
        (from..=to)
            .map(|i| format!("@{i}"))
            .collect::<Vec<_>>()
            .join(",")
    };
    let rows = [
        // One seat every set needs, and one group.
        (
            format!("wsh(and_v(v:pk(@0),multi(7,{})))", keys(1, 15)),
            "8-of-16",
        ),
        // Two groups.
        (
            format!(
                "wsh(and_v(v:multi(2,{}),multi(7,{})))",
                keys(0, 2),
                keys(3, 17)
            ),
            "9-of-18",
        ),
        // A later path.
        (
            format!(
                "wsh(or_d(pk(@0),and_v(v:multi(7,{}),older(1000))))",
                keys(1, 15)
            ),
            "Owner and 7-of-15",
        ),
    ];
    for (template, want) in rows {
        assert_eq!(words(&template, true), want, "{template}");
    }
}

/// An all-of `thresh` of one `multi(1, …)` of each size in `sizes`, its keys
/// from `@from`: as many signing sets as the sizes' product, and no k-of form
/// (the `thresh` has children that are not single keys).
fn one_of_each(sizes: &[usize], from: usize) -> String {
    let mut next = from;
    let children: Vec<String> = sizes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let keys: Vec<String> = (next..next + n).map(|k| format!("@{k}")).collect();
            next += n;
            let wrap = if i == 0 { "" } else { "a:" };
            format!("{wrap}multi(1,{})", keys.join(","))
        })
        .collect();
    format!("thresh({},{})", sizes.len(), children.join(","))
}

/// Each path's quorum of `template` as mr reads it: "sets <count>", "groups"
/// or "over".
fn quorums(template: &str) -> Vec<String> {
    let template = template.to_owned();
    big(move || {
        let tp = parse_template(&template, Keys::Synthetic, Network::Testnet).unwrap();
        let axis = EpochAxis {
            delta_height: None,
            delta_time: None,
            anchor_height: None,
            anchor_time: None,
        };
        let ev = Evaluator::new(&tp.descriptor, axis, vec![]).unwrap();
        ev.member_key_sets(0, 0)
            .unwrap()
            .iter()
            .map(|(_, q)| match q {
                Quorum::Sets(s) => format!("sets {}", s.len()),
                Quorum::Groups { .. } => "groups".to_owned(),
                Quorum::Over => "over".to_owned(),
            })
            .collect()
    })
}

/// Under and at the cap of 4,096 signing sets the number needed is printed;
/// over it, with no k-of form, the path is "<n> keys" (RW362-W1).
#[test]
fn shape_words_cap_edges() {
    let rows: [(&[usize], &str, &str); 3] = [
        // 3 * 3 * 5 * 7 * 13 = 4,095.
        (&[3, 3, 5, 7, 13], "sets 4095", "5-of-31"),
        // 4^6 = 4,096.
        (&[4, 4, 4, 4, 4, 4], "sets 4096", "6-of-24"),
        // 4 * 3 * 7 * 7 * 7 = 4,116.
        (&[4, 3, 7, 7, 7], "over", "28 keys"),
    ];
    for (sizes, quorum, want) in rows {
        let t = format!("wsh({})", one_of_each(sizes, 0));
        assert_eq!(quorums(&t), [quorum], "{t}");
        assert_eq!(words(&t, true), want, "{t}");
        assert_eq!(words(&t, false), want, "{t}");
    }
}

/// A path with no known number needed is "<n> keys" as the lead path, with its
/// wait, and as a later path.
#[test]
fn shape_words_over_lead_and_later() {
    let over = one_of_each(&[4, 3, 7, 7, 7], 0);
    let t = format!("wsh(or_d({over},and_v(v:pkh(@28),older(26280))))");
    assert_eq!(quorums(&t), ["over", "sets 1"], "{t}");
    assert_eq!(words(&t, true), "28 keys and heir", "{t}");

    let t = format!("wsh(and_v(v:{over},older(4320)))");
    assert_eq!(quorums(&t), ["over"], "{t}");
    assert_eq!(
        words(&t, true),
        "28 keys, wait 4,320 blocks (27 to 33 days)",
        "{t}"
    );

    let later = one_of_each(&[4, 3, 7, 7, 7], 1);
    let t = format!("wsh(or_d(pk(@0),and_v(v:{later},older(1000))))");
    assert_eq!(quorums(&t), ["sets 1", "over"], "{t}");
    assert_eq!(words(&t, true), "Owner and 28 keys", "{t}");
}

/// A path every key of which signs still says so, beside a path over the cap.
#[test]
fn shape_words_all_of_beside_over() {
    let over = one_of_each(&[4, 3, 7, 7, 7], 2);
    let t = format!("wsh(or_d(multi(2,@0,@1),and_v(v:{over},older(1000))))");
    assert_eq!(quorums(&t), ["sets 1", "over"], "{t}");
    assert_eq!(words(&t, true), "2-of-2 and 28 keys", "{t}");

    let t = "wsh(thresh(2,pk(@0),a:multi(2,@1,@2)))";
    assert_eq!(quorums(t), ["sets 1"], "{t}");
    assert_eq!(words(t, true), "3-of-3", "{t}");
}

#[test]
fn refuge_titles_disambiguate() {
    let none = |n: usize| vec![None; n];
    let w = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        refuge_titles(
            &none(3),
            &w(&[
                "Owner and heir or emergency key",
                "Owner and heir or emergency key",
                "2-of-3 and heir or emergency key"
            ])
        ),
        [
            "Owner and heir or emergency key",
            "Owner and heir or emergency key 2",
            "2-of-3 and heir or emergency key"
        ]
    );
    assert_eq!(
        refuge_titles(
            &[Some("Everyday".to_owned()), Some("Vault".to_owned())],
            &w(&["Owner and heir", "Owner and heir"])
        ),
        ["Everyday", "Vault"]
    );
}

#[test]
fn kit_notes_names() {
    let notes = "  refuge 0 \"Everyday\" (shape 0, id 3f2a9c01): 1 spending path\n  refuge 1 (shape 1, id 00c0ffee): 2 spending paths\n  refuge 0 \"Everyday\" (shape 0, id 3f2a9c01): 1 spending path";
    assert_eq!(
        kit_note_names(notes, 2),
        [Some("Everyday".to_owned()), None]
    );
    // A refuge past the card's shapes is ignored.
    assert_eq!(kit_note_names(notes, 1), [Some("Everyday".to_owned())]);
}

#[test]
fn title_lines() {
    assert_eq!(title_line("Owner and heir", 2), "OWNER AND HEIR · Epoch II");
    assert_eq!(title_line("Owner and heir", 0), "OWNER AND HEIR · Origin");
    assert_eq!(title_spoken("Owner and heir", 2), "Owner and heir, Epoch 2");
    assert_eq!(
        title_spoken("Owner and heir", 0),
        "Owner and heir, Origin epoch"
    );
    let d = descriptors();
    assert_eq!(member_of(&d[4].label), Some((0, 2)));
    assert_eq!(member_of("chain 0"), None);
}

#[test]
fn lw_neutral_titles() {
    let one = "Locked at first, one way to spend";
    let two = "Locked at first, two ways to spend";
    let single = "wsh(and_v(v:pk(@0),after(400000)))";
    let pair = "wsh(or_i(and_v(v:pk(@0),after(400000)),and_v(v:pk(@1),after(500000))))";
    assert_eq!(words(single, false), one);
    assert_eq!(words(pair, false), two);
    assert_eq!(words(pair, true), "Owner and heir");
    assert_eq!(
        words(
            "tr(UNSPENDABLE(liana),and_v(v:pk(@0),after(400000)))",
            false
        ),
        "Owner"
    );
    assert_eq!(
        words("wsh(or_i(pk(@0),and_v(v:pk(@1),after(500000))))", false),
        "Owner and heir or emergency key"
    );
    assert_eq!(
        refuge_titles(
            &[None, None, Some("Savings".into())],
            &[words(pair, false), words(pair, false), words(single, false)]
        ),
        [two, "Locked at first, two ways to spend 2", "Savings"]
    );
}
