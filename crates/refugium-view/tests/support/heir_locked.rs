//! Start with exported v9 descriptors and drive the same payment screen and PSBT checks as C19.
use super::*;
#[path = "locked.rs"]
mod fixture;
fn wallet(k: usize, h: u64, n: u64) -> (Rig, Vec<String>) {
    let all = fixture::watch();
    let list = outs(&receive(&all, k), &[(1, "0.30000000", n)]);
    let mut r = Rig::new(all, &list);
    if h != TIP {
        r.tip = h;
        r.read(&list);
    }
    (r, list)
}
#[test]
fn lw_send_off() {
    for k in 0..7 {
        let (r, _) = wallet(k, TIP, 301);
        let v = r.view();
        let item = &v.from[0];
        assert!(!item.selectable);
        assert!(
            item.reason
                .as_deref()
                .unwrap()
                .starts_with("Nobody can spend these coins yet"),
            "{k}"
        );
    }
}
fn pay(r: &mut Rig, list: &[String], seq: u32, locktime: u32) -> String {
    r.fill();
    r.build(
        list,
        &Psbt {
            locktime,
            ..one(seq)
        },
        false,
    );
    assert_eq!(funded_call(&r.sc).1["locktime"], locktime);
    r.view().review.unwrap().not_signed
}
#[test]
fn lw_send_block() {
    for h in [400000, 500000] {
        let (mut r, list) = wallet(0, h, 301);
        r.from(0);
        let c = r.choices();
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].label, "Those whose block has come");
        assert!(c[0].chosen);
        assert!(c[0].lines[0].starts_with(if h == 400000 {
            "A date has come: block 400,000. Not yet: block 500,000."
        } else {
            "All blocks have come: block 400,000 and block 500,000."
        }));
        assert!(
            pay(&mut r, &list, TODAY, h as u32)
                .contains("by those whose lock has come: block 400,000")
        );
    }
}
#[test]
fn lw_send_rest() {
    let (mut r, list) = wallet(2, TIP, 26280);
    r.from(2);
    let c = r.choices();
    assert_eq!(c.len(), 2);
    assert!(c[0].chosen && c[1].off.is_some());
    assert!(
        c[0].label
            .starts_with("One key alone, once the money has rested 26,280")
    );
    assert!(pay(&mut r, &list, 26280, 0).contains("by one key alone whose money must rest 26,280"));
}
#[test]
fn lw_send_rest_and_date() {
    assert!(!wallet(3, 1259999, 52560).0.view().from[0].selectable);
    let (mut r, list) = wallet(3, 1260000, 52560);
    r.from(3);
    assert!(r.choices()[0].label.ends_with("and its date has come"));
    assert!(
        pay(&mut r, &list, 52560, 1260000).contains("and whose date, block 1,260,000, has come")
    );
}
#[test]
fn lw_send_choice_stays() {
    let (mut r, list) = wallet(6, TIP, 26280);
    r.from(6);
    assert!(r.choices()[0].off.is_some() && r.choices()[1].chosen);
    r.tip = 1260000;
    r.read(&list);
    assert!(r.choices()[0].off.is_none() && r.choices()[1].chosen);
    assert!(r.choose(0));
    r.tip = TIP;
    r.read(&list);
    assert!(r.choices()[1].chosen);
}
fn read_at(r: &mut Rig, list: &[String], time: u64) {
    r.sc.reply(Method::GetBlockchainInfo, tip_reply(r.tip, time));
    r.sc.reply(Method::GetWalletInfo, walletinfo(0));
    r.sc.reply_text(Method::ListUnspent, &unspent(list));
    r.sc.reply_text(Method::GetBalances, &balances("0.00000000", "0.00000000"));
    read(&mut r.b, &r.m, &mut r.node, &r.sc).unwrap();
    r.sc.clear();
}
fn payment(
    r: &mut Rig,
    list: &[String],
    time: u64,
    seq: u32,
    locktime: u32,
    change: bool,
) -> refugium_view::send::Review {
    r.fill();
    if change {
        r.s.set_everything(false);
        assert!(!r.s.edit_amount("0.1"));
    }
    r.sc.reply(Method::GetBlockchainInfo, tip_reply(r.tip, time));
    script_validate(&r.sc, PAY, true);
    script_addressinfo(&r.sc, PAY, false);
    if change {
        script_change(&r.sc, 0);
    }
    script_unspent(&r.sc, list);
    if seq == 4254304 {
        r.sc.reply(Method::GetBlockHash, json!(format!("{:064x}", 1)));
        r.sc.reply(
            Method::GetBlockHeader,
            json!({"mediantime":TIP_TIME-30720000}),
        );
    }
    Psbt {
        inputs: vec![(1, "0.30000000", seq)],
        locktime,
        ..if change { part() } else { one(seq) }
    }
    .script(&r.sc);
    let api = AskingFirst::over(change_api());
    build(&mut r.s, &r.b, &r.m, &mut r.node, &r.sc, &api).unwrap();
    assert!(api.asked.lock().unwrap().is_empty());
    let v = r.view();
    assert_eq!(funded_call(&r.sc).1["locktime"], locktime);
    v.review.clone().unwrap_or_else(|| panic!("{v:?}"))
}
#[test]
fn lw_send_date() {
    let (mut r, list) = wallet(1, TIP, 301);
    read_at(&mut r, &list, 2000073600);
    assert!(!r.view().from[0].selectable);
    read_at(&mut r, &list, 2000073601);
    r.from(1);
    assert_eq!(r.choices()[0].label, "Those whose date has come");
    let result = payment(&mut r, &list, 2000073601, TODAY, 2000000000, false);
    assert!(
        result
            .not_signed
            .contains("by those whose lock has come: 19 May 2033")
    );
    assert!(!result.lines.join(" ").contains("The change,"));
}
#[test]
fn lw_send_both_kinds() {
    for i in 0..2 {
        let (mut r, list) = wallet(5, 1260000, 301);
        read_at(&mut r, &list, 2000073600);
        r.from(5);
        assert_eq!(
            r.choices()[1].off.as_deref(),
            Some("Nothing can be paid this way before 19 May 2033.")
        );
        read_at(&mut r, &list, 2000073601);
        assert!(r.choose(i));
        let result = payment(
            &mut r,
            &list,
            2000073601,
            TODAY,
            [1260000, 2000000000][i],
            true,
        );
        let text = result.lines.join(" ");
        assert!(text.contains("(block 1,260,000 and 19 May 2033)"), "{text}");
        assert!(
            result
                .not_signed
                .contains(["block 1,260,000", "19 May 2033"][i])
        );
        assert!(
            !result
                .not_signed
                .contains(["19 May 2033", "block 1,260,000"][i])
        );
    }
}
#[test]
fn lw_send_undone_blocks() {
    let (mut r, _) = wallet(0, 400000, 301);
    r.from(0);
    r.fill();
    r.sc.reply(Method::GetBlockchainInfo, tip_reply(399999, TIP_TIME));
    script_validate(&r.sc, PAY, true);
    script_addressinfo(&r.sc, PAY, false);
    r.press();
    assert!(!r.funded());
    assert!(
        format!("{:?}", r.view()).contains("Nothing can be paid this way before block 400,000")
    );
}
#[test]
fn lw_change_stays() {
    for (k, h, n, i, seq, lock, words) in [
        (
            0,
            400000,
            301,
            0,
            TODAY,
            400000,
            "goes back into this wallet",
        ),
        (2, TIP, 26280, 0, 26280, 0, "rested 26,280 blocks"),
        (2, TIP, 52560, 1, 52560, 0, "rested 52,560 blocks"),
        (
            3,
            1260000,
            52560,
            0,
            52560,
            1260000,
            "What has come stays open (block 1,260,000)",
        ),
        (
            6,
            1260000,
            26280,
            0,
            TODAY,
            1260000,
            "On a way to spend that asks for a rest",
        ),
        (
            6,
            1260000,
            26280,
            1,
            26280,
            0,
            "Those whose lock has come and who need no rest (block 1,260,000)",
        ),
        (6, TIP, 26280, 1, 26280, 0, "starts to rest again"),
    ] {
        let (mut r, list) = wallet(k, h, n);
        r.from(k);
        assert!(r.choose(i));
        let result = payment(&mut r, &list, TIP_TIME, seq, lock, true);
        let text = result.lines.join(" ");
        assert!(text.contains(words), "{text}");
        assert_eq!(text.contains("To keep it within reach"), seq != TODAY);
        assert_eq!(text.matches("The change,").count(), 1);
    }
}
fn custom_locked(body: &str, paths: &str, h: u64, n: u64) -> (Rig, Vec<String>) {
    let desc = |chain: u32| {
        (0..3).fold(format!("wsh({body})"), |s, i| {
            let key = LINES[21 + i].split_once('=').unwrap().1;
            s.replace(&format!("@{i}"), &format!("{key}/{chain}/*"))
        })
    };
    let label = format!(
        "member (0, 0) [card 0af3092e]: chain 0, change chain 1; {paths}; shape 0 (id 41a87051)"
    );
    let mut r = Rig::new(
        vec![wd(&label, &desc(0), false), wd("", &desc(1), true)],
        &[],
    );
    r.tip = h;
    let list = outs(&desc(0), &[(1, "0.30000000", n)]);
    if body.contains("4254304") {
        script_read(
            &r.sc,
            r.tip,
            &unspent(&list),
            &balances("0.00000000", "0.00000000"),
        );
        headers(&r.sc, 5);
        read(&mut r.b, &r.m, &mut r.node, &r.sc).unwrap();
        r.sc.clear();
    } else {
        r.read(&list);
    }
    (r, list)
}
#[test]
fn lw_send_off_but_open() {
    let (r, _) = custom_locked(
        "or_i(and_v(v:pkh(@0),and_v(v:older(100),after(1260000))),and_v(v:pkh(@1),and_v(v:older(100),after(2000000000))))",
        "@0 each UTXO's confirmation + 100 blocks and from height 1,260,000; @1 each UTXO's confirmation + 100 blocks and from 2033-05-18",
        1260000,
        100,
    );
    assert_eq!(
        r.view().from[0].reason.as_deref(),
        Some("These coins can be spent now, but this version cannot build the payment.")
    );
}
#[test]
fn lw_send_same_key() {
    let (mut r, list) = custom_locked(
        "or_i(and_v(v:pkh(@0),older(26280)),and_v(v:pkh(@0),after(1260000)))",
        "@0 each UTXO's confirmation + 26,280 blocks; @0 from height 1,260,000",
        TIP,
        26280,
    );
    r.from(0);
    assert!(r.choices()[0].off.is_some() && r.choices()[1].chosen);
    let line = pay(&mut r, &list, 26280, 0);
    assert!(!line.contains("1,260,000"));
}
#[test]
fn lw_change_same_block() {
    let (mut r, list) = custom_locked(
        "or_i(and_v(v:pkh(@0),after(1260000)),and_v(v:pkh(@1),and_v(v:older(52560),after(1260000))))",
        "@0 from height 1,260,000; @1 each UTXO's confirmation + 52,560 blocks and from height 1,260,000",
        1260000,
        52560,
    );
    r.from(0);
    assert!(r.choose(1));
    let text = payment(&mut r, &list, TIP_TIME, 52560, 1260000, true)
        .lines
        .join(" ");
    assert!(
        text.contains("What has come stays open (block 1,260,000)")
            && text.contains("Those whose lock has come and who need no rest (block 1,260,000)")
    );
}
#[test]
fn lw_change_days_together() {
    let (mut r, list) = custom_locked(
        "and_v(v:and_v(v:pkh(@0),pkh(@1)),older(4254304))",
        "@0, @1 each UTXO's confirmation + 30,720,000 seconds",
        TIP,
        301,
    );
    assert_eq!(r.view().from[0].reason.as_deref(), Some(UNREADABLE));
    day_read(&mut r, &list, 0);
    r.sc.clear();
    let text = payment(&mut r, &list, TIP_TIME, 4254304, 0, true)
        .lines
        .join(" ");
    assert!(
        text.contains("rested about 356 days") && text.contains("To keep it within reach"),
        "{text}"
    );
}

#[test]
fn lw_unreadable_label_or_descriptor() {
    for (path, words) in [
        ("and_v(v:pkh(@0),after(300))", "@0 unknown lock"),
        ("not_a_descriptor", "@0 from height 300"),
    ] {
        let (mut r, _) = custom_locked(path, words, TIP, 301);
        let v = r.view();
        assert!(!v.from[0].selectable);
        assert_eq!(
            v.from[0].reason.as_deref(),
            Some(refugium_words::send::NO_ANYTIME_TEXT)
        );
        assert!(!r.s.choose_from(&r.b, &r.m, &r.node, 0));
        assert!(v.signers.is_none());
    }
}

#[test]
fn lw_kits_quotes_the_screens() {
    let alice = include_str!("../goldens/kits/cover_v9_alice.txt");
    let bob = include_str!("../goldens/kits/cover_v9_bob.txt");
    let fay = include_str!("../goldens/kits/cover_v9_fay.txt");
    for (k, people) in [
        (0, vec![(alice, 0), (fay, 0)]),
        (1, vec![(alice, 0)]),
        (2, vec![(alice, 0), (fay, 1)]),
        (3, vec![(alice, 0)]),
        (4, vec![(alice, 0), (bob, 0)]),
        (5, vec![(alice, 0), (fay, 1)]),
        (6, vec![(fay, 0), (alice, 1)]),
    ] {
        let (mut r, list) = wallet(k, 1260000, 52560);
        read_at(&mut r, &list, 2000073601);
        r.from(k);
        let answers = r.choices();
        for (page, i) in people {
            let label = &answers[i].label;
            assert!(page.contains(&format!("\"{label}\"")), "{k}: {label}");
        }
    }
}
