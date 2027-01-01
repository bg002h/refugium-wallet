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
