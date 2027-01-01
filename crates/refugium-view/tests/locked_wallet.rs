//! The seven locked signet wallets, read from the card and public records only.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use mr_codec::api::WatchDescriptor;
use refugium_view::{
    epoch::Kind,
    wallet::{ChoiceInput, choice_text, picker_row, wallet_descriptor},
};
#[path = "support/locked.rs"]
mod locked;
const TIP: (u64, u64) = (331300, 1797724800);
const B1: &str = "block 1,260,000, estimated between 2043-09-28 and 2045-07-04";
const REST: &str = "26,280 blocks (164 to 201 days) after it confirms";
use locked::watch;
fn choice(
    descs: &[WatchDescriptor],
    k: usize,
    e: u64,
    kind: Kind,
    (blocks, mediantime): (u64, u64),
) -> ChoiceInput<'_> {
    let d = wallet_descriptor(descs, k, e).unwrap();
    ChoiceInput {
        k,
        e,
        kind,
        refuge: "Savings",
        suggested: kind == Kind::TakesDeposits,
        label: &d.label,
        descriptor: &d.descriptor,
        roles_known: false,
        blocks,
        mediantime,
        date_passed: false,
    }
}
fn line(i: &ChoiceInput<'_>) -> String {
    choice_text(i, &|_| panic!("locked dates use full estimates"))
}
fn later(when: &str) -> String {
    format!(
        "Nobody can spend what you send here at first, not even you. The earliest that anybody can is {when}."
    )
}
fn open(locks: &str) -> String {
    format!(
        "Money sent here can be spent as soon as it confirms, by those whose lock has come and who need no rest: {locks}."
    )
}
#[test]
fn lw_receive_line() {
    let descs = watch();
    for (k, when) in [
        "block 400,000, estimated between 2028-03-17 and 2028-05-03",
        "19 May 2033",
        REST,
        &format!("{B1}, and at least 52,560 blocks (328 to 402 days) after it confirms"),
        B1,
        &format!("{B1}, or 19 May 2033, whichever comes first"),
        &format!("{REST}, or {B1}, whichever comes first"),
    ]
    .into_iter()
    .enumerate()
    {
        let i = choice(&descs, k, 0, Kind::TakesDeposits, TIP);
        assert_eq!(line(&i), later(when), "{k}");
        let known = ChoiceInput {
            roles_known: true,
            ..i
        };
        assert_eq!(line(&known), later(when));
    }
}
#[test]
fn lw_receive_chosen_epochs() {
    let d = watch();
    let near = (380000, 1826944800);
    assert_eq!(
        line(&choice(&d, 0, 1, Kind::TakesDeposits, near)),
        later("block 452,560, estimated between 2029-03-15 and 2029-05-05")
    );
    assert_eq!(
        line(&choice(&d, 0, 2, Kind::Later, TIP)),
        later("block 505,120, estimated between 2030-02-08 and 2030-06-09")
    );
    assert_eq!(
        line(&choice(&d, 0, 0, Kind::InsideLead, near)),
        later("block 400,000, estimated between 2028-04-03 and 2028-04-17")
    );
}
#[test]
fn lw_receive_chosen_open() {
    let d = watch();
    assert_eq!(
        line(&choice(&d, 0, 0, Kind::Open, (400000, TIP.1))),
        open("block 400,000")
    );
    assert_eq!(
        line(&choice(&d, 5, 0, Kind::Open, (1260000, 2000073601))),
        open("block 1,260,000 and 19 May 2033")
    );
    assert_eq!(
        line(&choice(&d, 3, 0, Kind::Open, (1260000, TIP.1))),
        later("52,560 blocks (328 to 402 days) after it confirms")
    );
}
#[test]
fn lw_picker() {
    let d = watch();
    let i = choice(&d, 1, 0, Kind::TakesDeposits, TIP);
    let row = picker_row(&i);
    assert_eq!(
        row.text,
        "Nobody can spend a deposit at first. The earliest that anybody can is 19 May 2033."
    );
    assert!(row.hover.is_empty());
    assert_eq!(
        picker_row(&choice(&d, 0, 0, Kind::Open, (400000, TIP.1))).text,
        open("block 400,000")
    );
    let label = i.label.replace(
        "from 2033-05-18",
        "from height 490,000,000 (estimated after the year 9999)",
    );
    let desc = i
        .descriptor
        .split('#')
        .next()
        .unwrap()
        .replace("2000000000", "490000000");
    let row = picker_row(&ChoiceInput {
        descriptor: &desc,
        label: &label,
        ..i
    });
    assert!(!row.enabled && row.tag.is_empty() && !row.label.contains("suggested"));
    assert_eq!(row.text, refugium_words::wallet::LW_11);
}

use refugium_view::balance::FirstEpoch;
use refugium_view::dashboard::format::{Dating, Tip};
use refugium_view::dashboard::grid::{Grid, GridCoin, GridRead, GridWallet, banner, texts};
use refugium_view::epoch::EpochValues;
use refugium_view::wallet::{Coin, WalletInput, WalletScreen, wallet_screen};
use refugium_words::wallet as w;
fn page(d: &WatchDescriptor, confirmations: u64, (blocks, mediantime): (u64, u64)) -> WalletScreen {
    wallet_screen(&WalletInput {
        refuge: "Savings",
        e: 0,
        label: &d.label,
        descriptor: &d.descriptor,
        roles_known: true,
        coins: &[Coin {
            before: None,
            sats: 100_000,
            confirmations,
            block_time: None,
            change: false,
            from_me: None,
        }],
        blocks,
        mediantime,
        kind: Some(Kind::TakesDeposits),
        d: &FirstEpoch::Epoch(0),
        move_target: false,
        date_passed: false,
    })
}
fn grid(d: &WatchDescriptor, n: Option<u64>, (blocks, mediantime): (u64, u64)) -> GridRead {
    GridRead {
        refuges: vec!["Savings".into()],
        wallets: vec![GridWallet {
            k: 0,
            e: 0,
            s: 0,
            label: d.label.clone(),
            descriptor: d.descriptor.clone(),
            coins: n
                .into_iter()
                .map(|confirmations| GridCoin {
                    before: None,
                    sats: 100_000,
                    confirmations,
                    txid: "ab".repeat(32),
                    vout: 0,
                    time: None,
                })
                .collect(),
        }],
        epochs: EpochValues {
            blocks,
            mediantime,
            d: vec![FirstEpoch::Epoch(0)],
            o: vec![FirstEpoch::Epoch(0)],
            limit: vec![None],
            time_axis: vec![None],
        },
        set_id: String::new(),
        complete: true,
        roles_known: true,
    }
}
#[test]
fn lw_wallet_screen() {
    let d = watch();
    for k in 0..7 {
        let s = page(wallet_descriptor(&d, k, 0).unwrap(), 301, TIP);
        assert!(
            s.note.as_ref().is_some_and(|n| !n.solid
                && n.body
                    .starts_with("Nobody can spend these coins yet, not even you.")),
            "{k}: {:?}",
            s.note
        );
        assert!(s.card.is_empty() && s.who_lead.is_empty() && !s.who.is_empty());
        assert!(!format!("{s:?}").to_lowercase().contains("heir"));
    }
}
#[test]
fn lw_wallet_screen_open() {
    let d = watch();
    let s = page(wallet_descriptor(&d, 0, 0).unwrap(), 301, (400000, TIP.1));
    assert_eq!(s.note.unwrap().body, w::LW_04);
    assert_eq!(
        s.who[0],
        ("One key alone".into(), "since block 400,000".into())
    );
    assert!(
        s.who[1]
            .1
            .starts_with("from block 500,000, estimated between")
    );
    assert_eq!(s.tile_state, w::LW_08);
    assert_eq!(s.activity[0].opens, "open");
}
#[test]
fn lw_wallet_screen_two_dates() {
    let d = watch();
    for (tip, state) in [
        (TIP, w::LW_09),
        ((331300, 2000073601), w::LW_14),
        ((1260000, 2000073601), w::LW_15),
    ] {
        let s = page(wallet_descriptor(&d, 5, 0).unwrap(), 301, tip);
        assert_eq!(s.tile_state, state);
        assert!(s.tile_caption.contains("19 May 2033"));
    }
}
#[test]
fn lw_who_rows() {
    let d = watch();
    let s = page(wallet_descriptor(&d, 4, 0).unwrap(), 301, TIP);
    assert_eq!(s.who[0], ("2 keys together".into(), format!("from {B1}")));
    let rest = wallet_descriptor(&d, 3, 0).unwrap();
    for (tip, start) in [
        (TIP, format!("from {B1}")),
        ((1260000, TIP.1), "since block 1,260,000".into()),
    ] {
        let s = page(rest, 301, tip);
        assert_eq!(
            s.who[0],
            (
                "One key alone".into(),
                format!(
                    "{start}, and at least 52,560 blocks (328 to 402 days) after each deposit confirms"
                )
            )
        );
    }
}
#[test]
fn lw_grid() {
    let d = watch();
    let rest = wallet_descriptor(&d, 2, 0).unwrap();
    for (n, word) in [
        (Some(301), "Funded"),
        (Some(26280), "Open now"),
        (None, "Empty"),
    ] {
        let g = Grid::build(&grid(rest, n, TIP));
        let tag = g.cell(0, 0).unwrap().tag.unwrap();
        assert_eq!(texts::tag_word(tag), word);
        assert!(!tag.warns());
    }
}
#[test]
fn lw_grid_calendar_boundary() {
    let d = watch();
    for (time, open) in [(2000000001, false), (2000073600, false), (2000073601, true)] {
        let g = Grid::build(&grid(
            wallet_descriptor(&d, 1, 0).unwrap(),
            Some(301),
            (331300, time),
        ));
        let t = g
            .cell_text(
                0,
                0,
                Dating::Live(Tip {
                    time: time as i64,
                    height: 331300,
                }),
            )
            .unwrap();
        let text = format!("{t:?}");
        assert_eq!(
            texts::tag_word(g.cell(0, 0).unwrap().tag.unwrap()),
            if open { "Open now" } else { "Funded" }
        );
        assert!(
            !text.contains("heir") && text.contains("19 May 2033"),
            "{text}"
        );
        if !open {
            assert!(!text.contains("open now") && !text.contains("opened "));
        }
    }
}
#[test]
fn lw_no_banner() {
    let d = watch();
    let mut read = grid(
        wallet_descriptor(&d, 0, 0).unwrap(),
        Some(1),
        (400001, TIP.1),
    );
    read.epochs.o[0] = FirstEpoch::Epoch(1);
    assert!(banner::arrived(&read).is_empty());
    let w = &mut read.wallets[0];
    w.label = w.label.replacen("@0 from", "@0 any time; @0 from", 1);
    assert!(!banner::arrived(&read).is_empty());
}

#[test]
fn lw_actions() {
    use refugium_view::wallet::{ActionsInput, actions, read_label};
    let all = watch();
    for k in 0..7 {
        let d = wallet_descriptor(&all, k, 0).unwrap();
        let r = read_label(&d.label);
        for open in [true, false] {
            let a = actions(&ActionsInput {
                locked_send: Some(if open { Ok(()) } else { Err(w::LW_01.into()) }),
                never_opens: false,
                refuge: "Savings",
                e: 0,
                no_read: None,
                reading: r.as_ref(),
                descriptor: &d.descriptor,
                confirmed_coins: true,
                d: &FirstEpoch::Epoch(0),
                independent_path_open: false,
                kind: Some(Kind::TakesDeposits),
                target_listed: true,
                target_pending: false,
                no_any_time_text: "legacy",
                suggested: Some(0),
                receive_listed: true,
                receive_kind: Some(Kind::TakesDeposits),
                receive_ack: false,
                needs_tick_read: false,
            });
            assert_eq!(a.controls[1].enabled, open);
            for ctl in &a.controls[2..] {
                assert!(!ctl.enabled);
                assert_eq!(ctl.line, w::LW_03);
            }
        }
    }
}
#[test]
fn lw_variant_move() {
    use refugium_view::variants::{ButtonInput, button};
    let all = watch();
    let d = wallet_descriptor(&all, 0, 0).unwrap();
    let mut i = ButtonInput {
        target_descriptor: &d.descriptor,
        target_label: &d.label,
        refuge: "Savings",
        e: 0,
        slot: 1,
        job_line: None,
        d: &FirstEpoch::Epoch(0),
        o: &FirstEpoch::Epoch(0),
        confirmed_coins: true,
        descriptor: &d.descriptor,
        label: &d.label,
        target_listed: true,
    };
    assert_eq!(button(&i).reason.as_deref(), Some(w::LW_57));
    i.target_descriptor = "tr(...)";
    assert_eq!(button(&i).reason.as_deref(), Some(w::LW_67));
}
#[test]
fn lw_day_wait_unread() {
    let all = watch();
    let mut d = wallet_descriptor(&all, 1, 0).unwrap().clone();
    d.label = d.label.replace(
        "from 2033-05-18",
        "each UTXO's confirmation + 30,720,000 seconds",
    );
    d.descriptor = d
        .descriptor
        .split('#')
        .next()
        .unwrap()
        .replace("after(2000000000)", "older(4254304)");
    let s = page(&d, 301, TIP);
    assert_eq!(s.note.unwrap().body, refugium_words::send::MISSING_TIMES);
    assert_eq!(s.rows, [s.total]);
    assert!(s.activity[0].opens.is_empty());
    let mut read = grid(&d, Some(301), TIP);
    let g = Grid::build(&read);
    assert_eq!(
        texts::tag_word(g.cell(0, 0).unwrap().tag.unwrap()),
        "Funded"
    );
    for gap in [1, 0] {
        read.wallets[0].coins[0].before = Some(TIP.1 - 30720000 + gap);
        let g = Grid::build(&read);
        assert_eq!(
            texts::tag_word(g.cell(0, 0).unwrap().tag.unwrap()),
            if gap == 0 { "Open now" } else { "Funded" }
        );
    }
}

#[test]
fn lw_wallet_screen_ring() {
    let all = watch();
    let d = wallet_descriptor(&all, 2, 0).unwrap();
    for n in [301, 26280] {
        let g = Grid::build(&grid(d, Some(n), TIP));
        let c = g.cell(0, 0).unwrap();
        let ring = c.ring().unwrap();
        assert!(!ring.amber);
        assert_eq!(ring.arc.is_none(), n == 26280);
        assert_eq!(
            texts::tag_word(c.tag.unwrap()),
            if n == 301 { "Funded" } else { "Open now" }
        );
        assert!(g.cell_warn(0, 0).is_none());
        let s = page(d, n, TIP);
        assert!(!s.lanes[0].near);
        assert_eq!(s.rows[0], s.lanes[0].note);
        assert!(s.rows[0].contains(if n == 301 {
            "nobody can spend it before"
        } else {
            "can be spent now"
        }));
    }
}
#[test]
fn lw_grid_variant() {
    let all = watch();
    let mut read = grid(wallet_descriptor(&all, 2, 0).unwrap(), Some(301), TIP);
    let mut other = read.wallets[0].clone();
    other.s = 1;
    other.coins[0].confirmations = 26280;
    read.wallets.push(other);
    let g = Grid::build(&read);
    let cell = g.cell(0, 0).unwrap();
    assert_eq!(cell.first.unwrap().slot, 1);
    assert_eq!(texts::tag_word(cell.tag.unwrap()), "Open now");
    let text = g
        .cell_text(
            0,
            0,
            Dating::Live(Tip {
                time: TIP.1 as i64,
                height: TIP.0 as i64,
            }),
        )
        .unwrap();
    assert!(format!("{text:?}").contains(w::LW_59));
}

#[test]
fn lw_only_unconfirmed() {
    use refugium_view::wallet::{ActionsInput, actions, read_label};
    let all = watch();
    let d = wallet_descriptor(&all, 0, 0).unwrap();
    let tip = (400000, TIP.1);
    assert_eq!(page(d, 0, tip).note.unwrap().body, open("block 400,000"));
    let g = Grid::build(&grid(d, Some(0), tip));
    assert_eq!(
        texts::tag_word(g.cell(0, 0).unwrap().tag.unwrap()),
        "Funded"
    );
    let r = read_label(&d.label);
    let a = actions(&ActionsInput {
        locked_send: Some(Ok(())),
        never_opens: false,
        refuge: "Savings",
        e: 0,
        no_read: None,
        reading: r.as_ref(),
        descriptor: &d.descriptor,
        confirmed_coins: false,
        d: &FirstEpoch::Epoch(0),
        independent_path_open: false,
        kind: Some(Kind::TakesDeposits),
        target_listed: true,
        target_pending: false,
        no_any_time_text: "legacy",
        suggested: Some(0),
        receive_listed: true,
        receive_kind: Some(Kind::TakesDeposits),
        receive_ack: false,
        needs_tick_read: false,
    });

    assert!(!a.controls[1].enabled);
    assert_eq!(a.controls[1].line, w::NO_CONFIRMED_COINS);
}

#[path = "regtest_support/cards.rs"]
mod skp_cards;
mod watch_support;

#[test]
fn skp_locked_group_in_keys() {
    use mr_codec::api::{self, ExportRequest, KeyRequest, Network, ScriptedIo};
    // The same two-of-three policy, with a date so it appears on the locked screen.
    let made = skp_cards::mint(
        "wsh(and_v(v:multi(2,@0,@1,@2),after(400000)))",
        3,
        331300,
        1797724800,
        skp_cards::Delta::Blocks(52560),
    );
    let req = ExportRequest {
        card: made.card.split_whitespace().map(str::to_owned).collect(),
        keys: KeyRequest {
            keys: made.plates,
            ..Default::default()
        },
        height: Some(331300),
        time: Some(1797724800),
        ..Default::default()
    };
    let ds = api::export(req, Network::Signet, &mut ScriptedIo::new(""))
        .result
        .ok()
        .unwrap()
        .1;
    let d = wallet_descriptor(&ds, 0, 0).unwrap();
    let s = wallet_screen(&WalletInput {
        refuge: "Savings",
        e: 0,
        label: &d.label,
        descriptor: &d.descriptor,
        roles_known: false,
        coins: &[],
        blocks: TIP.0,
        mediantime: TIP.1,
        kind: Some(Kind::TakesDeposits),
        d: &FirstEpoch::Epoch(0),
        move_target: false,
        date_passed: false,
    });
    assert_eq!(s.who.len(), 1);
    assert_eq!(s.who[0].0, "2 of 3 keys");
    assert!(s.who[0].1.contains("400,000"));
    assert!(!line(&choice(&ds, 0, 0, Kind::TakesDeposits, TIP)).contains("people"));
}
