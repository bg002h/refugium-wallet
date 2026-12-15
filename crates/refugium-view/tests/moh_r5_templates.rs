//! MOH R5 only for the owner-heir templates (rw#327 I3, spec 5.3 R5): minted cards (the real
//! `api::create` from public test seeds) at two locks per preset, and one other 2-seat shape.
//! Test names are TRACE rows of the rw#327 fold.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "regtest_support/cards.rs"]
mod cards;
mod watch_support;

use cards::Delta;
use refugium_view::restore::device::{DeviceSetup, Spends};

const OWNER_HEIR: &str = "wsh(or_d(pk(@0),and_v(v:pkh(@1),after(LOCK))))";
const OWNER_HEIR_TR: &str = "tr(UNSPENDABLE(liana),{pk(@0),and_v(v:pk(@1),after(LOCK))})";
/// A 2-of-2 until the lock, then seat @0 alone: seat @1 never spends alone.
const NOT_OWNER_HEIR: &str = "wsh(and_v(v:pk(@0),or_d(pk(@1),after(LOCK))))";

/// A tip on the signet anchor's clock (600 s a block), below both locks.
const TIP: u32 = 1_000_000;
const TIP_TIME: u32 = 1_598_918_400 + 600 * TIP;

fn card_of(template: &str, lock: u32) -> Vec<String> {
    let t = template.replace("LOCK", &lock.to_string());
    let m = cards::mint(&t, 2, TIP, TIP_TIME, Delta::Blocks(52_560));
    m.card.split(' ').map(str::to_owned).collect()
}

/// rw#327 I3 (R-13, R-14): the owner-heir and owner-heir-tr cards give R5 at any lock.
#[test]
fn moh_r5_accepts_both_presets_at_two_locks() {
    for template in [OWNER_HEIR, OWNER_HEIR_TR] {
        for lock in [1_260_000u32, 1_300_000] {
            let d = DeviceSetup::from_card(&card_of(template, lock), "signet")
                .unwrap_or_else(|| panic!("{template} at {lock} is R5's"));
            assert_eq!(d.seats()[0].spends, Spends::Any);
            assert_eq!(d.seats()[1].spends, Spends::After(u64::from(lock)));
        }
    }
}

/// rw#327 I3 (spec 5.3 R5): any other card keeps today's walk; a 2-seat card with one height
/// lock that is not the owner-heir template gets no R5.
#[test]
fn moh_r5_refuses_other_two_seat_templates() {
    for lock in [1_260_000u32, 1_300_000] {
        assert!(
            DeviceSetup::from_card(&card_of(NOT_OWNER_HEIR, lock), "signet").is_none(),
            "lock {lock}"
        );
    }
}
