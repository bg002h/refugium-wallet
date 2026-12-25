//! The Kits minors of chain b PR1 (C/design/FIX_kits_b1_minors_1222.diff): one row per change of
//! behaviour. The published test family, signet.
#![allow(clippy::unwrap_used, clippy::expect_used)]
mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}
use refugium_view::kits::record::{KitsRecord, PersonState, Role};
use refugium_view::saveload::format::Record;
use support::kits::*;

/// The family's setup with a kits record that also holds `zed`, who is on no card, with seat 0.
fn with_a_stranger() -> Vec<Record> {
    let model = family_model();
    let mut stored: KitsRecord = model.record().clone();
    stored.people.push(PersonState::new(
        "zed".to_owned(),
        Role::Heir,
        vec![0],
        "list".to_owned(),
        0,
    ));
    let mut records = family_setup();
    records.push(record(KITS, stored.to_bytes()));
    records
}

#[test]
fn kits_stranger_claims_no_seat() {
    let records = with_a_stranger();
    let model = model_of(&records);
    let zed = model
        .record()
        .people
        .iter()
        .find(|p| p.name == "zed")
        .expect("zed's state is kept");
    assert_eq!(zed.seats, Vec::<u8>::new());
}

#[test]
fn kits_seatless_state_is_nobody() {
    // No kit notes: the people are read back from the record, in which zed (after one opening)
    // holds no seat.
    let mut records = with_a_stranger();
    let stored = model_of(&records).record().clone();
    records.retain(|r| r.kind != KIT_NOTES && r.kind != KITS);
    records.push(record(KITS, stored.to_bytes()));
    let model = model_of(&records);
    assert_eq!(model.people().len(), 8);
    assert!(model.people().iter().all(|p| p.name != "zed"));
}

#[test]
fn kits_reads_the_card_as_restore_does() {
    // Restore's Check drops a line that is no card string; so does the page.
    let mut records = family_setup();
    for r in &mut records {
        if r.kind == CARD_TEXT {
            r.data.splice(0..0, b"card:\n".iter().copied());
        }
    }
    assert_eq!(model_of(&records).people().len(), 8);
}

#[test]
fn saved_kit_progress_follows_the_seats_when_names_swap() {
    let mut stored = family_model().record().clone();
    let (left, right) = stored.people.split_at_mut(1);
    assert_ne!(left[0].seats, right[0].seats);
    let seats = left[0].seats.clone();
    left[0].oldbag = Some(true);
    right[0].oldbag = Some(false);
    std::mem::swap(&mut left[0].name, &mut right[0].name);
    let mut records = family_setup();
    records.push(record(KITS, stored.to_bytes()));
    let model = model_of(&records);
    let kept = model
        .record()
        .people
        .iter()
        .find(|p| p.seats == seats)
        .unwrap();
    assert_eq!(kept.oldbag, Some(true));
}
