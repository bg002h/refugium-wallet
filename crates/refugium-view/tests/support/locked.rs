//! Reconstruct the public recovery material printed in the seven-refuge signet fixture.
#![allow(clippy::unwrap_used, clippy::expect_used)]
const V9: &str = include_str!("../goldens/kits/v9.create.txt");
pub fn records() -> (Vec<String>, Vec<String>, Vec<String>) {
    let card: Vec<String> = V9
        .lines()
        .skip_while(|l| !l.starts_with("card ("))
        .skip(1)
        .take_while(|l| l.trim_start().starts_with("mr1"))
        .map(|l| l.trim().to_owned())
        .collect();
    let keys = V9
        .lines()
        .find_map(|l| l.split_once("): --keys \""))
        .unwrap()
        .1
        .trim_end_matches('"')
        .split("\" \"")
        .map(str::to_owned)
        .collect();
    let mut checks: Vec<String> = Vec::new();
    for part in V9.split("--seat-check ").skip(1) {
        let value: String = part.chars().take_while(|c| !"` )".contains(*c)).collect();
        if mr_codec::seatcheck::parse(&value).is_ok() && !checks.contains(&value) {
            checks.push(value);
        }
    }
    let plates = mr_codec::api::record_plates(
        card.clone(),
        keys,
        mr_codec::Network::Signet,
        mr_codec::api::PlateUse::Cut,
    )
    .expect("plates");
    assert_eq!((card.len(), plates.len(), checks.len()), (6, 3, 3));
    (card, plates, checks)
}

use mr_codec::api::{self, ExportRequest, KeyRequest, ScriptedIo, WatchDescriptor};
#[allow(dead_code)]
pub fn watch() -> Vec<WatchDescriptor> {
    let (card, plates, checks) = records();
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
