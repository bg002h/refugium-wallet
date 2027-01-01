//! Random Refugiums through this wallet's own Create, kits and Restore, compared with the wallet
//! worked out here a second time: from the templates as Create wrote them and the keys, never from
//! mr's card. Public test keys, signet only.
//!
//! Each key plate must name the wallets of its key and no other; each Restore must say what
//! [`expected`] works out for its plates; the first two receive and change addresses must be those
//! of the keys that were given.
//!
//! `RW_TIE_CASES` sets the number of Refugiums and `RW_TIE_SEED` the generator's seed. With
//! `RW_TIE_BIN`, a folder with `mk`, `md` and `mr`, every printed `mk encode` line is run as it is
//! printed, and ties, addresses and verdicts are those programs' too. With `RW_TIE_CORE`, a
//! `bitcoin-cli` command line, up to `RW_TIE_CORE_CASES` wallets are compared with Bitcoin Core.
#![allow(clippy::unwrap_used, clippy::expect_used)]
mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}
mod tie_support;
mod watch_support;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::process::Command;
use std::str::FromStr;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use bitcoin::bip32::ChildNumber;
use bitcoin::hashes::{Hash, sha256};
use miniscript::{DefiniteDescriptorKey, Descriptor, DescriptorPublicKey};
use mr_codec::api::{
    AddressRequest, ExportRequest, Io, KeyRequest, Network, Outcome, ScriptedIo, VerifyRequest,
    WatchDescriptor,
};
use refugium_node::core::Method;
use refugium_node::node::{Clock, Tip};
use refugium_view::balance::{AddressApi, RealAddressApi};
use refugium_view::create::finish;
use refugium_view::create::menu::Band;
use refugium_view::create::menu::path::{Field, PathId, PathKind};
use refugium_view::create::public_kit::PublicKit;
use refugium_view::create::run::RealApi as CreateRealApi;
use refugium_view::create::{CreateModel, HeirCard, Role, RowId};
use refugium_view::kits::people::Names;
use refugium_view::kits::{KitsModel, OpenKits};
use refugium_view::restore::{HeldInputs, RealApi, RestoreApi, Step5State};
use refugium_words::restore::{
    KEY_PLATES_NAME_NO_WALLET, KEY_PLATES_NOT_OF_ONE, key_plate_of_another_wallet,
};
use tie_support::{Key, key, make, path, stack, ties_on};
use watch_support::{TIP_HEIGHT, TIP_TIME, check_at, connected, model};

/// SplitMix64.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// 0 … n - 1.
    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % n as u64).unwrap()
    }
    /// True `p` times in 100.
    fn pct(&mut self, p: usize) -> bool {
        self.below(100) < p
    }
    fn of<T: Copy>(&mut self, v: &[T]) -> T {
        v[self.below(v.len())]
    }
}

// ---- the wallet worked out a second time -------------------------------------------------

/// `f(seat)` in place of each `@seat` of `template`.
fn fill(template: &str, f: &mut dyn FnMut(u8) -> String) -> String {
    let mut parts = template.split('@');
    let mut out = parts.next().unwrap().to_owned();
    for p in parts {
        let n = p.len() - p.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        out.push_str(&f(p[..n].parse().unwrap()));
        out.push_str(&p[n..]);
    }
    out
}

/// The seats of `template` in the order they stand.
fn seats(template: &str) -> Vec<u8> {
    let mut v = Vec::new();
    fill(template, &mut |i| {
        if !v.contains(&i) {
            v.push(i);
        }
        String::new()
    });
    v
}

/// The first two receive and change addresses, and the wallet's name.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Wallet {
    tie: [u8; 4],
    addresses: Vec<String>,
}

/// The wallet of a card's shape `k` with the key at each seat.
fn wallet(template: &str, k: usize, keys: &BTreeMap<u8, Key>) -> Wallet {
    let mut addresses = Vec::new();
    for chain in [2 * k, 2 * k + 1] {
        let d = descriptor(template, chain, keys);
        let d = Descriptor::<DescriptorPublicKey>::from_str(&d).unwrap();
        for i in [0, 1] {
            let at = d.derive_at_index(i).unwrap();
            addresses.push(at.address(bitcoin::Network::Signet).unwrap().to_string());
        }
    }
    // The tie as the mk1 format defines it: the script at index 0 of both chains, the keys of a
    // sorted multisig at index 1 in the ascending order they have there; then the account keys.
    let mut h = b"mk1 wallet tie".to_vec();
    h.push(2);
    for chain in [0, 1] {
        let d = tie_descriptor(template, chain, keys);
        let s = Descriptor::<DefiniteDescriptorKey>::from_str(&d)
            .unwrap()
            .script_pubkey();
        h.extend(bitcoin::consensus::encode::serialize(&bitcoin::VarInt(
            s.len() as u64,
        )));
        h.extend(s.as_bytes());
    }
    let account: BTreeSet<Vec<u8>> = seats(template)
        .iter()
        .map(|i| {
            let x = keys[i].xpub;
            [&x.chain_code.to_bytes()[..], &x.public_key.serialize()[..]].concat()
        })
        .collect();
    h.push(u8::try_from(account.len()).unwrap());
    account.iter().for_each(|a| h.extend(a));
    let t = sha256::Hash::hash(&h).to_byte_array();
    Wallet {
        tie: [t[0], t[1], t[2], t[3]],
        addresses,
    }
}

/// The shape's descriptor on one chain.
fn descriptor(template: &str, chain: usize, keys: &BTreeMap<u8, Key>) -> String {
    fill(template, &mut |i| {
        let k = &keys[&i];
        let origin = path(i).to_string();
        format!("[{}/{origin}]{}/{chain}/*", k.fingerprint, k.xpub)
    })
}

fn tie_descriptor(template: &str, chain: u32, keys: &BTreeMap<u8, Key>) -> String {
    let secp = bitcoin::secp256k1::Secp256k1::verification_only();
    let xonly = template.starts_with("tr(");
    let child = |i: u8, index: u32| {
        let step = |n| ChildNumber::from_normal_idx(n).unwrap();
        let k = keys[&i]
            .xpub
            .derive_pub(&secp, &[step(chain), step(index)])
            .unwrap()
            .public_key;
        if xonly {
            k.x_only_public_key().0.to_string()
        } else {
            k.to_string()
        }
    };
    let Some(at) = template.find("sortedmulti") else {
        return fill(template, &mut |i| child(i, 0));
    };
    let mut sorted: Vec<String> = seats(&template[at..])
        .iter()
        .map(|i| child(*i, 1))
        .collect();
    sorted.sort();
    let mut sorted = sorted.into_iter();
    let head = fill(&template[..at], &mut |i| child(i, 0));
    let tail = fill(&template[at..], &mut |_| sorted.next().unwrap());
    (head + &tail).replace("sortedmulti", "multi")
}

// ---- the programs --------------------------------------------------------------------------

/// The folder with `mk`, `md` and `mr`, where the run has one.
fn bin() -> Option<String> {
    std::env::var("RW_TIE_BIN").ok()
}

/// `command` as it is printed, in a shell that finds the programs: its exit code and output.
fn run(bin: &str, command: &str) -> (i32, String, String) {
    let o = Command::new("sh")
        .args(["-c", command])
        .env("PATH", format!("{bin}:{}", std::env::var("PATH").unwrap()))
        .output()
        .unwrap();
    let text = |b: &[u8]| String::from_utf8(b.to_vec()).unwrap();
    (
        o.status.code().unwrap_or(-1),
        text(&o.stdout),
        text(&o.stderr),
    )
}

/// The strings of `output` that begin with `hrp`, joined.
fn strings(output: &str, hrp: &str) -> String {
    let v: Vec<&str> = output
        .split_whitespace()
        .filter(|w| w.starts_with(hrp))
        .collect();
    v.join(" ")
}

/// [`wallet`] from `md`.
fn md_wallet(bin: &str, template: &str, k: usize, keys: &BTreeMap<u8, Key>) -> Wallet {
    let order = seats(template);
    let text = |chains: &str| {
        fill(template, &mut |i| {
            let j = order.iter().position(|o| *o == i).unwrap();
            format!("@{j}/{}/{chains}/*", path(i))
        })
    };
    let each = |f: &dyn Fn(&Key) -> String| {
        order
            .iter()
            .enumerate()
            .fold(String::new(), |mut s, (j, i)| {
                write!(s, " --key \"@{j}={}\"", f(&keys[i])).unwrap();
                s
            })
    };
    let md = |args: String| {
        let (code, out, err) = run(bin, &format!("md {args}"));
        assert_eq!(code, 0, "md {args}: {err}");
        out
    };
    let bare = each(&|k| k.xpub.to_string());
    let card = md(format!(
        "encode \"{}\"{bare} --network testnet",
        text("<0;1>")
    ));
    let read = md(format!("inspect {} --json", strings(&card, "md1")));
    let read: serde_json::Value = serde_json::from_str(&read).unwrap();
    let tie = u32::from_str_radix(read["wallet_tie"].as_str().unwrap(), 16).unwrap();
    let full = each(&|k| {
        let r = k.record();
        r.split_once('=').unwrap().1.to_owned()
    });
    let own = text(&format!("<{};{}>", 2 * k, 2 * k + 1));
    let addresses = [0, 1]
        .iter()
        .flat_map(|chain| {
            let out = md(format!(
                "address --template \"{own}\"{full} --network testnet --chain {chain} --count 2"
            ));
            out.split_whitespace()
                .filter(|w| w.len() > 25 && ["tb1", "2", "m", "n"].iter().any(|p| w.starts_with(p)))
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect();
    Wallet {
        tie: tie.to_be_bytes(),
        addresses,
    }
}

// ---- the Refugiums ---------------------------------------------------------------------------

/// The scripts of the cards that `api::create` makes here, `@0` on their seats.
const SHAPES: &[&str] = &[
    "wsh(multi(2,@0,@1))",
    "wsh(sortedmulti(2,@0,@1))",
    "sh(wsh(sortedmulti(2,@0,@1)))",
    "sh(sortedmulti(2,@0,@1))",
    "wsh(or_d(pk(@0),and_v(v:pk(@1),older(52560))))",
    "wsh(andor(pk(@0),older(1008),pk(@1)))",
    "tr(@0,and_v(v:pk(@1),older(52560)))",
    "tr(@0,pk(@1))",
    "wsh(multi(2,@0,@1,@2))",
    "wsh(sortedmulti(2,@0,@1,@2))",
    "wsh(sortedmulti(3,@0,@1,@2))",
    "sh(wsh(multi(2,@0,@1,@2)))",
    "tr(@0,sortedmulti_a(2,@1,@2))",
    "tr(@0,multi_a(2,@1,@2))",
    "tr(@0,{and_v(v:pk(@1),older(1008)),and_v(v:pk(@2),older(52560))})",
    "wsh(or_d(multi(2,@0,@1),and_v(v:pkh(@2),older(52560))))",
    "wsh(or_d(pk(@0),and_v(v:multi(2,@1,@2),older(4032))))",
    "wsh(sortedmulti(2,@0,@1,@2,@3))",
    "wsh(or_d(multi(2,@0,@1),and_v(v:multi(2,@2,@3),older(52560))))",
    "tr(@0,sortedmulti_a(2,@1,@2,@3))",
];

/// A Refugium that the wallet made, and another of the same shapes.
struct Refugium {
    /// Each shape's template, its keys as `@seat`.
    templates: Vec<String>,
    card: Vec<String>,
    digest: String,
    set_id: String,
    print: String,
    keys: BTreeMap<u8, Key>,
    /// Each seat's plate as Create hands it to Restore.
    plates: BTreeMap<u8, String>,
    checks: Vec<String>,
    /// The kits as Create shows them, where the Create screen made the card.
    kits: Vec<PublicKit>,
    /// The card declares fingerprints.
    fps: bool,
    /// Another Refugium's keys: the same shapes and seats.
    other: BTreeMap<u8, Key>,
}

struct At(u64);

impl Clock for At {
    fn now(&self) -> u64 {
        self.0
    }
}

const NOW: u64 = 1_790_986_000;
const TIP: Tip = Tip {
    blocks: TIP_HEIGHT,
    mediantime: TIP_TIME,
};

fn person(m: &mut CreateModel, name: &str, roles: &[Role]) -> RowId {
    let id = m.add_person();
    m.set_person_name(id, name);
    for r in roles {
        m.tick_role(id, *r, true);
    }
    id
}

/// Build my own, drawn as a person clicks it: `None` where Create does not take the draw.
fn draw_created(r: &mut Rng, who: u32) -> Option<Refugium> {
    let mut m = CreateModel::new();
    m.set_now(NOW);
    let a = m.people()[0];
    m.set_person_name(a, "Ann");
    let mut signers = vec![a];
    let mut heirs = Vec::new();
    for name in ["Ben", "Cara", "Dan"].iter().take(1 + r.below(3)) {
        let roles: &[Role] = r.of(&[
            &[Role::Cosigner][..],
            &[Role::Heir],
            &[Role::Cosigner, Role::Heir],
        ]);
        let p = person(&mut m, name, roles);
        if roles.contains(&Role::Cosigner) {
            signers.push(p);
        }
        if roles.contains(&Role::Heir) {
            heirs.push(p);
        }
    }
    if !heirs.is_empty() && r.pct(20) {
        let e = person(&mut m, "Eve", &[Role::Helper]);
        m.set_person_heir_card(heirs[0], HeirCard::Executor(Some(e)));
    }
    let bands = [Band::Vault, Band::Middle, Band::Everyday];
    for band in bands.iter().take(1 + r.below(3)) {
        let id = m.add_refuge(*band)?;
        let mut kinds = vec![(PathKind::Multisig, signers.clone())];
        if signers.len() > 1 && r.pct(40) {
            kinds[0].0 = PathKind::Decaying;
        }
        if r.pct(35) {
            kinds.push((PathKind::Emergency, vec![a]));
        }
        for h in &heirs {
            if r.pct(70) {
                kinds.push((PathKind::PrimaryHeir, vec![*h]));
            }
        }
        for (n, (kind, people)) in kinds.iter().enumerate() {
            m.open_picker(id);
            people.iter().for_each(|p| m.picker_tick(*p, true));
            m.picker_choose(*kind);
            let p = m.picker_add()?;
            if *kind == PathKind::Decaying {
                m.set_path_keys(p, u32::try_from(people.len()).unwrap());
                m.set_path_keys_after(p, 1);
                m.set_field(p, Field::DecayWait, "12960");
            }
            if n > 0 {
                wait(&mut m, p, 26_280 + 4_032 * n + 144 * r.below(20));
            }
        }
    }
    m.type_keys_by_hand();
    let seeds = m.seat_seeds();
    let keys_of = |who: u32| -> BTreeMap<u8, Key> {
        (0u8..)
            .zip(&seeds)
            .map(|(seat, s)| {
                let first = seeds.iter().position(|o| o == s).unwrap();
                (seat, key(who + u32::try_from(first).unwrap(), seat))
            })
            .collect()
    };
    let keys = keys_of(who);
    for (seat, k) in &keys {
        m.edit_key(usize::from(*seat), &k.record());
    }
    m.set_sibling_tick(true);
    let templates = templates_of(&m.shapes_text(TIP));
    let (mut node, sc) = connected();
    sc.reply(
        Method::GetBlockchainInfo,
        watch_support::tip_reply(TIP_HEIGHT, TIP_TIME),
    );
    let mut core = sc.clone();
    stack(|| m.mint(&mut node, &mut core, &At(NOW), &CreateRealApi)).ok()?;
    let src = m.finish_source()?;
    let held = finish::held_inputs(&src).unwrap();
    let kits = (0..m.step5()?.cards.len())
        .map(|i| m.public_kit(i).unwrap())
        .collect();
    Some(Refugium {
        templates,
        card: src.card,
        digest: src.digest,
        set_id: src.set_id,
        print: m.save_text().unwrap(),
        keys,
        plates: by_seat(&held.plates),
        checks: held.seat_checks,
        kits,
        fps: true,
        other: keys_of(who + 50),
    })
}

fn wait(m: &mut CreateModel, p: PathId, blocks: usize) {
    m.set_wait_on(p, true);
    m.set_field(p, Field::Wait, &blocks.to_string());
}

/// The templates of a shapes file.
fn templates_of(file: &str) -> Vec<String> {
    file.lines()
        .filter_map(|l| l.strip_prefix("template "))
        .map(str::to_owned)
        .collect()
}

fn by_seat(bound: &[String]) -> BTreeMap<u8, String> {
    bound
        .iter()
        .map(|p| {
            let (seat, strings) = p.strip_prefix('@').unwrap().split_once('=').unwrap();
            (seat.parse().unwrap(), strings.to_owned())
        })
        .collect()
}

/// A card of one to three of [`SHAPES`] over shared seats, as `mr create` makes it.
fn draw_typed(r: &mut Rng, who: u32) -> Option<Refugium> {
    let mut templates: Vec<String> = Vec::new();
    let mut used = 0u8;
    for _ in 0..1 + r.below(3) {
        let s = r.of(SHAPES);
        let n = u8::try_from(seats(s).len()).unwrap();
        // Its seats begin at one that the shapes before have, or just after them.
        let first = u8::try_from(r.below(usize::from(used) + 1)).unwrap();
        let t = fill(s, &mut |i| format!("@{}", first + i));
        if templates.contains(&t) || first + n > 6 {
            continue;
        }
        used = used.max(first + n);
        templates.push(t);
    }
    let fps = r.pct(40);
    let keys = |who: u32| (0..used).map(move |i| key(who + u32::from(i), i));
    let file = tempfile::NamedTempFile::new().unwrap();
    let blocks: Vec<String> = templates
        .iter()
        .map(|t| format!("template {t}\nslots none"))
        .collect();
    std::fs::write(file.path(), blocks.join("\n\n") + "\n").unwrap();
    let made = stack(|| make(Err(file.path()), keys(who).collect(), fps)).ok()?;
    let map = |v: &mut dyn Iterator<Item = Key>| v.map(|k| (k.seat, k)).collect();
    Some(Refugium {
        templates,
        card: made.card,
        digest: made.digest,
        set_id: made.set_id,
        print: made.print,
        keys: map(&mut keys(who)),
        plates: by_seat(&made.plates),
        checks: made.checks,
        kits: Vec::new(),
        fps,
        other: map(&mut keys(who + 50)),
    })
}

impl Refugium {
    fn wallets(&self, keys: &BTreeMap<u8, Key>) -> Vec<Wallet> {
        self.templates
            .iter()
            .enumerate()
            .map(|(k, t)| wallet(t, k, keys))
            .collect()
    }

    /// The ties of the wallets that `seat` signs in, rising.
    fn ties(&self, wallets: &[Wallet], seat: u8) -> Vec<[u8; 4]> {
        let set: BTreeSet<[u8; 4]> = self
            .templates
            .iter()
            .zip(wallets)
            .filter(|(t, _)| seats(t).contains(&seat))
            .map(|(_, w)| w.tie)
            .collect();
        set.into_iter().collect()
    }
}

// ---- Restore ---------------------------------------------------------------------------------

/// A key as it is given to Restore.
#[derive(Clone, Debug)]
struct Given {
    key: Key,
    /// The ties on its plate; `None` for a key record.
    plate: Option<Vec<[u8; 4]>>,
    text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Right,
    OneNames,
    Untied,
    Records,
    RecordsAndOneUntied,
    Missing,
    Swapped,
    Doubled,
    ForeignPlate,
    ForeignUntied,
    ForeignBesideRecords,
    AllForeign,
    AllForeignUntied,
    /// Right plates, and one of a right key that names only other wallets.
    OtherTies,
    /// One right plate, one that names only other wallets, the others none.
    OtherTiesAndUntied,
}

const KINDS: [Kind; 15] = [
    Kind::OtherTies,
    Kind::OtherTiesAndUntied,
    Kind::Right,
    Kind::OneNames,
    Kind::Untied,
    Kind::Records,
    Kind::RecordsAndOneUntied,
    Kind::Missing,
    Kind::Swapped,
    Kind::Doubled,
    Kind::ForeignPlate,
    Kind::ForeignUntied,
    Kind::ForeignBesideRecords,
    Kind::AllForeign,
    Kind::AllForeignUntied,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Word {
    Refused,
    NoWallet,
    Nothing,
}

/// The keys of one run.
fn given(r: &mut Rng, x: &Refugium, kind: Kind, own: &[Wallet], other: &[Wallet]) -> Vec<Given> {
    let plate = |k: &Key, ties: Vec<[u8; 4]>| Given {
        key: k.clone(),
        text: format!("@{}={}", k.seat, k.plate(&ties, x.fps)),
        plate: Some(ties),
    };
    let record = |k: &Key| Given {
        key: k.clone(),
        text: k.record(),
        plate: None,
    };
    let right = |i: &u8| {
        let mut g = plate(&x.keys[i], x.ties(own, *i));
        // The wallet's own strings, not this test's.
        g.text = format!("@{i}={}", x.plates[i]);
        g
    };
    let foreign = |i: &u8| plate(&x.other[i], x.ties(other, *i));
    let all: Vec<u8> = x.keys.keys().copied().collect();
    let one = r.of(&all);
    let but = |f: &dyn Fn(&u8) -> Given, g: Given| -> Vec<Given> {
        all.iter()
            .map(|i| if *i == one { g.clone() } else { f(i) })
            .collect()
    };
    let untied = |i: &u8| plate(&x.keys[i], vec![]);
    match kind {
        Kind::Right => all.iter().map(right).collect(),
        Kind::OneNames => but(&untied, right(&one)),
        Kind::Untied => all.iter().map(untied).collect(),
        Kind::Records => all.iter().map(|i| record(&x.keys[i])).collect(),
        Kind::RecordsAndOneUntied => but(&|i| record(&x.keys[i]), untied(&one)),
        Kind::Missing => all.iter().filter(|i| **i != one).map(right).collect(),
        Kind::Swapped => {
            let two = (one + 1) % u8::try_from(all.len()).unwrap();
            let mut v: Vec<Given> = all.iter().map(right).collect();
            for (at, from) in [(one, two), (two, one)] {
                v[usize::from(at)] = Given {
                    text: format!("@{at}={}", x.plates[&from]),
                    ..right(&from)
                };
            }
            v
        }
        Kind::Doubled => {
            let mut v: Vec<Given> = all.iter().map(right).collect();
            v.push(untied(&one));
            v
        }
        Kind::ForeignPlate => but(&right, foreign(&one)),
        Kind::ForeignUntied => but(&right, plate(&x.other[&one], vec![])),
        Kind::ForeignBesideRecords => but(&|i| record(&x.keys[i]), foreign(&one)),
        Kind::OtherTies => but(&right, plate(&x.keys[&one], x.ties(other, one))),
        Kind::OtherTiesAndUntied => {
            let mut v = but(&untied, plate(&x.keys[&one], x.ties(other, one)));
            let two = (one + 1) % u8::try_from(all.len()).unwrap();
            v[usize::from(two)] = right(&two);
            v
        }
        Kind::AllForeign => all.iter().map(foreign).collect(),
        Kind::AllForeignUntied => all.iter().map(|i| plate(&x.other[i], vec![])).collect(),
    }
}

/// What Restore must say, by the rules of the spec (V1 to V3 and R4), the plates that name only
/// other wallets beside one that names a wallet of the keys, by number, and those wallets. A set
/// that does not fill the seats, or that the card's fingerprints or the seat checks speak against,
/// is refused before any tie.
fn expected(
    x: &Refugium,
    kind: Kind,
    given: &[Given],
    checks: bool,
) -> (Word, Vec<usize>, Option<Vec<Wallet>>) {
    if matches!(kind, Kind::Missing | Kind::Swapped | Kind::Doubled) {
        return (Word::Refused, vec![], None);
    }
    let keys: BTreeMap<u8, Key> = given.iter().map(|g| (g.key.seat, g.key.clone())).collect();
    if keys != x.keys && (x.fps || checks) {
        return (Word::Refused, vec![], None);
    }
    let wallets = x.wallets(&keys);
    let on = |t: &str| -> Vec<&Vec<[u8; 4]>> {
        let s = seats(t);
        given
            .iter()
            .filter(|g| s.contains(&g.key.seat))
            .filter_map(|g| g.plate.as_ref())
            .collect()
    };
    let shapes: Vec<_> = x.templates.iter().zip(&wallets).collect();
    let named = |t: &str, w: &Wallet| on(t).iter().any(|p| p.contains(&w.tie));
    // The keys of the wallets that a plate names, joined where two share one.
    let mut groups: Vec<BTreeSet<u8>> = Vec::new();
    for (t, _) in shapes.iter().filter(|(t, w)| named(t, w)) {
        let mut all: BTreeSet<u8> = seats(t).into_iter().collect();
        groups.retain(|g| {
            let apart = g.is_disjoint(&all);
            if !apart {
                all.extend(g);
            }
            apart
        });
        groups.push(all);
    }
    let mut word = Word::Nothing;
    let mut strays = BTreeSet::new();
    for (t, w) in &shapes {
        let s: BTreeSet<u8> = seats(t).into_iter().collect();
        let plates = on(t);
        if named(t, w) || groups.iter().any(|g| s.is_subset(g)) || plates.is_empty() {
            strays.extend((1..).zip(given).filter_map(|(n, g)| {
                let ties = g.plate.as_ref()?;
                let own = ties.iter().any(|t| wallets.iter().any(|w| w.tie == *t));
                (s.contains(&g.key.seat) && !ties.is_empty() && !own).then_some(n)
            }));
            continue;
        }
        word = word.min(if plates.iter().all(|p| p.is_empty()) {
            Word::NoWallet
        } else {
            Word::Refused
        });
    }
    if word == Word::Refused {
        strays.clear();
    }
    (word, strays.into_iter().collect(), Some(wallets))
}

/// The real mr, and what Check's export gave it and got.
#[derive(Default)]
struct Kept(Mutex<Option<(Vec<String>, Vec<WatchDescriptor>)>>);

impl RestoreApi for Kept {
    fn verify(&self, r: VerifyRequest, n: Network, io: &mut dyn Io) -> Outcome<()> {
        RealApi.verify(r, n, io)
    }
    fn export(
        &self,
        r: ExportRequest,
        n: Network,
        io: &mut dyn Io,
    ) -> Outcome<Vec<WatchDescriptor>> {
        let keys = r.keys.keys.clone();
        let o = RealApi.export(r, n, io);
        if let Ok((_, list)) = &o.result {
            *self.0.lock().unwrap() = Some((keys, list.clone()));
        }
        o
    }
}

/// What Restore said of a set.
struct Said {
    word: Word,
    /// The lines on plates of another wallet.
    strays: Vec<String>,
    /// Whether it said that the plates are not of one Refugium.
    of_two: bool,
    text: String,
    /// The keys it gave to mr's export, and the descriptors for Bitcoin Core.
    export: Option<(Vec<String>, Vec<WatchDescriptor>)>,
}

/// Restore's word on `given`, typed and checked.
fn checked(x: &Refugium, given: &[Given], checks: &[&str]) -> Said {
    let (mut node, sc) = connected();
    let texts: Vec<&str> = given.iter().map(|g| g.text.as_str()).collect();
    let mut m = model(&x.card.join("\n"), &texts, checks);
    let kept = Kept::default();
    stack(|| check_at(&mut m, &mut node, &sc, &kept, TIP_HEIGHT));
    let export = kept.0.into_inner().unwrap();
    let s = m.step5(&node);
    let watch = m.watch_gate(&node).enabled;
    let text = format!(
        "{:?} watch {watch}\n{:?}\n{:?}\n{:?}",
        s.state, s.text, s.lead, s.strays
    );
    if !s.strays.is_empty() {
        assert!(s.state.amber(), "{text}");
        assert!(!s.text.unwrap().contains("and the key plates"), "{text}");
    }
    let of_two = s.lead.first().is_some_and(|l| l == KEY_PLATES_NOT_OF_ONE);
    let word = if !s.state.watchable() {
        assert!(matches!(s.state, Step5State::VerifyRefused(_)), "{text}");
        assert!(!watch && export.is_none(), "{text}");
        Word::Refused
    } else {
        assert!(watch && export.is_some(), "{text}");
        if s.text
            .is_some_and(|t| t.starts_with(KEY_PLATES_NAME_NO_WALLET))
        {
            assert!(s.state.amber(), "{text}");
            Word::NoWallet
        } else {
            Word::Nothing
        }
    };
    Said {
        word,
        strays: s.strays,
        of_two,
        text,
        export,
    }
}

/// The first two receive and change addresses of shape `k`: the Receive page's call, and the
/// descriptors that Restore would hand to Bitcoin Core.
fn addresses(
    x: &Refugium,
    k: usize,
    (keys, list): &(Vec<String>, Vec<WatchDescriptor>),
    checks: &[&str],
) -> (Vec<String>, Vec<String>) {
    let mut own = Vec::new();
    for change in [false, true] {
        for index in [0, 1] {
            let mut a = AddressRequest {
                card: x.card.clone(),
                shape: (x.templates.len() > 1).then_some(k),
                index,
                change,
                keys: KeyRequest {
                    keys: keys.clone(),
                    ..Default::default()
                },
                ..Default::default()
            };
            a.seat_checks.seat_check = checks
                .iter()
                .map(|c| mr_codec::seatcheck::parse(c).unwrap())
                .collect();
            a.tip.height = u32::try_from(TIP_HEIGHT).unwrap();
            a.tip.time = u32::try_from(TIP_TIME).unwrap();
            a.tip.accept_tip = true;
            let mut io = ScriptedIo::new("");
            let o = stack(|| RealAddressApi.address(a, Network::Signet, &mut io));
            let text = o.stderr().as_str().to_owned();
            own.push(o.result.ok().and_then(|(_, a)| a).unwrap_or(text));
        }
    }
    let mut exported = Vec::new();
    for change in [false, true] {
        let chain = format!("/{}/*", 2 * k + usize::from(change));
        let d = list
            .iter()
            .find(|d| d.change == change && d.descriptor.contains(&chain))
            .unwrap_or_else(|| panic!("no descriptor {chain}: {list:?}"));
        let d = Descriptor::<DescriptorPublicKey>::from_str(&d.descriptor).unwrap();
        for i in [0, 1] {
            let at = d.derive_at_index(i).unwrap();
            exported.push(at.address(bitcoin::Network::Signet).unwrap().to_string());
        }
    }
    (own, exported)
}

// ---- the run ---------------------------------------------------------------------------------

/// What was compared, by name.
#[derive(Default)]
struct Counts(Mutex<BTreeMap<String, usize>>);

impl Counts {
    fn add(&self, what: &str, n: usize) {
        *self.0.lock().unwrap().entry(what.to_owned()).or_default() += n;
    }
}

/// The kits: each plate of each kit names the wallets of its key; a saved setup gives the same.
fn compare_kits(x: &Refugium, own: &[Wallet], c: &Counts) {
    let plates_of = |k: &PublicKit| {
        let mut v: BTreeMap<u8, Vec<String>> = BTreeMap::new();
        for r in k.records.iter().filter(|r| r.value.starts_with("mk1")) {
            v.entry(r.seat.unwrap()).or_default().push(r.value.clone());
        }
        v
    };
    let each = |seat: u8, strings: &str, from: &str| {
        assert_eq!(
            ties_on(strings),
            x.ties(own, seat),
            "{from}, seat @{seat} of {:?}",
            x.templates
        );
        assert_eq!(strings, x.plates[&seat], "{from}: one form of the plate");
        c.add(&format!("plates: {from}"), 1);
    };
    assert_eq!(x.plates.len(), x.keys.len());
    for (seat, p) in &x.plates {
        assert_eq!(ties_on(p), x.ties(own, *seat), "{:?}", x.templates);
        c.add("plates: Create's finish", 1);
    }
    for kit in &x.kits {
        for (seat, p) in plates_of(kit) {
            each(seat, &p.join(" "), "a kit of the Create screen");
        }
    }
    let held = HeldInputs {
        card: x.card.clone(),
        digest: x.digest.clone(),
        plates: Vec::new(),
        seat_checks: Vec::new(),
        born: None,
    };
    let saved = PublicKit::from_saved(&x.print, &held);
    assert!(!saved.is_empty(), "the notes give no kit: {}", x.print);
    for kit in &saved {
        for (seat, p) in plates_of(kit) {
            each(seat, &p.join(" "), "a kit from the saved notes");
        }
    }
    use support::kits::{
        CARD_DIGEST, CARD_TEXT, KIT_NOTES, NETWORK, PLATE, SEAT_CHECK, record, seams,
    };
    let mut r = vec![
        record(CARD_TEXT, x.card.join("\n")),
        record(CARD_DIGEST, x.digest.clone()),
        record(NETWORK, "signet"),
        record(KIT_NOTES, x.print.clone()),
    ];
    r.extend(x.checks.iter().map(|s| record(SEAT_CHECK, s.clone())));
    r.extend(
        x.plates
            .iter()
            .map(|(i, p)| record(PLATE, format!("@{i}={p}"))),
    );
    let names = Names {
        by_seat: x.keys.keys().map(|i| (*i, format!("p{i}"))).collect(),
        owner: 0,
        one_person: Default::default(),
    };
    match KitsModel::open(&r, seams(), Some(&names), false) {
        Ok(m) => {
            for card in (0..m.people().len()).flat_map(|i| m.cards(i)) {
                if let Some(seat) = card.seat {
                    each(seat, &card.strings.join(" "), "the Kits page");
                }
            }
        }
        // The page asks for the names of the people: no plate is shown.
        Err(OpenKits::Names { .. }) => c.add("the Kits page asked for names", 1),
        Err(e) => panic!("{e:?}: {:?}", x.templates),
    }
}

/// Every printed `mk encode` line, run: the plate that the wallet cuts.
fn compare_mk(bin: &str, x: &Refugium, c: &Counts) {
    for l in x.print.lines().map(str::trim) {
        let Some((seat, rest)) = ["kit mk1 plate for seat @", "extra plate for seat @"]
            .iter()
            .find_map(|p| l.strip_prefix(p))
            .and_then(|r| r.split_once(':'))
        else {
            continue;
        };
        let command = rest.split('`').nth(1).unwrap();
        let (code, out, err) = run(bin, command);
        assert_eq!(code, 0, "{command}: {err}");
        let seat: u8 = seat.split(' ').next().unwrap().parse().unwrap();
        assert_eq!(strings(&out, "mk1"), x.plates[&seat], "{command}");
        c.add("mk encode lines run", 1);
    }
}

/// `mr verify`'s word on `given`, and the plates that it says name another wallet.
fn mr_word(
    bin: &str,
    x: &Refugium,
    given: &[Given],
    checks: &[&str],
) -> (Word, Vec<usize>, String) {
    let mut a = format!("mr verify --network signet {}", x.card.join(" "));
    for g in given {
        write!(a, " --keys \"{}\"", g.text).unwrap();
    }
    for s in checks {
        write!(a, " --seat-check {s}").unwrap();
    }
    let (code, out, err) = run(bin, &a);
    let word = if code != 0 {
        Word::Refused
    } else if out.contains(" name no wallet: ") {
        Word::NoWallet
    } else {
        Word::Nothing
    };
    let strays = (1..=given.len())
        .filter(|n| err.contains(&format!("key plate {n} names another wallet (")))
        .collect();
    (word, strays, format!("{a}\n{out}{err}"))
}

fn compare_core(core: &str, x: &Refugium, own: &[Wallet], left: &AtomicUsize, c: &Counts) {
    let cli = |args: &str| {
        let (code, out, err) = run("/nonexistent", &format!("{core} {args}"));
        assert_eq!(code, 0, "{args}: {err}");
        serde_json::from_str::<serde_json::Value>(&out).unwrap()
    };
    for (k, t) in x.templates.iter().enumerate() {
        let take = left.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1));
        if take.is_err() {
            return;
        }
        let mut got = Vec::new();
        for chain in [2 * k, 2 * k + 1] {
            let d = descriptor(t, chain, &x.keys).replace('\'', "h");
            let info = cli(&format!("getdescriptorinfo \"{d}\""));
            let sum = info["checksum"].as_str().unwrap();
            let list = cli(&format!("deriveaddresses \"{d}#{sum}\" \"[0,1]\""));
            got.extend(
                list.as_array()
                    .unwrap()
                    .iter()
                    .map(|a| a.as_str().unwrap().to_owned()),
            );
        }
        assert_eq!(got, own[k].addresses, "Bitcoin Core: {t}");
        c.add("wallets compared with Bitcoin Core", 1);
    }
}

fn compare(n: usize, seed: u64, core_left: &AtomicUsize, c: &Counts) {
    let mut r = Rng(seed ^ (n as u64).wrapping_mul(0x2545_f491_4f6c_dd1d));
    let by_screen = n.is_multiple_of(2);
    let x = loop {
        let who = u32::try_from(r.below(1 << 30)).unwrap();
        let x = if by_screen {
            draw_created(&mut r, who)
        } else {
            draw_typed(&mut r, who)
        };
        match x {
            Some(x) => break x,
            None => c.add("draws that Create refused", 1),
        }
    };
    c.add(
        if by_screen {
            "Refugiums: the Create screen"
        } else {
            "Refugiums: mr create"
        },
        1,
    );
    assert_eq!(x.set_id.len(), 16);
    let (own, other) = (x.wallets(&x.keys), x.wallets(&x.other));
    c.add("wallets", own.len());
    let bin = bin();
    if let Some(bin) = &bin {
        for (k, t) in x.templates.iter().enumerate() {
            assert_eq!(md_wallet(bin, t, k, &x.keys), own[k], "md: {t}");
            c.add("wallets compared with md", 1);
        }
        compare_mk(bin, &x, c);
    }
    if let Ok(core) = std::env::var("RW_TIE_CORE") {
        compare_core(&core, &x, &own, core_left, c);
    }
    compare_kits(&x, &own, c);

    for _ in 0..3 {
        let kind = r.of(&KINDS);
        if x.keys.len() < 2 && matches!(kind, Kind::Swapped | Kind::OtherTiesAndUntied) {
            continue;
        }
        let checks: Vec<&str> = if r.pct(50) {
            x.checks.iter().map(String::as_str).collect()
        } else {
            Vec::new()
        };
        let set = given(&mut r, &x, kind, &own, &other);
        let (want, strays, wallets) = expected(&x, kind, &set, !checks.is_empty());
        let Said {
            word: got,
            strays: named,
            of_two,
            text,
            export,
        } = checked(&x, &set, &checks);
        let about = format!(
            "case {n} {kind:?}, {} checks, {:?}\n{text}",
            checks.len(),
            x.templates
        );
        assert_eq!(got, want, "{about}");
        let lines: Vec<String> = (strays.iter().copied())
            .map(key_plate_of_another_wallet)
            .collect();
        assert_eq!(named, lines, "{about}");
        if !strays.is_empty() {
            c.add("sets with a plate of another wallet named", 1);
        }
        if of_two {
            assert_eq!(want, Word::Refused, "{about}");
        }
        if let Some(bin) = &bin {
            let (mr, of_mr, said) = mr_word(bin, &x, &set, &checks);
            assert_eq!(mr, got, "{about}\n{said}");
            assert_eq!(of_mr, strays, "{about}\n{said}");
            c.add("verdicts compared with mr verify", 1);
        }
        c.add(&format!("{kind:?}: {got:?}"), 1);
        if got == Word::Refused {
            continue;
        }
        let (wallets, export) = (wallets.unwrap(), export.unwrap());
        for (k, w) in wallets.iter().enumerate() {
            let (page, core) = addresses(&x, k, &export, &checks);
            if checks.is_empty() {
                // Nothing ties the keys to their seats: Receive gives no address.
                let refused = |a: &String| a.contains("nothing on this card ties this key");
                assert!(page.iter().all(refused), "Receive: {about}\n{page:?}");
                c.add("address sets that Receive refused", 1);
            } else {
                assert_eq!(page, w.addresses, "Receive: {about}");
                c.add("address sets of Receive", 1);
            }
            assert_eq!(core, w.addresses, "the export: {about}");
            c.add("address sets of the export", 1);
            // Without a word on the plates, a tied set is of the wallet that its plates name.
            let tied = |g: &&Given| g.plate.as_ref().is_some_and(|p| !p.is_empty());
            if got == Word::Nothing && set.iter().any(|g| tied(&g)) {
                let ties: BTreeSet<_> = set
                    .iter()
                    .filter_map(|g| g.plate.clone())
                    .flatten()
                    .collect();
                assert!(ties.contains(&w.tie) || wallets.len() > 1, "{about}");
            }
        }
    }
}

fn number(name: &str, default: usize) -> usize {
    std::env::var(name).map_or(default, |v| v.parse().unwrap())
}

fn run_cases(cases: usize) -> BTreeMap<String, usize> {
    let seed = number("RW_TIE_SEED", 9) as u64;
    let core_left = AtomicUsize::new(number("RW_TIE_CORE_CASES", 100));
    let (next, counts) = (AtomicUsize::new(0), Counts::default());
    std::thread::scope(|s| {
        for _ in 0..number("RW_TIE_THREADS", 4) {
            s.spawn(|| {
                loop {
                    let n = next.fetch_add(1, Ordering::SeqCst);
                    if n >= cases {
                        break;
                    }
                    compare(n, seed, &core_left, &counts);
                }
            });
        }
    });
    let counts = counts.0.into_inner().unwrap();
    for (what, n) in &counts {
        println!("{n:>7}  {what}");
    }
    counts
}

#[test]
fn random_refugiums_name_their_own_wallets() {
    let c = run_cases(24);
    assert_eq!(
        c["Refugiums: the Create screen"] + c["Refugiums: mr create"],
        24
    );
}

/// The large run, with the programs of `RW_TIE_BIN`.
#[test]
#[ignore = "minutes; set RW_TIE_BIN"]
fn random_refugiums_against_the_programs() {
    assert!(bin().is_some(), "set RW_TIE_BIN");
    let c = run_cases(number("RW_TIE_CASES", 1000));
    for kind in KINDS {
        let lead = format!("{kind:?}: ");
        assert!(c.keys().any(|k| k.starts_with(&lead)), "{kind:?} never ran");
    }
}
