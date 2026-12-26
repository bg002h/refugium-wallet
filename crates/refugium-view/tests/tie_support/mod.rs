//! Cards made in the test by the real `api::create`, of public test keys, for the rows on what a
//! key plate names (`plate_ties.rs`, `tie_random.rs`).
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

use bitcoin::bip32::{DerivationPath, Fingerprint, Xpriv, Xpub};
use bitcoin::secp256k1::Secp256k1;
use mr_codec::api::{self, CreateRequest, KeyRequest, Network, PlateUse, ScriptedIo};
use sha2::{Digest, Sha256};
use std::str::FromStr;

/// Runs `f` on a thread with the stack mr's calls need.
pub fn stack<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(s, f)
            .unwrap()
            .join()
            .unwrap_or_else(|e| std::panic::resume_unwind(e))
    })
}

pub fn path(seat: u8) -> DerivationPath {
    DerivationPath::from_str(&format!("m/270028'/1'/{seat}'")).unwrap()
}

/// One public test key: person `who`'s at seat `seat`'s path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Key {
    pub seat: u8,
    pub fingerprint: Fingerprint,
    pub xpub: Xpub,
}

pub fn key(who: u32, seat: u8) -> Key {
    let secp = Secp256k1::new();
    let seed = Sha256::digest(format!("refugium-wallet tie test {who}").as_bytes());
    let master = Xpriv::new_master(bitcoin::NetworkKind::Test, &seed).unwrap();
    let at = master.derive_priv(&secp, &path(seat)).unwrap();
    Key {
        seat,
        fingerprint: master.fingerprint(&secp),
        xpub: Xpub::from_priv(&secp, &at),
    }
}

impl Key {
    /// `@j=[fp/path]xpub`.
    pub fn record(&self) -> String {
        format!(
            "@{}=[{}/{}]{}",
            self.seat,
            self.fingerprint,
            path(self.seat),
            self.xpub
        )
    }

    /// The key's plate that names `ties`, its fingerprint on it where `fp`.
    pub fn plate(&self, ties: &[[u8; 4]], fp: bool) -> String {
        let card = mk_codec::KeyCard::new(
            ties.to_vec(),
            fp.then_some(self.fingerprint),
            path(self.seat),
            self.xpub,
        );
        mk_codec::encode(&card).unwrap().join(" ")
    }
}

/// A card made by `api::create` and what it was made of.
#[derive(Clone, Debug)]
pub struct Made {
    pub card: Vec<String>,
    pub set_id: String,
    pub digest: String,
    /// Each seat's key.
    pub keys: Vec<Key>,
    /// Each seat's plate as this wallet cuts it: `@j=mk1… mk1…`.
    pub plates: Vec<String>,
    /// Each seat's check number, `<set id>:@j=sc:…`.
    pub checks: Vec<String>,
    /// What `mr create` printed.
    pub print: String,
    /// The card declares fingerprints.
    pub fps: bool,
}

/// `api::create` of one template, or of a shapes file's text, for `keys`, by seat.
pub fn make(
    template: Result<&str, &std::path::Path>,
    keys: Vec<Key>,
    fps: bool,
) -> Result<Made, String> {
    // One seed, one letter.
    let letters: Vec<String> = keys
        .iter()
        .map(|k| {
            let first = keys.iter().position(|o| o.fingerprint == k.fingerprint);
            char::from(b'A' + u8::try_from(first.unwrap()).unwrap()).to_string()
        })
        .collect();
    let mut seeds = letters.clone();
    seeds.dedup();
    let mut a = CreateRequest::default();
    match template {
        Ok(t) => {
            a.template = Some(t.to_owned());
            a.preset = Some("none".into());
        }
        Err(file) => a.shapes = Some(file.to_owned()),
    }
    a.height = Some(324_700);
    a.time = Some(1_790_985_704);
    a.accept_tip = true;
    a.accept_deadline = true;
    a.same_seed = seeds.len() < keys.len();
    a.no_fingerprints = !fps;
    if !fps {
        a.accept_typed_letter = (0..keys.len()).map(|i| format!("@{i}")).collect();
    }
    a.keys = KeyRequest {
        keys: keys.iter().map(Key::record).collect(),
        ..Default::default()
    };
    a.role = vec![format!("creator=creator:{}", seeds.join(","))];
    a.seat_map = Some(letters.join(","));
    a.no_other_cards_on_these_paths = true;
    let mut io = ScriptedIo::new("");
    let o = api::create(a, Network::Signet, &mut io);
    let print = o.stdout();
    let err = o.stderr().as_str().to_owned();
    let card = match o.result {
        Ok((0, Some(c))) => c,
        Ok((c, _)) => return Err(format!("code {c}: {err}")),
        Err(f) => return Err(f.message),
    };
    let plates = api::record_plates(
        card.strings.clone(),
        keys.iter().map(Key::record).collect(),
        Network::Signet,
        PlateUse::Cut,
    )
    .map_err(|f| f.message)?;
    let xpubs: Vec<Xpub> = keys.iter().map(|k| k.xpub).collect();
    let decoded = mr_codec::chunked::decode_strings(&card.strings, Network::Signet).unwrap();
    let checks = (0..keys.len())
        .map(|i| {
            let sc = mr_codec::render::seat_check_xpubs(
                decoded.set_id().as_bytes(),
                u8::try_from(i).unwrap(),
                &xpubs,
            );
            format!("{}:@{i}={sc}", card.set_id)
        })
        .collect();
    Ok(Made {
        card: card.strings,
        set_id: card.set_id,
        digest: card.digest,
        keys,
        plates,
        checks,
        print,
        fps,
    })
}

/// The card of a kept `mr create` print, without its keys.
pub fn printed(print: &str) -> Made {
    let after = |lead: &str| print.lines().find_map(|l| l.strip_prefix(lead)).unwrap();
    Made {
        card: print
            .lines()
            .skip_while(|l| !(*l == "card:" || l.starts_with("card (") && l.ends_with("chunks):")))
            .skip(1)
            .take_while(|l| l.trim_start().starts_with("mr1"))
            .map(|l| l.trim().to_owned())
            .collect(),
        set_id: after("set id: ").to_owned(),
        digest: after("card digest: ").to_owned(),
        keys: Vec::new(),
        plates: Vec::new(),
        checks: Vec::new(),
        print: print.to_owned(),
        fps: true,
    }
}

/// The ties of an mk1 plate, `@j=` in front or not.
pub fn ties_on(plate: &str) -> Vec<[u8; 4]> {
    let strings = plate.split_once('=').map_or(plate, |(_, p)| p);
    let strings: Vec<&str> = strings.split_whitespace().collect();
    mk_codec::decode(&strings).unwrap().wallet_ties
}
