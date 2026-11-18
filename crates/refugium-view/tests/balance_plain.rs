//! W3e (walk 2026-11-17, "Plain words + details"): mr's member label in
//! plain words, `refugium_view::balance::plain`.
use refugium_view::balance::plain::plain_conditions;

const WALK: &str = "member (0, 0) [card 688c769b]: chain 0, change chain 1; @0 any time; @1 from height 1,260,000 (estimated between 2043-08-27 and 2045-06-02); shape 0 (id bba93cf8)";

#[test]
fn w3e_walk_label_in_plain_words() {
    assert_eq!(
        plain_conditions(WALK, false).as_deref(),
        Some("Owner: any time · Heir or emergency key: from about 2043-2045")
    );
    assert_eq!(
        plain_conditions(WALK, true).as_deref(),
        Some("Owner: any time · Heir: from about 2043-2045")
    );
}

#[test]
fn w3e_forms() {
    let l = |paths: &str| {
        format!(
            "member (1, 0) [card 0011aabb]: chain 2, change chain 3; {paths}; shape 1 (id 01020304)"
        )
    };
    let p = |paths: &str| plain_conditions(&l(paths), true);
    assert_eq!(
        p("@0 each UTXO's confirmation + 4,320 blocks").as_deref(),
        Some("Owner: about 27 days after each deposit")
    );
    assert_eq!(
        p("@0 each UTXO's confirmation + 6 blocks").as_deref(),
        Some("Owner: 6 blocks after each deposit")
    );
    assert_eq!(
        p("2 of @0, @1, @2 any time; @3 from 2031-01-01").as_deref(),
        Some("2-of-3: any time · Heir: from 2031-01-01")
    );
    assert_eq!(
        p("@0 any time; @1 from height 900,000 (reached); @2 from height 2,000,000").as_deref(),
        Some("Owner: any time · Heir 1: any time · Heir 2: from block 2,000,000")
    );
    assert_eq!(p("@0 from height 1,100,000 (estimated between 2030-01-02 and 2030-09-30) and each UTXO's confirmation + 144 blocks").as_deref(), Some("Owner: from about 2030 and 144 blocks after each deposit"));
    // Forms this rule does not read: no plain line (mr's label shows).
    assert_eq!(p("@0 + 2 of @1, @2, @3 any time"), None);
    assert_eq!(p("one of @0 + @1 or @2 any time"), None);
    assert_eq!(
        plain_conditions(
            "member (0, 1) [card 0011aabb]: chain 2, change chain 3; @0 any time; row: x; shape 0 (id 01020304)",
            true
        ),
        None
    );
    assert_eq!(p("@0 any time (lock-up)"), None);
    assert_eq!(plain_conditions("held:84:0", true), None);
}
