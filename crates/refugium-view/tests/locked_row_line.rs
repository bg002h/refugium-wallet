//! The dashboard's row line never gives the wait alone where a block or a date is asked too.
use refugium_view::balance::FirstEpoch;
use refugium_view::dashboard::grid::{Grid, GridRead, GridWallet};
use refugium_view::epoch::EpochValues;
#[path = "support/locked.rs"]
mod locked;
#[test]
fn a_rest_with_a_date_is_not_said_to_open_after_the_rest_alone() {
    let wallets = locked::watch()
        .iter()
        .filter_map(|d| {
            let (e, s) = refugium_view::balance::title::member_of(&d.label)?;
            let k = d
                .label
                .split("; shape ")
                .nth(1)?
                .split(' ')
                .next()?
                .parse()
                .ok()?;
            (e == 0 && s == 0).then(|| GridWallet {
                descriptor: d.descriptor.clone(),
                k,
                e,
                s,
                label: d.label.clone(),
                coins: vec![],
            })
        })
        .collect();
    let g = Grid::build(&GridRead {
        refuges: (0..7).map(|i| format!("r{i}")).collect(),
        wallets,
        epochs: EpochValues {
            blocks: 400_000,
            mediantime: 1_840_000_000,
            d: vec![FirstEpoch::Epoch(0); 7],
            o: vec![FirstEpoch::Epoch(0); 7],
            limit: vec![],
            time_axis: vec![],
        },
        set_id: String::new(),
        complete: true,
        roles_known: true,
    });
    let said: Vec<_> = (0..7).map(|k| g.rule_line(k)).collect();
    println!("{said:#?}");
    assert_eq!(
        said[2],
        "Opens 26,280 blocks (164 to 201 days) after each deposit"
    );
    assert_eq!(said[3], "Opens on a date at the earliest");
    assert_eq!(
        said[6],
        "Opens 26,280 blocks (164 to 201 days) after each deposit, or on a date"
    );
}
