use super::*;
use CoinAt::*;
use Opens::*;
const TIP: Tip = Tip {
    height: 331300,
    time: 1797724800,
};
const A: &str = "0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798";
const B: &str = "02c6047f9441ed7d6d3045406e95c07cd85c778e4b8cef3ca7abac09b95c709ee5";
// not words: Test fixture or assertion, never displayed in the wallet.
const BLOCK: &str = "block 400,000, estimated between 2028-03-17 and 2028-05-03";
// not words: Test fixture or assertion, never displayed in the wallet.
const FAR: &str = "block 1,260,000, estimated between 2043-09-28 and 2045-07-04";
// not words: Test fixture or assertion, never displayed in the wallet.
const WAIT: &str = "26,280 blocks (164 to 201 days) after it confirms";
// not words: Test fixture or assertion, never displayed in the wallet.
const REST: &str = "block 357,280, estimated between 2027-06-09 and 2027-06-27";
// not words: Test fixture or assertion, never displayed in the wallet.
const H: &str = "from height 400,000";
// not words: Test fixture or assertion, never displayed in the wallet.
const F: &str = "from height 1,260,000";
// not words: Test fixture or assertion, never displayed in the wallet.
const D: &str = "from 2033-05-18";
const W: &str = "each UTXO's confirmation + 26,280 blocks";
const V: &str = "each UTXO's confirmation + 52,560 blocks";
fn label(paths: &str) -> String {
    format!("member (0,0): chain 0; {paths}; shape 0")
}
fn read(a: &str, la: &str, b: &str, lb: &str) -> Locked {
    let mut p = format!("and_v(v:pk({A}),{a})");
    let mut l = format!("@0 {la}");
    if !b.is_empty() {
        p = format!("or_i({p},and_v(v:pk({B}),{b}))");
        l += &format!("; @1 {lb}");
    }
    Locked::read(&format!("wsh({p})"), &label(&l)).unwrap()
}
fn coin(n: u64) -> CoinAt {
    Confirmed {
        height: 331301 - n,
        before: None,
    }
}
#[test]
fn lw_when_block() {
    let x = read("after(400000)", H, "after(500000)", "from height 500,000");
    assert_eq!(x.opens(New, TIP), Later(BLOCK.into()));
    assert!(matches!(
        x.opens(
            New,
            Tip {
                height: 399999,
                ..TIP
            }
        ),
        Later(_)
    ));
    assert_eq!(
        x.opens(
            New,
            Tip {
                height: 400000,
                ..TIP
            }
        ),
        Now
    );
}
#[test]
fn lw_when_date() {
    let x = read("after(2000000000)", D, "", "");
    for time in [TIP.time, 2000073600] {
        assert_eq!(
            x.opens(New, Tip { time, ..TIP }),
            Later("19 May 2033".into())
        );
    }
    assert_eq!(
        x.opens(
            New,
            Tip {
                time: 2000073601,
                ..TIP
            }
        ),
        Now
    );
}
#[test]
fn lw_when_rest() {
    let x = read("older(26280)", W, "older(52560)", V);
    assert_eq!(x.opens(New, TIP), Later(WAIT.into()));
    assert_eq!(
        x.opens(Unconfirmed, TIP),
        Later(WAIT.replace("it confirms", "they confirm"))
    );
    assert_eq!(x.opens(coin(301), TIP), Later(REST.into()));
    assert!(matches!(x.opens(coin(26279), TIP), Later(_)));
    assert_eq!(x.opens(coin(26280), TIP), Now);
}
#[test]
fn lw_when_rest_and_date() {
    let x = read(
        "and_v(v:older(52560),after(1260000))",
        &format!("{F} and {V}"),
        "",
        "",
    );
    assert_eq!(
        x.opens(New, TIP),
        Later(format!(
            "{FAR}, and at least 52,560 blocks (328 to 402 days) after it confirms"
        ))
    );
    assert_eq!(x.opens(coin(301), TIP), Later(FAR.into()));
}
#[test]
fn lw_when_both_kinds() {
    let x = read("after(1260000)", F, "after(2000000000)", D);
    assert_eq!(
        x.opens(New, TIP),
        Later(format!("{FAR}, or 19 May 2033, whichever comes first"))
    );
}
#[test]
fn lw_when_rest_or_date() {
    let x = read("older(26280)", W, "after(1260000)", F);
    assert_eq!(
        x.opens(New, TIP),
        Later(format!("{WAIT}, or {FAR}, whichever comes first"))
    );
    assert_eq!(x.opens(coin(301), TIP), Later(REST.into()));
}
#[test]
fn lw_when_block_and_day_wait() {
    let x = read(
        "and_v(v:older(4254304),after(1260000))",
        &format!("{F} and each UTXO's confirmation + 30,720,000 seconds"),
        "",
        "",
    );
    assert_eq!(
        x.opens(New, TIP),
        Later(format!(
            "{FAR}, and at least about 356 days after it confirms"
        ))
    );
    assert_eq!(x.opens(coin(301), TIP), Unread);
    let tip = Tip {
        height: 1260000,
        ..TIP
    };
    for delta in [0, 1] {
        let at = Confirmed {
            height: 1259999,
            before: Some(tip.time as u64 - 30720000 + delta),
        };
        assert_eq!(x.opens(at, tip) == Now, delta == 0);
    }
}
#[test]
fn lw_never() {
    let n = "from height 490,000,000 (estimated after the year 9999)";
    assert_eq!(read("after(490000000)", n, "", "").opens(New, TIP), Never);
    assert_eq!(
        read("after(490000000)", n, "after(400000)", H).opens(New, TIP),
        Later(BLOCK.into())
    );
    assert_eq!(
        read(
            "and_v(v:older(100),after(490000000))",
            &format!("{n} and each UTXO's confirmation + 100 blocks"),
            "",
            ""
        )
        .opens(coin(301), TIP),
        Never
    );
}
#[test]
fn lw_open_wallet_is_not_locked() {
    let d = format!("wsh(or_i(pk({A}),and_v(v:pk({B}),after(400000))))");
    for who in ["@0", "2 of @0, @1"] {
        assert!(Locked::read(&d, &label(&format!("{who} any time; @1 {H}"))).is_none());
    }
    for d in ["tr(", "wsh(?)"] {
        assert!(Locked::read(d, &label(&format!("@1 {H}"))).is_none());
    }
}

#[test]
fn lw_who_multi() {
    let c = "02f9308a019258c31049344f85f89d5229b531c845836f99b08601f113bce036f9";
    let d = format!("wsh(and_v(v:multi(2,{A},{B},{c}),after(1260000)))");
    let w = Locked::read(&d, &label(&format!("2 of @0, @1, @2 {F}"))).unwrap();
    assert_eq!(
        w.rows(TIP),
        [("2 of 3 keys".to_owned(), format!("from {FAR}"))]
    );
}
