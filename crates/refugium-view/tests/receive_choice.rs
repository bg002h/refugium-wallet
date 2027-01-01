//! Receive offers only watched slot-zero wallets inside the hand-out horizon.
use mr_codec::api::WatchDescriptor;
use refugium_view::balance::{FirstEpoch, choice::*};
use refugium_view::epoch::{EpochValues, Kind};

#[test]
fn rc_choosable() {
    let desc = |k: usize, e: u64, slot: usize, change| WatchDescriptor {
        label: format!("member ({e}, {slot}) Savings; shape {k} (id 3f2a9c01)"),
        descriptor: String::new(),
        change,
        discovery: false,
    };
    let mut v = EpochValues {
        d: vec![FirstEpoch::Epoch(1)],
        o: vec![FirstEpoch::Epoch(1)],
        limit: vec![Some(2)],
        ..EpochValues::default()
    };
    let mut ds = vec![desc(0, 0, 0, false)];
    assert_eq!(choosable(&ds, &v, 0), [0]);
    ds.extend([
        desc(0, 3, 0, false),
        desc(0, 2, 0, false),
        desc(0, 1, 0, false),
        desc(0, 1, 0, false),
        desc(1, 4, 0, false),
        desc(0, 5, 1, false),
        desc(0, 6, 0, true),
    ]);
    assert_eq!(choosable(&ds, &v, 0), [0, 1, 2]);
    v.limit[0] = None;
    let listed = choosable(&ds, &v, 0);
    assert_eq!(listed, [0, 1, 2, 3]);
    assert_eq!(suggested(&listed, &v.d[0]), Some(1));
    assert_eq!(suggested(&listed, &FirstEpoch::Epoch(4)), None);
    v.d[0] = FirstEpoch::None;
    assert_eq!(choosable(&ds, &v, 0), listed);
    assert_eq!(suggested(&listed, &v.d[0]), None);
    v.d[0] = FirstEpoch::Refused("no answer".into());
    assert!(choosable(&ds, &v, 0).is_empty());
    assert!(choosable(&ds, &v, 1).is_empty());
}

#[test]
fn rc_needs_tick() {
    use FirstEpoch::{Epoch, Refused};
    let refused = Refused("no answer".into());
    for (e, o, kind, tick) in [
        (0, Epoch(1), Kind::Open, true),
        (0, Epoch(0), Kind::InsideLead, true),
        (1, refused.clone(), Kind::TakesDeposits, false),
        (2, refused.clone(), Kind::Later, false),
    ] {
        assert_eq!(receive_kind(e, &Epoch(1), &o), Some(kind));
        assert_eq!(needs_tick(kind), tick);
    }
    assert_eq!(receive_kind(0, &refused, &Epoch(1)), None);
}

#[test]
fn rc_receive_kind() {
    let refused = FirstEpoch::Refused("no answer".into());
    let d = FirstEpoch::Epoch(1);
    assert_eq!(
        [0, 1, 2].map(|e| receive_kind(e, &d, &refused)),
        [
            Some(Kind::Open),
            Some(Kind::TakesDeposits),
            Some(Kind::Later)
        ]
    );
    assert_eq!(receive_kind(1, &refused, &d), None);
}

#[test]
fn rc_deposit_wording() {
    use refugium_words::{variants, wallet};
    assert!(wallet::none_receivable("Savings").ends_with("so mr names none of them for deposits."));
    assert_eq!(
        wallet::your_coins_go_to_the_wallet("Epoch II"),
        "Your coins go to Epoch II, the wallet that suits a deposit today, with a later date."
    );
    assert!(
        variants::to_keep_these_coins_closed_to("Epoch II")
            .ends_with("the epoch that suits a deposit today.")
    );
    assert!(refugium_view::texts::FW_ITEMS.contains(&"Receive. Pick a wallet, and Refugium opens it. If one is marked Suggested, it suits a deposit today."));
}

use refugium_view::wallet::{
    ChoiceInput, PickerRowKind as Row, ReceiveEntry, choice_text, picker::entry,
};
fn label(k: usize, e: u64, paths: &str) -> String {
    format!(
        "member ({e}, 0) [card 0af3092e]: chain 0, change chain 1; {paths}; shape {k} (id 41a87051)"
    )
}
fn pick(n: usize, end: u64, d: FirstEpoch, expanded: &[usize]) -> ReceiveEntry {
    let names = [(0, "Savings"), (1, "Family")];
    let mut ds = Vec::new();
    for k in 0..n {
        for e in 0..=end {
            let h = ["400,000", "912,560", "965,120", "1,017,680"][e as usize];
            ds.push(WatchDescriptor {
                label: label(k, e, &format!("@0 any time; @1 from height {h}")),
                change: false,
                descriptor: String::new(),
                discovery: false,
            });
        }
    }
    let v = EpochValues {
        blocks: 850000,
        mediantime: 1800000000,
        d: vec![d; n],
        o: vec![FirstEpoch::Epoch(1); n],
        limit: vec![Some(end); n],
        ..Default::default()
    };
    entry(&names[..n], &ds, &v, true, expanded)
}
fn rows(e: ReceiveEntry) -> Vec<refugium_view::wallet::PickerRow> {
    let ReceiveEntry::Pick(p) = e else {
        panic!("picker expected")
    };
    p.rows
}
#[test]
fn rc_picker_one_refuge() {
    let r = rows(pick(1, 3, FirstEpoch::Epoch(1), &[]));
    assert_eq!(
        r.iter()
            .map(|a| (a.kind, a.heading.as_str(), a.e))
            .collect::<Vec<_>>(),
        [
            (Row::Suggested, "Savings, Epoch I", 1),
            (Row::Other, "Savings, Origin", 0),
            (Row::Other, "Savings, Epoch II", 2),
            (Row::Other, "Savings, Epoch III", 3)
        ]
    );
    assert_eq!(r[0].tag, "Suggested");
    assert!(
        r.iter()
            .all(|a| a.enabled && a.refuge == "Savings" && a.k == 0)
    );
    assert!(
        r[0].label
            .starts_with("Savings, Epoch I, suggested: Deposits go to Epoch I")
    );
}
#[test]
fn rc_picker_two_refuges() {
    let r = rows(pick(2, 3, FirstEpoch::Epoch(1), &[]));
    assert_eq!(
        r.iter().map(|a| a.kind).collect::<Vec<_>>(),
        [Row::Suggested, Row::Toggle, Row::Suggested, Row::Toggle]
    );
    assert_eq!(r[1].label, "Other wallets of Savings");
    assert_eq!(r[3].label, "Other wallets of Family");
    let r = rows(pick(2, 3, FirstEpoch::Epoch(1), &[0]));
    assert_eq!(r[1].label, "Hide the other wallets of Savings");
    assert_eq!(r.len(), 7);
    assert!(r[2..5].iter().all(|a| a.kind == Row::Other && a.k == 0));
    assert_eq!((r[5].k, r[5].e, r[5].refuge.as_str()), (1, 1, "Family"));
}
#[test]
fn rc_picker_skipped() {
    assert!(matches!(
        pick(1, 0, FirstEpoch::Epoch(0), &[]),
        ReceiveEntry::Open { k: 0, e: 0, .. }
    ));
    assert_eq!(rows(pick(1, 0, FirstEpoch::None, &[])).len(), 2);
}
#[test]
fn rc_picker_none_suggested() {
    let r = rows(pick(1, 3, FirstEpoch::None, &[]));
    assert_eq!(
        r[0].text,
        "No wallet is suggested: mr names no epoch of Savings for deposits today."
    );
    assert_eq!(r[0].kind, Row::NoneSuggested);
    assert!(!r[0].enabled);
    assert_eq!(r.len(), 5);
    assert!(r[1..].iter().all(|a| a.enabled && a.kind == Row::Other));
}
#[test]
fn rc_picker_not_watched() {
    let r = rows(pick(1, 3, FirstEpoch::Epoch(4), &[]));
    assert_eq!(r.len(), 5);
    assert!(!r[0].enabled);
    assert!(r[0].text.starts_with("Epoch IV suits a deposit today"));
}
#[test]
fn rc_picker_d_refused() {
    let r = rows(pick(1, 3, FirstEpoch::Refused("no".into()), &[]));
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].kind, Row::Unknown);
    assert!(!r[0].enabled);
    assert!(r[0].text.contains("mr refused"));
}
fn sentence(e: u64, kind: Kind, paths: &str) -> String {
    choice_text(
        &ChoiceInput {
            k: 0,
            refuge: "Savings",
            e,
            kind,
            suggested: kind == Kind::TakesDeposits,
            label: &label(0, e, paths),
            roles_known: true,
            blocks: 850000,
            mediantime: 1800000000,
            date_passed: false,
        },
        &|h| format!("block {h}"),
    )
}
#[test]
fn rc_choice_text_open() {
    assert_eq!(
        sentence(0, Kind::Open, "@0 any time; @1 from height 400,000"),
        "Origin opened to your heirs at block 400,000, and it stays open: coins sent here later are open to your heirs at once."
    );
}
#[test]
fn rc_choice_text_inside_lead() {
    let s = sentence(0, Kind::InsideLead, "@0 any time; @1 from height 860,000");
    assert!(
        s.starts_with("Origin opens to your heirs at block 860,000")
            && s.ends_with("inside your lead time."),
        "{s}"
    );
}
#[test]
fn rc_choice_text_inside_lead_wait() {
    let s = sentence(
        0,
        Kind::InsideLead,
        "@0 any time; @1 each UTXO's confirmation + 13,140 blocks; @2 from height 875,000",
    );
    assert!(s.contains("875,000")&&s.ends_with("inside your lead time. A deposit confirmed in the next block opens to your heirs at block 863141."),"{s}");
}
#[test]
fn rc_choice_text_later() {
    assert_eq!(
        sentence(2, Kind::Later, "@0 any time; @1 from height 965,120"),
        "Epoch II opens to your heirs at block 965120."
    );
}
#[test]
fn rc_choice_text_suggested() {
    assert_eq!(
        sentence(
            1,
            Kind::TakesDeposits,
            "@0 any time; @1 from height 912,560"
        ),
        "Deposits go to Epoch I, which opens to your heirs at block 912560."
    );
}
#[test]
fn rc_choice_text_wait() {
    let s = sentence(
        2,
        Kind::Later,
        "@0 any time; @1 each UTXO's confirmation + 52,560 blocks",
    );
    assert!(s.starts_with("Each deposit opens to your heirs"), "{s}");
}
#[test]
fn rc_choice_text_date_ahead() {
    assert_eq!(
        sentence(0, Kind::Open, "@0 any time; @1 from 2033-05-18"),
        "On 2033-05-18, your heirs can spend every coin in this wallet."
    );
}
#[test]
fn rc_choice_text_date_beside_floor() {
    assert_eq!(
        sentence(
            0,
            Kind::Open,
            "@0 any time; @1 from 2028-01-18; @2 each UTXO's confirmation + 65,535 blocks (409 to 501 days) and from 2030-01-18"
        ),
        "Each deposit opens to your heirs 65,535 blocks (409 to 501 days) after it arrives or on 2030-01-18, whichever comes later. Every deposit in this epoch is also open to your heirs from 2028-01-18."
    );
}
#[test]
fn rc_choice_text_no_date() {
    assert_eq!(
        sentence(0, Kind::Open, "@0 any time"),
        "mr does not name Origin for deposits today."
    );
    assert_eq!(sentence(0, Kind::Later, "@0 any time"), "");
}

use refugium_view::wallet::{Actions, ActionsInput, actions};
fn card(e: u64, d: FirstEpoch, o: u64, limit: u64, ack: Option<Kind>) -> Actions {
    let kind = receive_kind(e, &d, &FirstEpoch::Epoch(o));
    let listed: Vec<_> = (0..=limit).collect();
    actions(&ActionsInput {
        refuge: "Savings",
        e,
        no_read: None,
        reading: None,
        descriptor: "wsh()",
        confirmed_coins: false,
        d: &d,
        independent_path_open: false,
        kind,
        target_listed: false,
        target_pending: false,
        no_any_time_text: "",
        suggested: suggested(&listed, &d),
        receive_listed: listed.contains(&e),
        receive_kind: kind,
        receive_ack: ack.is_some() && ack == kind,
        needs_tick_read: false,
    })
}
#[test]
fn rc_actions_suggested() {
    let r = &card(1, FirstEpoch::Epoch(1), 1, 3, None).controls[0];
    assert!(r.enabled && r.open_epoch.is_none() && r.note.is_none());
}
#[test]
fn rc_actions_later() {
    let r = &card(2, FirstEpoch::Epoch(1), 1, 3, None).controls[0];
    assert!(r.enabled);
    assert_eq!(r.open_epoch, Some(("Open Epoch I".into(), 1)));
    assert_eq!(
        r.note.as_deref(),
        Some("Epoch II is a later epoch than Epoch I, the wallet suggested for deposits now.")
    );
}
#[test]
fn rc_actions_suggested_not_listed() {
    let r = &card(0, FirstEpoch::Epoch(4), 1, 3, Some(Kind::Open)).controls[0];
    assert!(r.enabled && r.open_epoch.is_none() && r.note.is_none());
}
#[test]
fn rc_actions_open() {
    for ack in [None, Some(Kind::Open), Some(Kind::InsideLead)] {
        let r = &card(0, FirstEpoch::Epoch(1), 1, 3, ack).controls[0];
        assert_eq!(r.open_epoch, Some(("Open Epoch I".into(), 1)));
        assert_eq!(r.enabled, ack == Some(Kind::Open));
        if !r.enabled {
            assert_eq!(
                r.line,
                "Receive turns on when the box under Receive here is ticked."
            );
        }
    }
}
#[test]
fn rc_actions_beyond() {
    let r = &card(3, FirstEpoch::Epoch(1), 1, 2, None).controls[0];
    assert!(!r.enabled && r.line.starts_with("Epoch III is too far ahead"));
}
#[test]
fn rc_actions_none_suggested() {
    let a = card(0, FirstEpoch::None, 3, 3, Some(Kind::Open));
    assert!(a.controls[0].enabled);
    assert!(a.controls.iter().any(|r| r.label == "Move forward"
        && !r.enabled
        && r.line.ends_with("so mr names none of them for deposits.")));
}
