//! A locked wallet whose way to spend needs a group of keys is told as locked.
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]
#[path = "regtest_support/cards.rs"]
mod cards;
mod watch_support;
use cards::Delta;
use mr_codec::api::{self, ExportRequest, KeyRequest, ScriptedIo};
use refugium_view::{
    dashboard::format::Tip,
    epoch::Kind,
    wallet::{
        ChoiceInput, choice_text,
        locked::{CoinAt, Locked},
        wallet_descriptor,
    },
};
#[test]
fn a_locked_wallet_with_any_key_group_is_told() {
    for (t, n) in [
        ("and_v(v:pk(@0),and_v(v:multi(1,@1,@2),after(400000)))", 3),
        (
            "or_i(and_v(v:pk(@0),after(400000)),and_v(v:pk(@1),and_v(v:multi(1,@2,@3),after(500000))))",
            4,
        ),
        ("and_v(or_c(multi(2,@0,@1,@2),v:pkh(@3)),after(400000))", 4),
        (
            "and_v(v:multi(1,@0,@1),and_v(v:multi(1,@2,@3),after(400000)))",
            4,
        ),
        (
            "and_v(v:multi(1,@0,@1,@2),and_v(v:multi(1,@3,@4,@5),after(400000)))",
            6,
        ),
    ] {
        let t = format!("wsh({t})");
        let m = cards::mint(&t, n, 331300, 1797724800, Delta::Blocks(52560));
        let req = ExportRequest {
            card: m.card.split(' ').map(str::to_owned).collect(),
            keys: KeyRequest {
                keys: m.plates.clone(),
                ..Default::default()
            },
            height: Some(331300),
            time: Some(1797724800),
            ..Default::default()
        };
        let out = api::export(req, api::Network::Signet, &mut ScriptedIo::new(""));
        let descs = out.result.ok().unwrap().1;
        let d = wallet_descriptor(&descs, 0, 0).unwrap();
        println!("LABEL {}", d.label);
        let i = ChoiceInput {
            k: 0,
            e: 0,
            kind: Kind::TakesDeposits,
            refuge: "Savings",
            suggested: true,
            label: &d.label,
            descriptor: &d.descriptor,
            roles_known: false,
            blocks: 331300,
            mediantime: 1797724800,
            date_passed: false,
        };
        let text = choice_text(&i, &|h| format!("<block {h}>"));
        println!("  SAYS {text}");
        println!(
            "  {:?}",
            Locked::read(&d.descriptor, &d.label).map(|w| w.opens(
                CoinAt::New,
                Tip {
                    height: 331300,
                    time: 1797724800
                }
            ))
        );
        assert_eq!(
            text,
            "Nobody can spend what you send here at first, not even you. The earliest that anybody can is block 400,000, estimated between 2028-03-17 and 2028-05-03."
        );
    }
}
