//! W3e (walk 2026-11-17, "Plain words + details"): mr's member label in
//! plain words, `refugium_view::balance::plain`.
use refugium_view::balance::plain::plain_conditions;

const WALK: &str = "member (0, 0) [card 0af3092e]: chain 0, change chain 1; @0 any time; @1 from height 1,260,000 (estimated between 2043-08-27 and 2045-06-02); shape 0 (id 41a87051)";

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
        Some("Owner: 4,320 blocks (27 to 33 days) after each deposit")
    );
    assert_eq!(
        p("@0 each UTXO's confirmation + 6 blocks").as_deref(),
        Some("Owner: 6 blocks (54 to 66 minutes) after each deposit")
    );
    assert_eq!(
        p("2 of @0, @1, @2 any time; @3 from 2031-01-01").as_deref(),
        Some("2-of-3: any time · Heir: from 2031-01-01")
    );
    assert_eq!(
        p("@0 any time; @1 from height 900,000 (reached); @2 from height 2,000,000").as_deref(),
        Some("Owner: any time · Heir 1: any time · Heir 2: from block 2,000,000")
    );
    assert_eq!(p("@0 from height 1,100,000 (estimated between 2030-01-02 and 2030-09-30) and each UTXO's confirmation + 144 blocks").as_deref(), Some("Owner: from about 2030 and 144 blocks (21 to 27 hours) after each deposit"));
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

#[test]
fn w3e_plain_lines_each_distinct_line_once_none_when_one_is_unread() {
    use refugium_view::balance::plain_lines;
    let l = |p: &str| {
        format!(
            "member (1, 0) [card 0011aabb]: chain 2, change chain 3; {p}; shape 1 (id 01020304)"
        )
    };
    let a = l("@0 any time; @1 from 2031-01-01");
    let b = l("@0 any time; @1 from 2032-01-01");
    assert_eq!(
        plain_lines(&[a.clone(), a.clone()], true),
        vec!["Owner: any time · Heir: from 2031-01-01".to_owned()]
    );
    assert_eq!(
        plain_lines(&[a.clone(), b], true),
        vec![
            "Owner: any time · Heir: from 2031-01-01".to_owned(),
            "Owner: any time · Heir: from 2032-01-01".to_owned()
        ]
    );
    assert!(plain_lines(&[a, "held:84:0".to_owned()], true).is_empty());
    assert!(plain_lines(&[], true).is_empty());
}

#[test]
fn w3e_forms_seconds_locks() {
    let l = |paths: &str| {
        format!(
            "member (1, 0) [card 0011aabb]: chain 2, change chain 3; {paths}; shape 1 (id 01020304)"
        )
    };
    let p = |paths: &str| plain_conditions(&l(paths), true);
    assert_eq!(
        p("@0 each UTXO's confirmation + 30 seconds").as_deref(),
        Some("Owner: 30 seconds after each deposit")
    );
    assert_eq!(
        p("@0 each UTXO's confirmation + 1 second").as_deref(),
        Some("Owner: 1 second after each deposit")
    );
    assert_eq!(
        p("@0 each UTXO's confirmation + 86,016 seconds").as_deref(),
        Some("Owner: 86,016 seconds after each deposit")
    );
    assert_eq!(
        p("@0 each UTXO's confirmation + 172,800 seconds").as_deref(),
        Some("Owner: about 2 days after each deposit")
    );
}

#[test]
fn w3e_forms_not_read_are_none() {
    let l = |paths: &str| {
        format!(
            "member (1, 0) [card 0011aabb]: chain 2, change chain 3; {paths}; shape 1 (id 01020304)"
        )
    };
    let p = |paths: &str| plain_conditions(&l(paths), true);
    // A seat is `@` and digits.
    assert_eq!(p("@ any time"), None);
    assert_eq!(p("@x any time"), None);
    // A quorum is 1 to n.
    assert_eq!(p("0 of @0, @1 any time"), None);
    assert_eq!(p("3 of @0, @1 any time"), None);
    // A date is YYYY-MM-DD.
    for bad in [
        "2031-01-0",
        "2031-0x-01",
        "2031x01-01",
        "2031-01x01",
        "20310101xx",
    ] {
        assert_eq!(p(&format!("@0 from {bad}")), None, "{bad}");
    }
    // A count is digits (and commas) only.
    assert_eq!(p("@0 each UTXO's confirmation + +5 blocks"), None);
    assert_eq!(p("@0 each UTXO's confirmation + -5 blocks"), None);
    assert_eq!(p("@0 from height +5"), None);
    // A keyless path.
    assert_eq!(
        p("no key any time; @0 from 2031-01-01").as_deref(),
        Some("No key: any time · Heir: from 2031-01-01")
    );
    // A label that is not mr's member label.
    let shape = "shape 1 (id 01020304)";
    assert_eq!(
        plain_conditions(&format!("x; @0 any time; {shape}"), true),
        None
    );
    assert_eq!(
        plain_conditions(
            &format!("member (1, 0) [card 0011aabb]; @0 any time; {shape}"),
            true
        ),
        None
    );
    assert_eq!(
        plain_conditions(
            "member (1, 0) [card 0011aabb]: chain 2, change chain 3; @0 any time; x",
            true
        ),
        None
    );
}

/// W-F2 (walk F 2026-11-22): mr's wait label carries " (<a> to <b> days)"
/// after the unit; the rule read "days)" as the unit and gave no line.
#[test]
fn wf2_wait_label_with_mr_day_range_reads() {
    let walk = "member (0, 0) [card 433b1845]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 26,280 blocks (164 to 201 days); shape 0 (id c4456e04)";
    assert_eq!(
        plain_conditions(walk, false).as_deref(),
        Some(
            "Owner: any time · Heir or emergency key: 26,280 blocks (164 to 201 days) after each deposit"
        )
    );
    // Every range unit mr prints (days, hours, minutes; "1 block"), built by mr's own text.
    for n in [1i128, 6, 144, 4_320, 26_280] {
        let wait = mr_codec::hot::blocks_wait_text(n);
        let label = format!(
            "member (0, 0) [card 433b1845]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + {wait}; shape 0 (id c4456e04)"
        );
        assert_eq!(
            plain_conditions(&label, true),
            Some(format!("Owner: any time · Heir: {wait} after each deposit")),
            "{label}"
        );
    }
    // With a date lock joined by " and ".
    let both = "member (0, 0) [card 433b1845]: chain 0, change chain 1; @0 any time; @1 from height 1,260,000 (estimated between 2043-08-27 and 2045-06-02) and each UTXO's confirmation + 4,320 blocks (27 to 33 days); shape 0 (id c4456e04)";
    assert_eq!(
        plain_conditions(both, true).as_deref(),
        Some(
            "Owner: any time · Heir: from about 2043-2045 and 4,320 blocks (27 to 33 days) after each deposit"
        )
    );
}

/// W-F2: the other reader of mr's lock labels (wallet::label) takes the range too.
#[test]
fn wf2_read_label_takes_mr_day_range() {
    let wait = mr_codec::hot::blocks_wait_text(26_280);
    let label = format!(
        "member (0, 0) [card 433b1845]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + {wait}; shape 0 (id c4456e04)"
    );
    assert_eq!(
        refugium_view::wallet::label::read_label(&label).and_then(|r| r.wait_blocks),
        Some(26_280),
        "{label}"
    );
}

/// W-F2: a parenthesis that is not mr's " (<a> to <b> <unit>)" range is not read.
#[test]
fn wf2_wait_label_with_bad_range_is_not_read() {
    for bad in [
        "4,320 blocks (bogus)",
        "4,320 blocks (27 to 33 weeks)",
        "4,320 blocks (27 to 33)",
        "4,320 blocks (x to 33 days)",
        "4,320 blocks (27 to y days)",
        "4,320 blocks (27 to 33 days",
        "4,320 blocks (27 to 33 days))",
    ] {
        let label = format!(
            "member (0, 0) [card 433b1845]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + {bad}; shape 0 (id c4456e04)"
        );
        assert_eq!(plain_conditions(&label, true), None, "{label}");
    }
}
