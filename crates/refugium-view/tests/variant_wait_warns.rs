//! A variant's heir date can come before slot 0's, which d(k) is counted from: the cell of a
//! wait refuge whose first coins are a variant's warns once that date is soon (GR-5.4).

mod grid_support;

use grid_support::{Fx, Kind, TIP};
use refugium_view::dashboard::grid::Tag;

/// Wallet (2, 1, 1), a variant holding the only coin, with its heir date at height `h`.
fn variant_with_date(h: i64) -> Fx {
    let mut fx = Fx::new();
    assert!(matches!(fx.anchors[2].2, Kind::Wait(52_560)));
    fx.paths(2, 1, 1, &format!(
        "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height {} (estimated between 2034-11-27 and 2035-05-26)",
        grid_support::n(h)
    ));
    fx.coin(2, 1, 1, TIP - 9, 100_000);
    fx
}

#[test]
fn variant_opening_inside_the_lead_warns() {
    let g = variant_with_date(TIP as i64 + 10_000).grid();
    let c = g.cell(2, 1).unwrap();
    assert_eq!(c.first.map(|f| f.l), Some(10_000));
    assert_ne!(
        c.tag,
        Some(Tag::Funded),
        "opens to the heir in about 70 days"
    );
    assert!(c.ring().unwrap().amber);
}

#[test]
fn variant_far_from_its_date_stays_funded() {
    let g = variant_with_date(TIP as i64 + 40_000).grid();
    let c = g.cell(2, 1).unwrap();
    assert_eq!(c.first.map(|f| (f.slot, f.l)), Some((1, 40_000)));
    assert_eq!(c.tag, Some(Tag::Funded));
    assert!(!c.ring().unwrap().amber);
}
