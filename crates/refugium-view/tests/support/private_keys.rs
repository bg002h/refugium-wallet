//! Private keys for the tests of RS-04, made from the public seed of BIP-32's
//! test vector 1 (bytes 00 to 0f), so that no private key is pasted into a
//! file. A test names a form by its label, never by its text: the text of a
//! key stays out of assertion messages.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::str::FromStr;

use bitcoin::NetworkKind;
use bitcoin::base58;
use bitcoin::bip32::{DerivationPath, Xpriv, Xpub};
use bitcoin::secp256k1::Secp256k1;

/// Version bytes of extended private keys: the ten of Bitcoin in SLIP-132,
/// then Litecoin's and Kylacoin's.
pub const PRIVATE_VERSIONS: [(&str, u32); 14] = [
    ("xprv", 0x0488_ade4),
    ("tprv", 0x0435_8394),
    ("yprv", 0x049d_7878),
    ("zprv", 0x04b2_430c),
    ("Yprv", 0x0295_b005),
    ("Zprv", 0x02aa_7a99),
    ("uprv", 0x044a_4e28),
    ("vprv", 0x045f_18bc),
    ("Uprv", 0x0242_85b5),
    ("Vprv", 0x0257_5048),
    ("Ltpv", 0x019d_9cfe),
    ("Mtpv", 0x01b2_6792),
    ("ttpv", 0x0436_ef7d),
    ("kprv", 0x038f_2ef4),
];

/// The public versions of the ten.
pub const PUBLIC_VERSIONS: [u32; 10] = [
    0x0488_b21e,
    0x0435_87cf,
    0x049d_7cb2,
    0x04b2_4746,
    0x0295_b43f,
    0x02aa_7ed3,
    0x044a_5262,
    0x045f_1cf6,
    0x0242_89ef,
    0x0257_5483,
];

/// One network's account `m/270028'/1'/0'` of the vector's seed.
pub struct Account {
    /// The master key's fingerprint.
    pub fingerprint: String,
    private: [u8; 78],
    public: [u8; 78],
    /// The account's key as a compressed WIF.
    pub wif: String,
    /// The same, uncompressed.
    pub wif_uncompressed: String,
}

impl Account {
    pub fn new(net: NetworkKind) -> Account {
        let secp = Secp256k1::new();
        let seed: [u8; 16] = std::array::from_fn(|i| i as u8);
        let master = Xpriv::new_master(net, &seed).unwrap();
        let path = DerivationPath::from_str("m/270028'/1'/0'").unwrap();
        let account = master.derive_priv(&secp, &path).unwrap();
        let mut key = account.to_priv();
        let wif = key.to_wif();
        key.compressed = false;
        Account {
            fingerprint: master.fingerprint(&secp).to_string(),
            private: account.encode(),
            public: Xpub::from_priv(&secp, &account).encode(),
            wif,
            wif_uncompressed: key.to_wif(),
        }
    }

    /// The extended private key under `version`.
    pub fn private_key(&self, version: u32) -> String {
        with_version(self.private, version)
    }

    /// The extended public key under `version`.
    pub fn public_key(&self, version: u32) -> String {
        with_version(self.public, version)
    }
}

fn with_version(mut bytes: [u8; 78], version: u32) -> String {
    bytes[..4].copy_from_slice(&version.to_be_bytes());
    base58::encode_check(&bytes)
}

/// `key` in pieces of `n` characters, joined by `with`.
pub fn chunks(key: &str, n: usize, with: &str) -> String {
    key.as_bytes()
        .chunks(n)
        .map(|c| std::str::from_utf8(c).unwrap())
        .collect::<Vec<_>>()
        .join(with)
}

const BEGINNINGS: [&str; 6] = ["xprv", "tprv", "yprv", "zprv", "uprv", "vprv"];

/// Every private form RS-04 must refuse, each with a label.
pub fn private_forms() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (net_name, net) in [("main", NetworkKind::Main), ("test", NetworkKind::Test)] {
        let a = Account::new(net);
        let fp = &a.fingerprint;
        for (name, version) in PRIVATE_VERSIONS {
            let k = a.private_key(version);
            let mut forms = vec![
                ("bare", k.clone()),
                ("origin", format!("[{fp}/270028'/1'/0']{k}")),
                ("label", format!("@0=[{fp}/270028h/1h/0h]{k}")),
                (
                    "descriptor",
                    format!(
                        "wsh(or_d(pk([{fp}/84h]{k}/0/*),and_v(v:pkh({k}/1/*),after(5))))#abcdefgh"
                    ),
                ),
                ("quotes", format!("\"{k}\"")),
                ("key:", format!("key:{k}")),
                ("sentence", format!("Private key: '{k}'.")),
                ("my_key_", format!("my_key_{k}")),
                ("key1", format!("key1{k}")),
                ("groups of 4", chunks(&k, 4, " ")),
                ("lines of 20", chunks(&k, 20, "\r\n")),
                (
                    "zero-width space",
                    format!("{}\u{200b}{}", &k[..2], &k[2..]),
                ),
            ];
            // By its beginning alone, for the six.
            if BEGINNINGS.iter().any(|b| k[..4].eq_ignore_ascii_case(b)) {
                let upper = k.to_uppercase();
                forms.push(("upper case", upper.clone()));
                forms.push(("upper case, origin", format!("[{fp}/84'/0'/0']{upper}")));
                forms.push(("cut to 20", k[..20].to_owned()));
                forms.push(("wrong last character", format!("{}z", &k[..110])));
            }
            out.extend(
                forms
                    .into_iter()
                    .map(|(form, t)| (format!("{net_name} {name} {form}"), t)),
            );
        }
        for (name, w) in [("WIF", &a.wif), ("WIF uncompressed", &a.wif_uncompressed)] {
            let forms = [
                ("bare", w.clone()),
                ("wpkh()", format!("wpkh({w})")),
                ("p2wpkh:", format!("p2wpkh:{w}")),
                ("quotes", format!("\"{w}\"")),
                ("key", format!("key{w}")),
                ("groups of 4", chunks(w, 4, " ")),
            ];
            out.extend(
                forms
                    .into_iter()
                    .map(|(form, t)| (format!("{net_name} {name} {form}"), t)),
            );
        }
    }
    out
}
