//! The title line's words (agent-reports/architect-title-line-texts.md §1 to §5,
//! rows W1 to W7 of architect-title-line-s1.md): a refuge's shape in words, the
//! disambiguator, the kit-note names, the member label's epoch and the shown and
//! spoken title lines.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod watch_support;

use mr_codec::Network;
use mr_codec::app::create::TEMPLATE_PRESETS;
use mr_codec::eval::{EpochAxis, Evaluator};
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
            "Owner, wait 65,535 blocks (409 to 501 days)",
        ),
        (
            "wsh(and_v(v:pk(@0),older(4194404)))",
            "Owner, wait 14 hours",
            "Owner, wait 14 hours",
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
            "2-of-2, wait 4,320 blocks (27 to 33 days)",
        ),
        (
            "wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(1)),or_i(and_v(v:pkh(@2),older(2)),and_v(v:pkh(@3),older(3))))))",
            "Owner and three heirs",
            "Owner and three heirs or emergency keys",
        ),
        (
            "wsh(or_i(and_v(v:pk(@0),older(65535)),and_v(v:pkh(@1),older(26280))))",
            "Owner, wait 65,535 blocks (409 to 501 days) and heir",
            "Owner, wait 65,535 blocks (409 to 501 days) and heir or emergency key",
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
