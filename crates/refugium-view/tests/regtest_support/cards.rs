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
        .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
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

/// Seat `seat`'s key as `export`'s descriptors write it (the card holds all of the xpub) and the
/// same key private, for the signer wallet.
pub fn descriptor_key(seat: usize) -> (String, String) {
    let s = seed(seat);
    let master = Xpriv::new_master(bitcoin::NetworkKind::Test, &s.seed_bytes()[..]).unwrap();
    let secp = bitcoin::secp256k1::Secp256k1::new();
    let k = master.derive_priv(&secp, &path(seat)).unwrap();
    let public = bitcoin::bip32::Xpub::from_priv(&secp, &k);
    (public.to_string(), k.to_string())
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
    mint_with_row(template, seats, height, time, delta, None)
        .unwrap_or_else(|reason| panic!("{template}: {reason:?}"))
}

/// Only the random draws may allow these. A hot/cold refusal also has
/// to match the drawn Taproot policy's seat, quorum and wait.
#[derive(Debug)]
pub enum DrawRefusal {
    Shape(String),
    HotCold(String),
}

/// As mint, with one optional variant rows file.
pub fn mint_with_row(
    template: &str,
    seats: usize,
    height: u32,
    time: u32,
    delta: Delta,
    row: Option<&'static str>,
) -> Result<Minted, DrawRefusal> {
    let template = template.to_owned();
    stack(move || {
        let letters: Vec<String> = (0..seats)
            .map(|i| char::from(b'B' + u8::try_from(i).unwrap()).to_string())
            .collect();
        let mut a = CreateRequest::default();
        a.template = Some(template.clone());
        if let Some(path) = row {
            a.slots = Some(path.into());
        } else {
            a.preset = Some("none".into());
        }
        a.height = Some(height);
        a.time = Some(time);
        a.accept_tip = true;
        a.accept_deadline = true;
        // Where the small locks end slot 0 before the tip plus the horizon, `create` asks.
        a.accept_set_end = true;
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
            // create flattens typed errors. Require a template diagnostic and
            // confirm the same shape is refused by the typed parser.
            Err(f)
                if f.code == 2
                    && f.message.starts_with("template: ")
                    && matches!(
                        mr_codec::template::parse_template(
                            &template,
                            mr_codec::template::Keys::Synthetic,
                            Network::Signet,
                        ),
                        Err(mr_codec::Error::TemplateShape(_))
                    ) =>
            {
                return Err(DrawRefusal::Shape(f.message));
            }
            Err(f) if f.code == 8 && f.message.ends_with("pass `--hot-cold-seed` to accept") => {
                return Err(DrawRefusal::HotCold(f.message));
            }
            other => panic!("create: {:?}\n{err}", other.map(|(c, m)| (c, m.is_some()))),
        };
        // `wallet tie: 7cb27ebf (the --tie 7cb27ebf of every mk encode line)`.
        let tie_hex = out
            .split("--tie ")
            .nth(1)
            .and_then(|r| r.get(..8))
            .expect("create prints the wallet's tie");
        let mut tie = [0u8; 4];
        for (i, b) in tie.iter_mut().enumerate() {
            *b = u8::from_str_radix(&tie_hex[2 * i..2 * i + 2], 16).unwrap();
        }
        let plates = (0..seats)
            .map(|i| {
                let s = seed(i);
                let kc = mk_codec::KeyCard::new(
                    vec![tie],
                    Some(Fingerprint::from_str(&s.master_fingerprint().to_string()).unwrap()),
                    path(i),
                    s.xpub_at(&path(i), Network::Signet).unwrap(),
                );
                format!("@{i}={}", mk_codec::encode(&kc).unwrap().join(" "))
            })
            .collect();
        Ok(Minted {
            card: card.strings.join(" "),
            plates,
            set_id: card.set_id,
        })
    })
}
