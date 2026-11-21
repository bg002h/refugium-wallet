//! Shared values and helpers of `refugium-view`'s mr API tests (plan lane D23).
//!
//! The values are the restore set of mnemonic-refugium
//! `design/SPEC_mr_codec_api.md` §8.2 and §8.3 (signet test wallets bacon and
//! zebra; printed by `mr` on 2026-10-18), and UI spec §8.3's example card.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mr_codec::api::{
    AddressRequest, CreateRequest, ExportRequest, KeyRequest, SeatCheckRequest, TipRequest,
    VerifyRequest,
};
use mr_codec::seatcheck;

/// Seat @0's key record: `m15_offline::record("bacon", 0)` (API spec §8.2).
pub const REC0: &str = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
/// Seat @1's key record: `m15_offline::record("zebra", 1)` (API spec §8.2).
pub const REC1: &str = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn";
/// PAR-1's card (API spec §8.3).
pub const CARD: &str =
    "mr1q2qgytesqqs2pprl6hkvsyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc8kym3hjfgx6uc";
/// Seat @0's mk1 plate, its two strings joined by one space (API spec §8.3).
pub const PLATE0: &str = "mk1qpe88wpqqsqs464za2dx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7gyfjmqank3knfxx mk1qpe88wppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5unnhzkumsmzh2ys08lyfdq";
/// Seat @1's mk1 plate (API spec §8.3).
pub const PLATE1: &str = "mk1qplq0wpqqsqs464zafwn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jw49rgyrxvqy6c75 mk1qplq0wpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv3ls8h9u5futln6j2m7t8pfq";
/// Seat @0's seat check (API spec §8.3).
pub const SC0: &str = "2137a84b584e5429:@0=sc:c400-b6d1-75c8-f0f0-9bec-abd1-8fe8-c6f5";
/// Seat @1's seat check (API spec §8.3).
pub const SC1: &str = "2137a84b584e5429:@1=sc:14cb-7623-adb1-8ddd-d0b4-4567-a689-5f7a";
/// Export's first descriptor for the restore set (API spec §8.3).
pub const DESC0: &str = "wsh(or_d(pk([9a6a2580/270028h/1h/0h]tpubDC2Q4xK4XH72JKVBAK3TByTBZaHs6VMAtazc5UGtnz8zz3RfFngGQx7NYUd1Tvu373KsA469TZntaq858s3xiL2VTps6cT78Z8GXaPXYXNR/0/*),and_v(v:pkh([5d388376/270028h/1h/1h]tpubDC2Q4xK4XH72K2DzzKR2Doj973o13cDUp8PDy7iJtmdnHkSERXiYW2SEAhJ3nT3znNqThDPrijiWgEa7G44FXYE5zEpGfuopv4ZYaJfRU4N/0/*),after(1260000))))#pgrskta0";
/// The tip's height (API spec §8.2).
pub const TIP_HEIGHT: u32 = 324_700;
/// The tip's time (API spec §8.2).
pub const TIP_TIME: u32 = 1_790_985_704;

/// Runs `f` on a new thread with `mr_codec::par::STACK_BYTES` of stack and
/// returns its value (UI spec §4.1.1 "Calling convention"; API spec §2.5:
/// the API spawns no thread, so its caller runs each call on such a thread).
pub fn on_stack_bytes_worker<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap()
}

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| (*x).to_owned()).collect()
}

/// UI spec §8.3's example: preset `none`, roles `creator=creator:B` and
/// `heir1=heir:P`, seat map `B,P`, keys `REC0` and `REC1`, the tick.
pub fn create_spec_example() -> CreateRequest {
    let mut a = CreateRequest::default();
    a.template_preset = Some("owner-heir".into());
    a.preset = Some("none".into());
    a.height = Some(TIP_HEIGHT);
    a.time = Some(TIP_TIME);
    a.keys = KeyRequest {
        keys: strings(&[REC0, REC1]),
        ..Default::default()
    };
    a.role = strings(&["creator=creator:B", "heir1=heir:P"]);
    a.seat_map = Some("B,P".into());
    a.no_other_cards_on_these_paths = true;
    a
}

/// API spec §8.2 PAR-1's request: the restore set's card.
pub fn create_restore_set() -> CreateRequest {
    let mut a = CreateRequest::default();
    a.template_preset = Some("owner-heir".into());
    a.preset = Some("classic".into());
    a.height = Some(TIP_HEIGHT);
    a.time = Some(TIP_TIME);
    a.keys = KeyRequest {
        keys: strings(&[REC0, REC1]),
        ..Default::default()
    };
    a.role = strings(&["owner=creator:B", "heir=heir:P"]);
    a.seat_map = Some("B,P".into());
    a.no_other_cards_on_these_paths = true;
    a
}

fn restore_keys() -> (KeyRequest, SeatCheckRequest) {
    (
        KeyRequest {
            keys: vec![format!("@0={PLATE0}"), format!("@1={PLATE1}")],
            ..Default::default()
        },
        SeatCheckRequest {
            seat_check: vec![
                seatcheck::parse(SC0).unwrap(),
                seatcheck::parse(SC1).unwrap(),
            ],
        },
    )
}

/// API spec §8.2 PAR-2's request: `CARD`, `PLATE0`, `PLATE1`, `SC0`, `SC1`.
pub fn verify_restore_set() -> VerifyRequest {
    let (keys, seat_checks) = restore_keys();
    let mut a = VerifyRequest::default();
    a.card = strings(&[CARD]);
    a.keys = keys;
    a.seat_checks = seat_checks;
    a
}

/// API spec §8.2 PAR-3's request: the restore set and the tip.
pub fn export_restore_set() -> ExportRequest {
    let (keys, seat_checks) = restore_keys();
    ExportRequest {
        card: strings(&[CARD]),
        keys,
        seat_checks,
        height: Some(TIP_HEIGHT),
        time: Some(TIP_TIME),
        ..Default::default()
    }
}

/// API spec §8.2 PAR-4's request: epoch 0, slot 0, index 0, `change` false.
pub fn address_restore_set_index0() -> AddressRequest {
    let (keys, seat_checks) = restore_keys();
    AddressRequest {
        card: strings(&[CARD]),
        keys,
        seat_checks,
        epoch: 0,
        slot: 0,
        index: 0,
        change: false,
        tip: TipRequest {
            height: TIP_HEIGHT,
            time: TIP_TIME,
            accept_tip: false,
        },
        ..Default::default()
    }
}

/// W2-26 (class rule): make every seed of the Build my own model on the record
/// route (W2-S-00, "Made elsewhere"), so a test that types key records keeps
/// doing so; call it after the people and paths are in place.
#[allow(dead_code)]
pub fn records_everywhere(m: &mut refugium_view::create::CreateModel) {
    for s in m.build_seeds() {
        m.set_seed_make(s, refugium_view::create::menu::seeds::Make::Record);
    }
}

/// H-11: `choose_preset` now fills step 2's People (one row per participant
/// the preset has). Tests written for the older shape, one Creator row with
/// the rest added by hand, choose the preset through this and get that shape
/// back: every row after the first is removed.
#[allow(dead_code)]
pub trait BarePreset {
    /// Choose `name`, then drop the prefilled rows after the first.
    fn choose_preset_bare(&mut self, name: &str) -> bool;
}

impl BarePreset for refugium_view::create::CreateModel {
    fn choose_preset_bare(&mut self, name: &str) -> bool {
        let ok = self.choose_preset(name);
        for id in self.participants().into_iter().skip(1) {
            self.remove_participant(id);
        }
        ok
    }
}
