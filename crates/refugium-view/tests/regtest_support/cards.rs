//! Plan G1 (R4, resume 11 ruling): funded test cards for `regtest_screens.rs`, minted by the real
//! `api::create` from public test seeds, with small locks (a Core 31.1 regtest node cannot mine
//! 65,535 or 1,260,000 blocks). A test seed is trivial entropy, public, never a holder's. No
//! production code path: the rows use the library's own `create`, `export` and the models.
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

use std::str::FromStr;

use bitcoin::bip32::{DerivationPath, Fingerprint, Xpriv};
use mr_codec::api::{self, CreateRequest, KeyRequest, Network, ScriptedIo};
use mr_codec::seeds::{Seed, SeedLanguage};
use refugium_view::restore::RestoreModel;

/// Runs `f` on a thread with `STACK_BYTES` of stack (UI spec §4.1.1).
pub fn stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap()
}

/// Test seed `n`: 24 words of entropy whose first byte is `n` shifted, the rest `0x40 + n`.
pub fn seed(n: usize) -> Seed {
    let n = u8::try_from(n).unwrap();
    let mut e = [0x40 + n; 32];
    e[0] = n << 4 | 0x01;
    Seed::from_entropy(SeedLanguage::English, &e, "").unwrap()
}

fn path(seat: usize) -> DerivationPath {
    DerivationPath::from_str(&format!("m/270028'/1'/{seat}'")).unwrap()
}

/// Seat `seat`'s key record from test seed `seat`: `@j=[fp/270028h/1h/jh]tpub...`.
pub fn record(seat: usize) -> String {
    let s = seed(seat);
    let x = s.xpub_at(&path(seat), Network::Signet).unwrap();
    format!("@{seat}=[{}/270028h/1h/{seat}h]{x}", s.master_fingerprint())
}

/// Seat `seat`'s key as `export`'s descriptors write it and the same key private, for the signer
/// wallet: `export` re-serialises the card's key (md-codec's reconstruction) with the origin
/// path's depth, parent fingerprint 0 and the path's last component as child number, so the pair
/// is that key's tpub and tprv.
pub fn descriptor_key(seat: usize) -> (String, String) {
    let s = seed(seat);
    let master = Xpriv::new_master(bitcoin::NetworkKind::Test, &s.seed_bytes()[..]).unwrap();
    let secp = bitcoin::secp256k1::Secp256k1::new();
    let k = master.derive_priv(&secp, &path(seat)).unwrap();
    let flat = Xpriv {
        network: k.network,
        depth: 3,
        parent_fingerprint: Fingerprint::default(),
        child_number: bitcoin::bip32::ChildNumber::Hardened {
            index: u32::try_from(seat).unwrap(),
        },
        private_key: k.private_key,
        chain_code: k.chain_code,
    };
    let public = bitcoin::bip32::Xpub::from_priv(&secp, &flat);
    (public.to_string(), flat.to_string())
}

/// The epoch delta of a card whose template has an `after()`.
#[derive(Clone, Copy)]
pub enum Delta {
    /// No epoch axis (only `older()` locks).
    None,
    /// Height epochs, this many blocks apart.
    Blocks(u32),
    /// Time epochs, this many seconds apart.
    Seconds(u32),
    /// A height `after()` and a time `after()` in separate paths: both deltas.
    Both(u32, u32),
}

/// A minted test card and what Restore takes of it.
pub struct Minted {
    /// The card's strings, joined by a space.
    pub card: String,
    /// One `@j=<mk1 plate>` per seat.
    pub plates: Vec<String>,
    /// The set id, 16 hex digits.
    pub set_id: String,
}

impl Minted {
    /// Core's watch wallet of this setup (§12.1 item 1).
    pub fn wallet(&self) -> String {
        format!("watch-{}", &self.set_id[..8])
    }

    /// Restore with the card and every plate, no seat check: step 5 reads "Checked, not every
    /// seat tied" (`create` prints no seat check for a creator who holds every seed).
    pub fn restore(&self) -> RestoreModel {
        let plates: Vec<&str> = self.plates.iter().map(String::as_str).collect();
        crate::watch_support::model(&self.card, &plates, &[])
    }
}

/// `api::create` of `template` with the keys of seats `0..seats` from the test seeds, minted at
/// the tip `height` / `time`. One creator holds every seed (letters B, C, ...): `create` refuses a
/// card whose heir kit "spends today", and a wait of 2,016 blocks or less (the small locks here)
/// is within its short-delay threshold. `accept_tip`: the regtest tip is far from the anchor;
/// `accept_deadline`: a small `after()` is closer than `--min-lead`. `delta` is the epoch delta a
/// template's `after()` needs (`None` for a card with only `older()` locks).
pub fn mint(template: &str, seats: usize, height: u32, time: u32, delta: Delta) -> Minted {
    let template = template.to_owned();
    stack(move || {
        let letters: Vec<String> = (0..seats)
            .map(|i| char::from(b'B' + u8::try_from(i).unwrap()).to_string())
            .collect();
        let mut a = CreateRequest::default();
        a.template = Some(template);
        a.preset = Some("none".into());
        a.height = Some(height);
        a.time = Some(time);
        a.accept_tip = true;
        a.accept_deadline = true;
        match delta {
            Delta::None => {}
            Delta::Blocks(d) => a.delta_blocks = Some(d),
            Delta::Seconds(d) => a.delta_seconds = Some(d),
            Delta::Both(b, s) => {
                a.delta_blocks = Some(b);
                a.delta_seconds = Some(s);
            }
        }
        a.keys = KeyRequest {
            keys: (0..seats).map(record).collect(),
            ..Default::default()
        };
        a.role = vec![format!("creator=creator:{}", letters.join(","))];
        a.seat_map = Some(letters.join(","));
        a.no_other_cards_on_these_paths = true;
        let mut io = ScriptedIo::new("");
        let o = api::create(a, Network::Signet, &mut io);
        let out = o.stdout();
        let err = o.stderr().as_str().to_owned();
        let card = match o.result {
            Ok((0, Some(c))) => c,
            other => panic!("create: {:?}\n{err}", other.map(|(c, m)| (c, m.is_some()))),
        };
        // `(0, 0) stub: 53ca9de2 (the `--policy-id-stub 53ca9de2` of every `mk encode` line)`.
        let stub_hex = out
            .split("--policy-id-stub ")
            .nth(1)
            .and_then(|r| r.get(..8))
            .expect("create prints the card's policy-id stub");
        let mut stub = [0u8; 4];
        for (i, b) in stub.iter_mut().enumerate() {
            *b = u8::from_str_radix(&stub_hex[2 * i..2 * i + 2], 16).unwrap();
        }
        let plates = (0..seats)
            .map(|i| {
                let s = seed(i);
                let kc = mk_codec::KeyCard::new(
                    vec![stub],
                    Some(Fingerprint::from_str(&s.master_fingerprint().to_string()).unwrap()),
                    path(i),
                    s.xpub_at(&path(i), Network::Signet).unwrap(),
                );
                format!("@{i}={}", mk_codec::encode(&kc).unwrap().join(" "))
            })
            .collect();
        Minted {
            card: card.strings.join(" "),
            plates,
            set_id: card.set_id,
        }
    })
}
