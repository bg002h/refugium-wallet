//! A person's own line when the money can lie in epochs with different dates: the later date is
//! named too. The published test family, signet.
#![allow(clippy::unwrap_used, clippy::expect_used)]
mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}
use std::collections::BTreeSet;

use refugium_node::node::Tip;
use refugium_view::kits::NodeView;
use refugium_view::kits::page::{Page, Press, make_page};
use support::kits::*;

const CREATE: &str = include_str!("goldens/kits/family_create.txt");
/// The heir's block of epoch 1; epoch 0's is 1,260,000.
const LATER: &str = "from block 1,312,560";

fn page(name: &str, blocks: u64, coins: Option<Vec<BTreeSet<u64>>>) -> Page {
    let mut records = setup();
    records.push(record(KIT_NOTES, CREATE));
    let model = model_of(&records);
    let node = NodeView {
        state: "Synced".to_owned(),
        tip: Some(Tip {
            blocks,
            mediantime: 1_797_805_524 + (blocks - 331_300) * 600,
        }),
        coins,
    };
    let press = Press {
        node: &node,
        address: None,
        release: false,
    };
    let square = |s: &str| Some(format!("<svg data-q=\"{}\"></svg>", s.len()));
    make_page(&records, &model, who(&model, name), &press, &square).expect("a page")
}

fn when(page: &Page) -> &str {
    page.cover
        .iter()
        .find(|p| p.starts_with("WHEN YOU CAN SPEND."))
        .unwrap_or_else(|| panic!("{:#?}", page.cover))
}

fn in_each(epochs: &[u64]) -> Option<Vec<BTreeSet<u64>>> {
    Some(vec![epochs.iter().copied().collect(); 3])
}

/// The setup is not watched on this computer: a coin can be in epoch 1, whose date has not come.
#[test]
fn kits_later_date_named_when_coins_are_not_known() {
    let fay = page("fay", 1_261_000, None);
    assert_eq!(when(&fay).matches(LATER).count(), 3, "{}", when(&fay));
    let first = "Newer money: Spend from Solo with heir alone from block 1,312,560, expected \
                 between July 2045 and September 2045.";
    assert!(when(&fay).contains(first), "{}", when(&fay));
}

/// One coin left in epoch 0, the rest in epoch 1.
#[test]
fn kits_later_date_named_beside_an_old_coin() {
    for blocks in [1_250_000, 1_261_000] {
        let fay = page("fay", blocks, in_each(&[0, 1]));
        assert_eq!(when(&fay).matches(LATER).count(), 3, "{}", when(&fay));
    }
}

/// One date for all the money: one line for each wallet, as before.
#[test]
fn kits_one_date_one_line() {
    let fay = page("fay", 1_261_000, in_each(&[1]));
    assert_eq!(when(&fay).matches(LATER).count(), 3, "{}", when(&fay));
    assert!(!when(&fay).contains("Newer money"), "{}", when(&fay));
    let fay = page("fay", 331_300, None);
    assert!(!when(&fay).contains(LATER), "{}", when(&fay));
    assert!(!when(&fay).contains("Newer money"), "{}", when(&fay));
}
