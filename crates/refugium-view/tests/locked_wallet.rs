//! The seven locked signet wallets, read from the card and public records only.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use mr_codec::api::{self, ExportRequest, KeyRequest, ScriptedIo, WatchDescriptor};
use refugium_view::{
    epoch::Kind,
    wallet::{ChoiceInput, choice_text, picker_row, wallet_descriptor},
};
#[path = "support/locked.rs"]
mod locked;
const TIP: (u64, u64) = (331300, 1797724800);
const B1: &str = "block 1,260,000, estimated between 2043-09-28 and 2045-07-04";
const REST: &str = "26,280 blocks (164 to 201 days) after it confirms";
fn watch() -> Vec<WatchDescriptor> {
    let (card, plates, checks) = locked::records();
    let keys = plates;
    let req = ExportRequest {
        seat_checks: api::SeatCheckRequest {
            seat_check: checks
                .iter()
                .map(|x| mr_codec::seatcheck::parse(x).unwrap())
                .collect(),
        },
        card,
        keys: KeyRequest {
            keys,
            ..Default::default()
        },
        height: Some(331300),
        time: Some(1797724800),
        ..Default::default()
    };
    let out = api::export(req, api::Network::Signet, &mut ScriptedIo::new(""));
    assert_eq!(out.code(), 0, "{}", out.stderr().as_str());
    out.result.ok().unwrap().1
}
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
