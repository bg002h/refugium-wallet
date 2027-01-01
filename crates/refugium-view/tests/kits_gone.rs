//! Spec 10: a kit that is gone, a broken seal, a kit in the wrong hands, new wallets. The
//! published test family (signet) and cards minted here from public test seeds.
#![allow(clippy::unwrap_used, clippy::expect_used)]
mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
    pub mod mint;
}
use std::collections::BTreeSet;

use refugium_node::node::Tip;
use refugium_view::dashboard::grid::{GridCoin, GridRead, GridWallet};
use refugium_view::kits::gone::{
    Held, Looked, Moved, amounts_of, blocks_for, danger_lines, held_of, kp_75, page_lines,
    question, refused_new_kit, somebody_else, still_held,
};
use refugium_view::kits::moves::{Move, Refusal};
use refugium_view::kits::record::{
    Given, GivenWord, Gone, GoneHow, Keep, KitsRecord, PersonState, Seal, Where,
};
use refugium_view::kits::states::{KitShape, State, state};
use refugium_view::kits::{KitsModel, NodeView};
use refugium_view::saveload::format::Record;
use support::kits::*;
use support::mint::*;

fn synced(height: u64, time: u64) -> NodeView {
    NodeView {
        state: "Synced".to_owned(),
        tip: Some(Tip {
            blocks: height,
            mediantime: time,
        }),
        coins: None,
    }
}

fn now() -> NodeView {
    synced(331_300, 1_797_805_524)
}

fn off() -> NodeView {
    NodeView::default()
}

/// The setup with its stored record changed by `f`.
fn with(records: &[Record], f: impl FnOnce(&mut Vec<PersonState>, &KitsModel)) -> Vec<Record> {
    let model = model_of(records);
    let mut stored: KitsRecord = model.record().clone();
    stored.keep = Some(Keep::Kits);
    f(&mut stored.people, &model);
    let mut out: Vec<Record> = records.iter().filter(|r| r.kind != KITS).cloned().collect();
    out.push(record(KITS, stored.to_bytes()));
    out
}

fn person<'a>(people: &'a mut [PersonState], name: &str) -> &'a mut PersonState {
    people.iter_mut().find(|p| p.name == name).expect(name)
}

fn given(p: &mut PersonState) {
    p.given = Some(Given {
        day: "2026-12-20".to_owned(),
        word: GivenWord::Title,
    });
}

fn gone(p: &mut PersonState, how: GoneHow) {
    given(p);
    p.gone = Some(Gone {
        day: "2026-12-21".to_owned(),
        how,
    });
}

/// The family with `name` changed by `f`.
fn family_with(name: &str, f: impl FnOnce(&mut PersonState)) -> Vec<Record> {
    with(&family_setup(), |people, _| f(person(people, name)))
}

/// The wallets' titles as the covers' goldens shorten them.
fn short(s: String) -> String {
    s.replace("Owner and heir or emergency key", "Solo with heir")
        .replace("2-of-3 and heir or emergency key", "Family 2of3")
        .replace("3-of-5 and two heirs or emergency keys", "Estate 3of5")
}

fn danger(records: &[Record], name: &str, node: &NodeView, coins: Option<&Held>) -> String {
    let model = model_of(records);
    let lines =
        danger_lines(records, &model, who(&model, name), node, coins).expect("the card is read");
    short(lines.join("\n"))
}

fn page(records: &[Record], name: &str) -> String {
    let model = model_of(records);
    short(page_lines(records, &model, who(&model, name), &now(), None).join("\n"))
}

/// Solo with heir, Family 2of3, Estate 3of5.
fn coins() -> Held {
    vec![
        Some(vec![]),
        Some(vec![]),
        Some(vec![(100_000, 65_535), (20_000, 70_000), (7, 10)]),
    ]
    .into()
}

/// A card with one wallet, made at `time`, with `name`'s kit lost.
fn lost_on(time: u64, template: &str, letters: &[char], roles: &[&str]) -> Vec<Record> {
    let records = minted(&create_at(
        time,
        template.to_owned(),
        letters.to_vec(),
        roles,
    ));
    with(&records, |people, _| {
        gone(person(people, "hal"), GoneHow::Lost)
    })
}

fn deep(f: impl FnOnce() + Send + 'static) {
    // Under the test's name: `scratch()` makes its folder from it.
    let name = std::thread::current().name().unwrap().to_owned();
    std::thread::Builder::new()
        .name(name)
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap();
}

/// A block and a date: whichever comes first, with a node and without.
#[test]
fn kits_danger_block_or_date() {
    deep(|| {
        let records = lost_on(
            1_797_805_524,
            "wsh(or_d(pk(@0),or_i(and_v(v:pk(@1),after(400000)),and_v(v:pk(@2),after(1830000000)))))",
            &['O', 'H', 'G'],
            &["ann=creator:O", "hal=heir:H,G"],
        );
        let off = danger(&records, "hal", &off(), None);
        assert!(
            off.contains("before block 400,000 or 28 December 2027, whichever comes first. "),
            "{off}"
        );
        assert!(off.ends_with("has come."), "{off}");
        let on = danger(&records, "hal", &now(), None);
        assert!(
            on.contains("before block 400,000, expected between "),
            "{on}"
        );
        assert!(
            on.contains(", or 28 December 2027, whichever comes first. "),
            "{on}"
        );
    });
}

/// P-B168: a line that names an amount is one wallet's own, whatever the amount; lines
/// without one are joined.
#[test]
fn kits_danger_equal_amounts() {
    deep(|| {
        let shapes = scratch("danger-equal-amounts").join("shapes.txt");
        std::fs::write(
            &shapes,
            "template wsh(or_d(pk(@0),and_v(v:pk(@1),older(4320))))\nslots none\n\n\
             template wsh(or_d(pk(@0),and_v(v:pk(@2),older(4320))))\nslots none\n",
        )
        .unwrap();
        let records = minted(&create_shapes(
            &shapes,
            vec!['O', 'H', 'G'],
            &["ann=creator:O", "hal=heir:H,G"],
        ));
        let records = with(&records, |people, _| {
            gone(person(people, "hal"), GoneHow::Lost)
        });
        for sum in [0, 100_000] {
            let held = vec![Some(vec![(sum, 5_000)]), Some(vec![(sum, 5_000)])];
            let said = danger(&records, "hal", &now(), Some(&held.into()));
            let lines: Vec<&str> = said.lines().collect();
            assert_eq!(lines.len(), 2, "{said}");
            let amount = format!("At risk now: 0.00{sum:06} sBTC.");
            assert!(lines.iter().all(|l| l.contains(&amount)), "{said}");
            assert_ne!(lines[0], lines[1]);
        }
        let said = danger(&records, "hal", &off(), None);
        assert_eq!(said.lines().count(), 1, "{said}");
    });
}

/// P-B176: of two waits in one path the longer one counts: that is when the person can spend.
#[test]
fn kits_yearly_two_waits_one_path() {
    deep(|| {
        let shapes = scratch("yearly-two-waits").join("shapes.txt");
        std::fs::write(
            &shapes,
            "template wsh(or_d(pk(@0),and_v(v:pk(@1),and_v(v:older(10000),older(60000)))))\n\
             slots none\n",
        )
        .unwrap();
        let records = minted(&create_shapes(
            &shapes,
            vec!['O', 'H'],
            &["ann=creator:O", "hal=heir:H"],
        ));
        let records = with(&records, |people, _| {
            let p = person(people, "hal");
            given(p);
            p.given.as_mut().unwrap().day = "2020-01-01".to_owned();
        });
        let model = model_of(&records);
        let said = model.yearly_look(&records, who(&model, "hal")).unwrap();
        assert!(said.contains("rested there for 375 days."), "{said}");
        assert!(!said.contains("62 days"), "{said}");

        // And what a gone kit can take says the same wait.
        let lost = with(&records, |people, _| {
            gone(person(people, "hal"), GoneHow::Lost)
        });
        let said = danger(&lost, "hal", &now(), None);
        let text = |blocks: i128| mr_codec::hot::blocks_wait_text(blocks);
        assert!(said.contains(&text(60_000)), "{said}");
        assert!(!said.contains(&text(10_000)), "{said}");
    });
}

/// What is said of a wallet when it cannot be worked out who could sign.
fn cannot_tell(wallets: &str) -> String {
    format!(
        "**Act today.** This program cannot tell what the seed can do in {wallets}. Treat it as \
         able to spend everything there now, and move the coins."
    )
}

/// P-B169: a card that cannot be read at all says the same of every wallet, then KP-75.
#[test]
fn kits_danger_card_not_read() {
    let records = family_with("hal", |p| gone(p, GoneHow::Lost));
    let model = model_of(&records);
    let hal = who(&model, "hal");
    let all = cannot_tell("Solo with heir, Family 2of3 and Estate 3of5");
    let said = |lines: Vec<String>| -> Vec<String> { lines.into_iter().map(short).collect() };

    let lines = said(page_lines(&[], &model, hal, &now(), None));
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert_eq!(lines[1], all);
    assert_eq!(lines[2], short(kp_75(&model)));

    let fay = who(&model, "fay");
    let lines = said(somebody_else(&[], &model, hal, fay, &now()).expect("lines"));
    assert_eq!(lines, [all, short(kp_75(&model))]);
}

/// With no node, a date the clock has passed has come.
#[test]
fn kits_danger_date_passed_without_a_node() {
    deep(|| {
        let date = lost_on(
            1_600_000_000,
            "wsh(or_d(pk(@0),and_v(v:pk(@1),after(1700000000))))",
            &['O', 'H'],
            &["ann=creator:O", "hal=heir:H"],
        );
        let text = danger(&date, "hal", &off(), None);
        assert!(
            text.starts_with("**Act today.** It can spend everything in "),
            "{text}"
        );
        let waits = lost_on(
            1_600_000_000,
            "wsh(or_d(pk(@0),and_v(v:pk(@1),and_v(v:after(1700000000),older(4320)))))",
            &['O', 'H'],
            &["ann=creator:O", "hal=heir:H"],
        );
        let text = danger(&waits, "hal", &off(), None);
        assert!(
            text.starts_with("**Act today.** It can spend, alone, any money that has rested"),
            "{text}"
        );
    });
}

/// Only bob and cara could sign: nobody there can fill Estate 3of5 with bob. It is said, first,
/// and the other wallet's line stays.
#[test]
fn kits_danger_wallet_without_an_answer() {
    let records = family_with("bob", |p| gone(p, GoneHow::Lost));
    let model = model_of(&records);
    let held = model.people()[who(&model, "bob")].seats();
    let people: Vec<_> = model
        .people()
        .iter()
        .filter(|p| p.name == "bob" || p.name == "cara")
        .cloned()
        .collect();
    let lines: Vec<String> = blocks_for(&records, &model, &now(), None, &held, &people)
        .expect("the card is read")
        .into_iter()
        .map(short)
        .collect();
    assert_eq!(
        lines,
        [
            "**Act today.** This program cannot tell what the seed can do in Estate 3of5. Treat \
             it as able to spend everything there now, and move the coins.",
            "It cannot spend alone. With one more of cara it can spend from Family 2of3. Make new \
             wallets without this seed and move the coins.",
        ]
    );
}

/// A list that does not cover every wallet says nothing about any of them.
#[test]
fn kits_danger_coins_not_covered() {
    let records = family_with("hal", |p| gone(p, GoneHow::Lost));
    let unknown = "At risk now: not known. Treat it as everything in Estate 3of5.";
    for held in [
        vec![Some(vec![])],
        vec![Some(vec![]), Some(vec![]), None],
        vec![None, None],
    ] {
        let text = danger(&records, "hal", &now(), Some(&held.clone().into()));
        assert!(text.contains(unknown), "{held:?}: {text}");
    }
    // Read, and empty: that is a number.
    let held = vec![Some(vec![]), Some(vec![]), Some(vec![])];
    let text = danger(&records, "hal", &now(), Some(&held.into()));
    assert!(text.contains("At risk now: 0.00000000 sBTC. "), "{text}");
}

/// A read of another setup says nothing; a wallet with no member in it is not read.
#[test]
fn kits_held_from_a_read() {
    let model = model_of(&family_setup());
    let coin = GridCoin {
        before: None,
        sats: 5,
        confirmations: 3,
        txid: String::new(),
        vout: 0,
        time: None,
    };
    let member = |k, coins| GridWallet {
        descriptor: String::new(),
        k,
        e: 0,
        s: 0,
        label: String::new(),
        coins,
    };
    let mut read = GridRead {
        set_id: model.record().set.clone(),
        wallets: vec![
            member(0, vec![]),
            member(2, vec![coin.clone()]),
            member(2, vec![coin]),
        ],
        ..GridRead::default()
    };
    assert_eq!(
        held_of(&model, &read).map(|held| held.amounts),
        Some(vec![Some(vec![]), None, Some(vec![(5, 3), (5, 3)])])
    );
    read.set_id = "another".to_owned();
    assert_eq!(held_of(&model, &read), None);
}

/// `moved` is stored on a read of every wallet, or with no node at all.
#[test]
fn kits_moved_needs_a_read() {
    let records = family_with("fay", |p| gone(p, GoneHow::Lost));
    let model = model_of(&records);
    let asked = |node: &NodeView, looked: Looked<'_>| still_held(&records, &model, node, looked);
    let failed = Moved::Unknown(vec![
        "The page could not be made. Nothing was saved. Close the Refugium, open it again and try \
         once more."
            .to_owned(),
    ]);
    assert_eq!(asked(&off(), Looked::NoNode), Moved::Store);
    assert_eq!(
        asked(&off(), Looked::Waits("Syncing")),
        Moved::Unknown(vec![
            "The page waits for a synced node (Node: Syncing). It says from when people can spend, \
             and that depends on where the coins are now."
                .to_owned()
        ])
    );
    assert_eq!(asked(&now(), Looked::Waits("Synced")), failed);
    for held in [
        vec![],
        vec![Some(vec![]), Some(vec![])],
        vec![Some(vec![]), None, Some(vec![])],
    ] {
        assert_eq!(
            asked(&now(), Looked::Coins(&held.clone().into())),
            failed,
            "{held:?}"
        );
    }
    let held: Held = vec![Some(vec![]), Some(vec![]), Some(vec![])].into();
    assert_eq!(asked(&now(), Looked::Coins(&held)), Moved::Store);
    // An incomplete read never stores: it says what it could not place.
    let rest = vec!["a line of Balance".to_owned()];
    assert_eq!(
        asked(&now(), Looked::Incomplete(&held, &rest)),
        Moved::Unknown(rest.clone())
    );
    assert_eq!(asked(&now(), Looked::Incomplete(&held, &[])), failed);
    // With coins in a wallet it says KP-86, also when another wallet has no entry.
    let held: Held = vec![None, Some(vec![(100_000, 3)]), Some(vec![])].into();
    let Moved::Holds(lines) = asked(&now(), Looked::Incomplete(&held, &rest)) else {
        panic!("not KP-86");
    };
    assert_eq!(lines.len(), 1);
    assert!(lines[0].ends_with(" still holds 0.00100000 sBTC. Move it first."));
}

/// The danger lines take no amount from an incomplete read.
#[test]
fn kits_danger_incomplete_read() {
    let records = family_with("hal", |p| gone(p, GoneHow::Lost));
    let model = model_of(&records);
    let hal = who(&model, "hal");
    let member = |k| GridWallet {
        descriptor: String::new(),
        k,
        e: 0,
        s: 0,
        label: String::new(),
        coins: vec![],
    };
    let mut read = GridRead {
        set_id: model.record().set.clone(),
        wallets: vec![member(0), member(1), member(2)],
        ..GridRead::default()
    };
    let said = |read: &GridRead| {
        let amounts = amounts_of(&model, read);
        let lines = danger_lines(&records, &model, hal, &now(), amounts.as_ref()).unwrap();
        lines.join("\n")
    };
    assert!(
        said(&read).contains("Treat it as everything in"),
        "{}",
        said(&read)
    );
    read.complete = true;
    assert!(
        !said(&read).contains("Treat it as everything in"),
        "{}",
        said(&read)
    );
}

#[test]
fn kits_danger_lines() {
    let lost = |name: &str| family_with(name, |p| gone(p, GoneHow::Lost));
    // Hal: a waiting time alone. The amount is the coins that are old enough.
    let hal = danger(&lost("hal"), "hal", &now(), Some(&coins()));
    assert_eq!(
        hal,
        "**Act today.** It can spend, alone, any money that has rested in Estate 3of5 for 65,535 \
         blocks (409 to 501 days). At risk now: 0.00120000 sBTC. Open Estate 3of5 and choose \
         Refresh the wait. Then make new wallets without this seed and move the coins. More \
         becomes at risk as it rests longer."
    );
    let hal = danger(&lost("hal"), "hal", &off(), None);
    assert!(
        hal.contains(
            "At risk now: not known, because no synced node is available. Treat it as everything in \
             Estate 3of5. Open"
        ),
        "{hal}"
    );
    // Fay: from a block. One line for the three wallets.
    let fay = danger(&lost("fay"), "fay", &now(), Some(&coins()));
    assert_eq!(
        fay,
        "It cannot spend from Solo with heir, Family 2of3 and Estate 3of5 alone before block \
         1,260,000, expected between September 2043 and July 2045. Make new wallets without \
         this seed and move the coins well before then."
    );
    let fay = danger(&lost("fay"), "fay", &off(), None);
    assert!(
        fay.ends_with(
            "before block 1,260,000. Make new wallets without this seed and move the coins well \
             before then. No synced node is available, so this program cannot see whether that block \
             has come."
        ),
        "{fay}"
    );
    // The height has passed.
    let late = synced(1_261_000, 2_356_000_000);
    let fay = danger(&lost("fay"), "fay", &late, None);
    assert!(
        fay.starts_with("**Act today.** It can spend everything in Solo with heir"),
        "{fay}"
    );
    // Coins of epochs 0 and 1: the lowest block of the two.
    let mut two = synced(1_250_000, 2_350_000_000);
    two.coins = Some(vec![BTreeSet::from([0, 1]); 3]);
    let fay = danger(&lost("fay"), "fay", &two, None);
    assert!(fay.contains("before block 1,260,000,"), "{fay}");
    // Bob: nothing alone.
    let bob = danger(&lost("bob"), "bob", &now(), Some(&coins()));
    assert_eq!(
        bob,
        "It cannot spend alone. With one more of cara and dan it can spend from Family 2of3. \
         Make new wallets without this seed and move the coins.\nIt cannot spend alone. With two \
         more of cara, dan, eve and gus it can spend from Estate 3of5. Make new wallets without \
         this seed and move the coins."
    );
    // Cara's kit was lost too: the two seeds count together.
    let both = with(&family_setup(), |people, _| {
        gone(person(people, "cara"), GoneHow::Lost);
        gone(person(people, "bob"), GoneHow::Lost);
    });
    let bob = danger(&both, "bob", &now(), Some(&coins()));
    assert!(
        bob.starts_with(
            "The seeds of cara may be in wrong hands too. The lines below count all of them \
             together.\n**Act today.** It can spend everything in Family 2of3, alone, now. Move \
             the coins at once.\nIt cannot spend alone. With one more of dan, eve and gus it can \
             spend from Estate 3of5."
        ),
        "{bob}"
    );
}

/// A path with a block and a waiting time: KP-82 before the block, KP-81 from then on.
#[test]
fn kits_danger_block_and_wait() {
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(|| {
            let records = minted(&create(
                "wsh(or_d(pk(@0),and_v(v:pk(@1),and_v(v:after(400000),older(4320)))))".to_owned(),
                vec!['O', 'H'],
                &["ann=creator:O", "hal=heir:H"],
            ));
            let records = with(&records, |people, _| {
                gone(person(people, "hal"), GoneHow::Lost)
            });
            let before = danger(&records, "hal", &now(), None);
            assert!(before.starts_with("It cannot spend from "), "{before}");
            assert!(before.contains("before block 400,000,"), "{before}");
            let after = danger(&records, "hal", &synced(400_000, 1_850_000_000), None);
            assert!(
                after.starts_with("**Act today.** It can spend, alone, any money that has rested"),
                "{after}"
            );
            assert!(
                after.contains("for 4,320 blocks (27 to 33 days)"),
                "{after}"
            );
            // A node, but no read of this setup: the amount is the whole wallet.
            assert!(
                after.contains("At risk now: not known. Treat it as everything in"),
                "{after}"
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

/// KP-06 [Start a new list] on another card of the Refugium: what the old list says of a thing in
/// the world stays, a lost kit and an open seal, and so does its refusal of a new kit (KP-74).
#[test]
fn kits_new_list_keeps_lost_and_open_seals() {
    const OTHER_CARD: &str = "1111111111111111";
    // The family's records of an earlier card.
    let earlier = |f: &dyn Fn(&mut Vec<PersonState>)| {
        let mut stored = model_of(&family_setup()).record().clone();
        stored.card = OTHER_CARD.to_owned();
        f(&mut stored.people);
        let mut v = family_setup();
        v.push(record(KITS, stored.to_bytes()));
        v
    };
    let refused = |m: &mut KitsModel, name: &str| {
        let i = who(m, name);
        assert_eq!(
            try_move(m, &Move::NewKit { person: i }),
            Err(Refusal::CoinsNotMoved),
            "{name}"
        );
        assert_eq!(
            refused_new_kit(m, i, false).as_deref(),
            Some(
                "A new kit for these wallets would hold a seed that someone else may have. Make new \
                 wallets first."
            ),
            "{name}"
        );
    };
    // The new list as the save writes it, opened again: it belongs to this card.
    let reopened = |m: &KitsModel| {
        let mut v = family_setup();
        v.push(record(KITS, m.record().to_bytes()));
        let m = model_of(&v);
        assert!(!m.other_card() && m.notice().is_none());
        m
    };

    let records = earlier(&|people| {
        gone(person(people, "fay"), GoneHow::Lost);
        let hal = person(people, "hal");
        given(hal);
        hal.seals.push(Seal {
            day: "2026-12-21".to_owned(),
            ok: false,
        });
        gone(person(people, "gus"), GoneHow::Destroyed);
        given(person(people, "bob"));
    });
    let mut m = model_of(&records);
    assert_eq!(m.notice(), Some(refugium_words::kits::KP_06));
    do_move(&mut m, Move::NewList);
    let mut m = reopened(&m);
    // Lost: gone, and no new kit.
    let fay = who(&m, "fay");
    assert_eq!(m.state(fay), Some(State::Gone));
    refused(&mut m, "fay");
    // An open seal: the kit stays given out, and one marked destroyed later gets no new one.
    let hal = who(&m, "hal");
    assert_eq!(m.state(hal), Some(State::Given));
    do_move(
        &mut m,
        Move::Gone {
            person: hal,
            how: GoneHow::Destroyed,
        },
    );
    refused(&mut m, "hal");
    // A destroyed kit and a kit of the old card say nothing against a new one.
    for name in ["gus", "bob", "cara"] {
        assert_eq!(m.state(who(&m, name)), Some(State::NotStarted), "{name}");
    }

    // The new card's page has another name for the person with those seeds.
    let records = earlier(&|people| {
        let fay = person(people, "fay");
        gone(fay, GoneHow::Lost);
        fay.name = "old fay".to_owned();
    });
    let mut m = model_of(&records);
    do_move(&mut m, Move::NewList);
    refused(&mut reopened(&m), "fay");
}

/// The new list puts an old mark on the person who has those seeds now, whatever the names say:
/// names swapped, one person now two, two persons now one. Packed and given are said only of a
/// person with the very same seeds.
#[test]
fn kits_new_list_marks_follow_the_seeds() {
    let open_seal = || Seal {
        day: "2026-12-21".to_owned(),
        ok: false,
    };
    // The earlier card's list is the family's, changed by `f`; `now` is who holds what today.
    let new_list_for = |now: Vec<Record>, f: &dyn Fn(&mut Vec<PersonState>)| {
        let mut stored = model_of(&family_setup()).record().clone();
        stored.card = "1111111111111111".to_owned();
        f(&mut stored.people);
        let mut v = now;
        v.push(record(KITS, stored.to_bytes()));
        let mut m = model_of(&v);
        do_move(&mut m, Move::NewList);
        m
    };
    let new_list = |f: &dyn Fn(&mut Vec<PersonState>)| new_list_for(family_setup(), f);
    let states = |m: &KitsModel, names: &[&str]| -> Vec<Option<State>> {
        names.iter().map(|n| m.state(who(m, n))).collect()
    };
    // Names swapped: the mark is on the seeds that were lost.
    let m = new_list(&|people| {
        gone(person(people, "fay"), GoneHow::Lost);
        person(people, "fay").name = "x".to_owned();
        person(people, "cara").name = "fay".to_owned();
        person(people, "x").name = "cara".to_owned();
    });
    assert_eq!(
        states(&m, &["fay", "cara"]),
        [Some(State::Gone), Some(State::NotStarted)]
    );
    // One person's seeds are two persons' now. Lost: both kits are, and neither gets a new one.
    // An open seal: it is on both. Neither had the one kit, so nothing says given.
    let split = |lost: bool| {
        new_list(&|people| {
            let more = person(people, "cara").seats.clone();
            people.retain(|p| p.name != "cara");
            let fay = person(people, "fay");
            given(fay);
            if lost {
                gone(fay, GoneHow::Lost);
            } else {
                fay.seals.push(open_seal());
            }
            fay.seats.extend(more);
            fay.seats.sort();
        })
    };
    let (mut lost, opened) = (split(true), split(false));
    for name in ["fay", "cara"] {
        let i = who(&lost, name);
        assert_eq!(lost.state(i), Some(State::Gone), "{name}");
        assert!(lost.person_state(i).unwrap().given.is_none(), "{name}");
        assert_eq!(
            try_move(&mut lost, &Move::NewKit { person: i }),
            Err(Refusal::CoinsNotMoved),
            "{name}"
        );
        let s = opened.person_state(who(&opened, name)).unwrap();
        assert_eq!(s.seals, [open_seal()], "{name}");
        assert!(s.given.is_none(), "{name}");
    }
    // Without seats the name decides; a name of nobody here stays in the list.
    let m = new_list(&|people| {
        for name in ["fay", "cara"] {
            gone(person(people, name), GoneHow::Lost);
            person(people, name).seats.clear();
        }
        person(people, "cara").name = "zoe".to_owned();
    });
    assert_eq!(
        states(&m, &["fay", "cara"]),
        [Some(State::Gone), Some(State::NotStarted)]
    );
    assert_eq!(
        m.marks_of_nobody(),
        [refugium_words::kits::KP_06A.replace("<name>", "zoe")]
    );
    let zoe = m.record().people.iter().find(|p| p.name == "zoe");
    assert_eq!(
        zoe.and_then(|p| p.gone.as_ref()).map(|g| g.how),
        Some(GoneHow::Lost)
    );
    // Two persons are one now: what was lost or open stands, and nothing says that the one
    // kit of both seeds was packed or given.
    let kits: &[(&str, &str, &[char])] = &[
        ("alice", "creator", &['O']),
        ("fay", "heir", &['E']),
        ("bob", "co-signer", &['F', 'B']),
        ("cara", "co-signer", &['C']),
        ("dan", "co-signer", &['J']),
        ("eve", "co-signer", &['L']),
        ("hal", "heir", &['H']),
    ];
    let mut now = setup();
    now.push(record(KIT_NOTES, notes(kits)));
    // Only an opened seal comes along: no kit of these seeds is checked or packed until the
    // coins have moved.
    let mut m = new_list_for(now.clone(), &|people| {
        let bob = person(people, "bob");
        given(bob);
        bob.seals.push(open_seal());
    });
    let bob = who(&m, "bob");
    assert_eq!(m.person_state(bob).unwrap().seals, [open_seal()]);
    assert_eq!(m.state(bob), Some(State::NotStarted));
    let entry = refugium_view::kits::record::SeedEntry {
        letter: "F".to_owned(),
        seat: m.kit_seeds(bob)[0].seat(),
        copy: "steel".to_owned(),
        from: "plate".to_owned(),
        passphrase: false,
        seedhammer: "erased".to_owned(),
        code: "D7E4-1C00".to_owned(),
        read: "2026-12-21".to_owned(),
        request: "r".to_owned(),
    };
    let gated = [
        Move::CheckRead { person: bob, entry },
        Move::Tick {
            person: bob,
            code: 0,
        },
        Move::Packed {
            person: bob,
            how: refugium_view::kits::record::Pack::Pouch,
            bag: String::new(),
        },
    ];
    for mv in &gated {
        assert_eq!(try_move(&mut m, mv), Err(Refusal::CoinsNotMoved), "{mv:?}");
    }
    assert_eq!(
        m.start_pack(bob).unwrap_err(),
        refugium_view::kits::pack::PackRefusal::CoinsNotMoved
    );
    do_move(&mut m, Move::Moved);
    do_move(&mut m, gated[1].clone());
    let mut m = new_list_for(now, &|people| {
        let bob = person(people, "bob");
        given(bob);
        bob.seals.push(open_seal());
        gone(person(people, "gus"), GoneHow::Lost);
    });
    let bob = who(&m, "bob");
    assert_eq!(m.person_state(bob).unwrap().seats.len(), 2);
    assert_eq!(m.state(bob), Some(State::Gone));
    let s = m.person_state(bob).unwrap();
    assert!(s.given.is_none() && s.packed.is_none());
    assert_eq!(s.seals, [open_seal()]);
    assert_eq!(
        try_move(&mut m, &Move::NewKit { person: bob }),
        Err(Refusal::CoinsNotMoved)
    );
}

#[test]
fn kits_gone_and_moved() {
    // Lost.
    let records = family_with("fay", |p| gone(p, GoneHow::Lost));
    let text = page(&records, "fay");
    assert!(
        text.starts_with("Someone may have fay's seed.\nIt cannot spend from"),
        "{text}"
    );
    assert!(
        text.ends_with(
            "After the move, old kits can still open the old wallets. Keep plate 1 secret. If a new wallet uses the same seed, that plate still holds it. New kits \
             are needed for: fay, hal, gus, cara, bob, dan and eve. Do not stop until they have \
             them."
        ),
        "{text}"
    );
    let mut model = model_of(&records);
    let fay = who(&model, "fay");
    assert_eq!(
        try_move(&mut model, &Move::NewKit { person: fay }),
        Err(Refusal::CoinsNotMoved)
    );
    assert_eq!(
        refused_new_kit(&model, fay, false).as_deref(),
        Some(
            "A new kit for these wallets would hold a seed that someone else may have. Make new \
             wallets first."
        )
    );

    // The heir opened it and nobody else had the plate: no later line names her.
    let mut model = model_of(&family_with("fay", given));
    let fay = who(&model, "fay");
    do_move(&mut model, Move::HandedBack { person: fay });
    let mut stored = model.record().clone();
    gone(person(&mut stored.people, "bob"), GoneHow::Lost);
    let mut records = family_setup();
    records.push(record(KITS, stored.to_bytes()));
    let bob = danger(&records, "bob", &now(), None);
    assert!(!bob.contains("fay"), "{bob}");

    // Somebody else got fay's kit; a year later her seal is closed; then bob's kit is lost.
    let mut model = model_of(&family_with("fay", given));
    let fay = who(&model, "fay");
    do_move(&mut model, Move::SomebodyElse { person: fay });
    do_move(&mut model, Move::SealClosed { person: fay });
    let mut stored = model.record().clone();
    gone(person(&mut stored.people, "bob"), GoneHow::Lost);
    let mut records = family_setup();
    records.push(record(KITS, stored.to_bytes()));
    let bob = danger(&records, "bob", &now(), None);
    assert!(
        bob.starts_with("The seeds of fay may be in wrong hands too."),
        "{bob}"
    );
    // "It is open or gone" now: KP-76 with no question first.
    let text = page(&records, "fay");
    assert!(
        text.starts_with("Someone may have copied this seed."),
        "{text}"
    );

    // Then her kit is destroyed: KP-74, and nothing changes. So after KP-76a No.
    for no in [
        Move::SomebodyElse { person: 0 },
        Move::SealOpen { person: 0 },
    ] {
        let mut model = model_of(&family_with("fay", given));
        let fay = who(&model, "fay");
        let no = match no {
            Move::SomebodyElse { .. } => Move::SomebodyElse { person: fay },
            _ => Move::SealOpen { person: fay },
        };
        do_move(&mut model, no);
        do_move(
            &mut model,
            Move::Gone {
                person: fay,
                how: GoneHow::Destroyed,
            },
        );
        let before = model.record().clone();
        assert_eq!(
            try_move(&mut model, &Move::NewKit { person: fay }),
            Err(Refusal::CoinsNotMoved)
        );
        assert_eq!(model.record(), &before);
        let mut records = family_setup();
        records.push(record(KITS, before.to_bytes()));
        let text = page(&records, "fay");
        assert!(text.starts_with("A new kit for these wallets"), "{text}");
    }

    // Destroyed, seal whole: the same kit again, from the start.
    let records = family_with("fay", |p| gone(p, GoneHow::Destroyed));
    assert_eq!(
        page(&records, "fay"),
        "Then make the same kit again. The cards and the page can be made here; the seed plate \
         comes from your box."
    );
    let mut model = model_of(&records);
    let fay = who(&model, "fay");
    do_move(&mut model, Move::NewKit { person: fay });
    let p = model.person_state(fay).unwrap();
    let shape = KitShape {
        seeds: vec![1],
        cards: model.cards(fay).iter().map(|c| c.strings.len()).collect(),
    };
    assert_eq!(state(p, &shape, false), State::NotStarted);

    // The coins are in new wallets: not while one is seen.
    let records = with(&family_setup(), |people, _| {
        given(person(people, "bob"));
        gone(person(people, "fay"), GoneHow::Lost);
    });
    let mut model = model_of(&records);
    let held: Held = vec![Some(vec![(100_000, 1)]), Some(vec![]), Some(vec![])].into();
    let Moved::Holds(lines) = still_held(&records, &model, &now(), Looked::Coins(&held)) else {
        panic!("coins are seen");
    };
    assert_eq!(
        lines.into_iter().map(short).collect::<Vec<_>>(),
        ["Solo with heir still holds 0.00100000 sBTC. Move it first."]
    );
    do_move(&mut model, Move::Moved);
    let mut records = family_setup();
    records.push(record(KITS, model.record().to_bytes()));
    let (bob, fay) = (who(&model, "bob"), who(&model, "fay"));
    let shape = KitShape {
        seeds: vec![2],
        cards: vec![],
    };
    assert_eq!(
        state(model.person_state(bob).unwrap(), &shape, true),
        State::OldKit
    );
    assert_eq!(
        page(&records, "fay"),
        "fay's kit is gone. It opened wallets that are empty now. Make the new kit on the new \
         Refugium's Kits page."
    );
    assert!(try_move(&mut model, &Move::NewKit { person: fay }).is_err());
    assert_eq!(kp_75(&model).matches("New kits are needed for").count(), 1);
}

/// fay holds SEED E (seat 1) and SEED H (seat 7).
fn two_seeds() -> Vec<Record> {
    let mut kits: Vec<(&str, &str, Vec<char>)> =
        FAMILY.iter().map(|(n, l, r)| (*n, *r, vec![*l])).collect();
    kits.pop();
    kits[1].2.push('H');
    let kits: Vec<(&str, &str, &[char])> = kits.iter().map(|(n, r, l)| (*n, *r, &l[..])).collect();
    let mut records = setup();
    records.push(record(KIT_NOTES, notes(&kits)));
    records
}

#[test]
fn kits_brought_gone() {
    let wheres = |p: &mut PersonState, seat1: Where, seat7: Where| {
        p.wheres.insert(1, seat1);
        p.wheres.insert(7, seat7);
    };
    // The broken seal answered yes: only the brought seed is asked about again.
    let records = with(&two_seeds(), |people, _| {
        let p = person(people, "fay");
        wheres(p, Where::InBox, Where::Person);
        given(p);
        p.page = Some("2026-12-20".to_owned());
    });
    let mut model = model_of(&records);
    let fay = who(&model, "fay");
    assert_eq!(
        question(&model, fay).as_deref(),
        Some("Did fay open it, and is fay sure that nobody else had any of fay's seed plates?")
    );
    do_move(&mut model, Move::HandedBack { person: fay });
    let p = model.person_state(fay).unwrap();
    assert_eq!(p.wheres.get(&1), Some(&Where::InBox));
    assert_eq!(p.wheres.get(&7), None);
    assert_eq!(p.page, None);
    assert_eq!(p.oldbag, Some(false), "KP-11 is not asked again");

    // Destroyed with one brought seed: the same kit again, `where` kept.
    let records = with(&two_seeds(), |people, _| {
        let p = person(people, "fay");
        wheres(p, Where::InBox, Where::Person);
        gone(p, GoneHow::Destroyed);
    });
    assert!(page(&records, "fay").starts_with("Then make the same kit again."));
    let mut model = model_of(&records);
    let fay = who(&model, "fay");
    do_move(&mut model, Move::NewKit { person: fay });
    let p = model.person_state(fay).unwrap();
    assert_eq!(p.wheres.get(&1), Some(&Where::InBox));
    assert_eq!(p.wheres.get(&7), Some(&Where::Person));

    // Destroyed with both brought: no plate of either.
    let records = with(&two_seeds(), |people, _| {
        let p = person(people, "fay");
        wheres(p, Where::Person, Where::Person);
        gone(p, GoneHow::Destroyed);
    });
    assert_eq!(
        page(&records, "fay"),
        "You have no plate of SEED E and SEED H, so this kit cannot be made again. If fay's \
         signing device still works, move the coins now to new wallets."
    );
    let mut model = model_of(&records);
    let fay = who(&model, "fay");
    assert_eq!(
        try_move(&mut model, &Move::NewKit { person: fay }),
        Err(Refusal::EverySeedBrought)
    );
    assert!(
        refused_new_kit(&model, fay, true)
            .unwrap()
            .starts_with("You have no plate of SEED E and SEED H,")
    );

    // The lines count both seats: the waiting time of seat 7 is Estate's most urgent.
    let records = with(&two_seeds(), |people, _| {
        let p = person(people, "fay");
        wheres(p, Where::InBox, Where::Person);
        gone(p, GoneHow::Lost);
    });
    let text = danger(&records, "fay", &now(), None);
    assert!(
        text.starts_with(
            "**Act today.** It can spend, alone, any money that has rested in Estate 3of5"
        ),
        "{text}"
    );
    assert!(
        text.contains("It cannot spend from Solo with heir and Family 2of3 alone before block"),
        "{text}"
    );
    let model = model_of(&records);
    let (fay, bob) = (who(&model, "fay"), who(&model, "bob"));
    let lines = somebody_else(&records, &model, fay, bob, &now())
        .unwrap()
        .join("\n");
    assert!(
        lines.contains("that has rested there for 65,535 blocks"),
        "{lines}"
    );
}

/// KP-77: the lines of both people's seats, "Act today." with a line that needs nothing more.
#[test]
fn kits_somebody_else_lines() {
    let records = family_with("bob", given);
    let model = model_of(&records);
    let (bob, cara) = (who(&model, "bob"), who(&model, "cara"));
    let lines = somebody_else(&records, &model, bob, cara, &now()).unwrap();
    let lines: Vec<String> = lines.into_iter().map(short).collect();
    assert!(
        lines[0].starts_with(
            "**Act today.** Get it back today. They may have copied the seed. With bob's seed, \
             cara can: Spend from Family 2of3 alone."
        ),
        "{}",
        lines[0]
    );
    assert!(
        lines[0].ends_with(
            " Make new wallets without bob's seed and move the coins, even if you get the kit \
             back."
        ),
        "{}",
        lines[0]
    );
    assert_eq!(lines[1], kp_75(&model));
    // Nothing alone together: no "Act today.".
    let (gus, fay) = (who(&model, "gus"), who(&model, "fay"));
    let lines = somebody_else(&records, &model, gus, fay, &now()).unwrap();
    assert!(lines[0].starts_with("Get it back today."), "{}", lines[0]);
}

/// A path the two people's seats sign alone after a waiting time only: the kit may have been in
/// other hands for as long, so the line begins "Act today", as KP-81's does. While a block or
/// date of that path is still ahead it does not.
#[test]
fn kits_somebody_else_waiting_time() {
    deep(|| {
        let of = |template: &str, node: &NodeView| {
            let records = lost_on(
                1_797_805_524,
                template,
                &['O', 'H', 'G'],
                &["ann=creator:O", "hal=heir:H", "gus=heir:G"],
            );
            let model = model_of(&records);
            let (hal, gus) = (who(&model, "hal"), who(&model, "gus"));
            somebody_else(&records, &model, hal, gus, node).unwrap()[0].clone()
        };
        let waits = "wsh(or_d(pk(@0),or_i(and_v(v:pk(@1),older(4320)),\
                     and_v(v:pk(@2),after(1830000000)))))";
        let said = of(waits, &now());
        assert!(
            said.starts_with("**Act today.** Get it back today."),
            "{said}"
        );
        let held = "wsh(or_d(pk(@0),or_i(and_v(v:and_v(v:pk(@1),older(4320)),after(400000)),\
                    and_v(v:pk(@2),after(1830000000)))))";
        let said = of(held, &now());
        assert!(said.starts_with("Get it back today."), "{said}");
        let said = of(held, &synced(400_001, 1_797_805_524));
        assert!(said.starts_with("**Act today.**"), "{said}");
    });
}

/// Two block heights and two dates on one wallet: the lowest of each is said.
#[test]
fn kits_danger_lowest_block_and_date() {
    deep(|| {
        let records = lost_on(
            1_797_805_524,
            "wsh(or_d(pk(@0),or_i(and_v(v:pk(@1),after(500000)),and_v(v:pk(@2),after(400000)))))",
            &['O', 'H', 'G'],
            &["ann=creator:O", "hal=heir:H,G"],
        );
        let said = danger(&records, "hal", &off(), None);
        assert!(said.contains("before block 400,000."), "{said}");
        let records = lost_on(
            1_797_805_524,
            "wsh(or_d(pk(@0),or_i(and_v(v:pk(@1),after(1900000000)),and_v(v:pk(@2),after(1830000000)))))",
            &['O', 'H', 'G'],
            &["ann=creator:O", "hal=heir:H,G"],
        );
        let said = danger(&records, "hal", &off(), None);
        assert!(said.contains("before 28 December 2027."), "{said}");
    });
}

/// The line for a mark that fits nobody names the answer that stops a new kit: followed on the
/// person who has that seed now, no new kit is made. The other answer would allow one.
#[test]
fn kits_mark_of_nobody_line_names_the_answer_that_stops_a_new_kit() {
    const ANSWER: &str = "It was lost or stolen, or I am not sure";
    let mut stored = model_of(&family_setup()).record().clone();
    stored.card = "1111111111111111".to_owned();
    stored.set = "another set".to_owned();
    let cara = person(&mut stored.people, "cara");
    cara.name = "zoe".to_owned();
    cara.seals.push(Seal {
        day: "2026-12-21".to_owned(),
        ok: false,
    });
    let bob = person(&mut stored.people, "bob");
    bob.name = "yan".to_owned();
    gone(bob, GoneHow::Lost);
    let mut records = family_setup();
    records.push(record(KITS, stored.to_bytes()));
    let mut m = model_of(&records);
    do_move(&mut m, Move::NewList);
    let lines = m.marks_of_nobody();
    assert_eq!(lines.len(), 2, "{lines:?}");
    for line in &lines {
        assert!(
            line.contains(&format!("choose This kit is gone and answer {ANSWER}.")),
            "{line}"
        );
    }
    // The dialog has that answer in those words.
    assert!(refugium_words::kits_care::KP_70.contains(&format!("[{ANSWER}]")));
    let cara = who(&m, "cara");
    do_move(
        &mut m,
        Move::Gone {
            person: cara,
            how: GoneHow::Lost,
        },
    );
    assert_eq!(
        try_move(&mut m, &Move::NewKit { person: cara }),
        Err(Refusal::CoinsNotMoved)
    );
}

#[test]
fn lw_seal_check() {
    deep(|| {
        for (title, shape, refresh) in [
            (
                "locked-seal",
                "wsh(or_i(and_v(v:pkh(@0),older(26280)),and_v(v:pkh(@1),older(52560))))",
                false,
            ),
            (
                "open-seal",
                "wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))",
                true,
            ),
        ] {
            let file = scratch(title).join("shapes.txt");
            std::fs::write(&file, format!("template {shape}\nslots none\n")).unwrap();
            let records = minted(&create_shapes(
                &file,
                vec!['O', 'H'],
                &["ann=creator:O", "hal=heir:H"],
            ));
            let records = with(&records, |people, _| {
                let p = person(people, "hal");
                given(p);
                p.given.as_mut().unwrap().day = "2020-01-01".to_owned();
            });
            let model = model_of(&records);
            let said = model.yearly_look(&records, who(&model, "hal")).unwrap();
            assert!(said.contains("rested there for 328 days."), "{said}");
            assert_eq!(said.contains("Refresh the wait"), refresh);
        }
    });
}
