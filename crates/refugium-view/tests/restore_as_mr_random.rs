//! Random signet Refugiums of one to three refuges, restored on this wallet's page and by the
//! `mr` program from the same card, key plates and seat checks, with the plates all short, all
//! long and mixed. The page's verify print, set id and policy ids must be `mr`'s; the
//! descriptors the page gives Bitcoin Core must be those of `mr export`, and their first receive
//! and change addresses those of `mr address`. A plate of another path or of another seed must
//! be refused by both, with the same words. Public test keys, signet only.
//!
//! `MR_BIN` names the program (else `mr` on `PATH`), of the revision of the `mr-codec` pin; a
//! missing program fails the test, never skips it. `RW_AS_MR_SEED` sets the generator's seed and
//! `RW_AS_MR_CASES` the number of Refugiums; a failure prints both, the case and the input.
#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stderr)]

mod balance_support;
mod tie_support;
mod watch_support;

use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;
use std::str::FromStr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use bitcoin::bip32::DerivationPath;
use miniscript::{Descriptor, DescriptorPublicKey};
use mr_codec::api::{self, KeyRequest, Network, PlateUse, ScriptedIo, WatchDescriptor};
use refugium_node::core::Method;
use refugium_node::fake::{Event, ScriptedCore};
use refugium_node::node::Node;
use refugium_view::restore::{RealApi, RestoreModel, Step6State};
use serde_json::{Value, json};
use tie_support::{Key, key, path, stack};
use watch_support::{
    TIP_HEIGHT, TIP_TIME, check_at, connected, import_ok, model, observe_empty, start_block,
    walletinfo, watch,
};

const DEFAULT_SEED: u64 = 1;
const DEFAULT_CASES: u64 = 480;
const THREADS: usize = 4;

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
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// A template of `n` seats.
fn template(n: u8, r: &mut Rng) -> String {
    let w = 4383 + r.below(48_000);
    let t = 1_850_000_000 + r.below(100_000_000);
    let all = (0..n)
        .map(|i| format!("@{i}"))
        .collect::<Vec<_>>()
        .join(",");
    match (n, r.below(6)) {
        (1, p) if p % 2 == 0 => "wsh(pk(@0))".into(),
        (1, _) => "tr(@0)".into(),
        (2, 0) => format!("wsh(or_d(pk(@0),and_v(v:pkh(@1),older({w}))))"),
        (2, 1) => "tr(@0,pk(@1))".into(),
        (2, 2) => format!("wsh(or_d(pk(@0),and_v(v:pkh(@1),after({t}))))"),
        (3, 0) => format!("wsh(or_d(multi(2,@0,@1),and_v(v:pkh(@2),older({w}))))"),
        (3, 1) => format!("wsh(or_d(pk(@0),and_v(v:multi(2,@1,@2),after({t}))))"),
        (3, 2) => format!("tr(@0,{{pk(@1),and_v(v:pk(@2),after({t}))}})"),
        (4, 0) => format!("wsh(or_d(multi(2,@0,@1),and_v(v:multi(1,@2,@3),after({t}))))"),
        (4, 1) => format!("wsh(or_d(multi(2,@0,@1),and_v(v:multi(2,@2,@3),older({w}))))"),
        (5, 0) => format!("wsh(or_d(multi(2,@0,@1,@2),and_v(v:multi(2,@3,@4),older({w}))))"),
        (5, 1) => format!("wsh(or_d(multi(2,@0,@1,@2),and_v(v:multi(1,@3,@4),after({t}))))"),
        _ => format!("wsh(sortedmulti({},{all}))", 1 + r.below(u64::from(n))),
    }
}

/// `t` with `by` added to each seat number.
fn shift(t: &str, by: u8) -> String {
    let mut parts = t.split('@');
    let mut out = parts.next().unwrap().to_owned();
    for p in parts {
        let n = p.len() - p.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let seat = p[..n].parse::<u8>().unwrap() + by;
        out = format!("{out}@{seat}{}", &p[n..]);
    }
    out
}

/// A drawn Refugium, before its card is made.
struct Drawn {
    templates: Vec<String>,
    keys: Vec<Key>,
    /// The person of each seat, for [`key`].
    who: Vec<u32>,
    /// A person whose key is at no seat.
    stranger: u32,
    fps: bool,
}

impl Drawn {
    /// The shapes file `mr create --shapes` reads.
    fn shapes(&self) -> String {
        let one = |t: &String| {
            let dated = if t.contains("after(") {
                "\ndelta-seconds 31536000"
            } else {
                ""
            };
            format!("template {t}\nslots none{dated}")
        };
        self.templates
            .iter()
            .map(one)
            .collect::<Vec<_>>()
            .join("\n\n")
            + "\n"
    }
}

/// One to three shapes of one to five seats, the seats sometimes shared between shapes, one seed
/// sometimes at two seats, the card with or without fingerprints.
fn draw(refuges: u64, r: &mut Rng) -> Drawn {
    let mut templates: Vec<String> = Vec::new();
    let mut used = 0u8;
    let share = r.below(2) == 0;
    for _ in 0..refuges {
        let n = 1 + u8::try_from(r.below(5)).unwrap();
        let t = template(n, r);
        let first = if share && used > 0 {
            u8::try_from(r.below(u64::from(used) + 1)).unwrap()
        } else {
            used
        };
        let t = shift(&t, first);
        if templates.contains(&t) {
            continue;
        }
        used = used.max(first + n);
        templates.push(t);
    }
    let base = u32::try_from(r.below(1 << 30)).unwrap();
    let twice = used > 1 && r.below(5) == 0;
    let who: Vec<u32> = (0..used)
        .map(|i| {
            if twice && i == used - 1 {
                base
            } else {
                base + u32::from(i)
            }
        })
        .collect();
    Drawn {
        keys: (0..used).map(|i| key(who[usize::from(i)], i)).collect(),
        templates,
        who,
        stranger: base + 1_000,
        fps: r.below(3) > 0,
    }
}

/// What both sides are given.
struct Card {
    card: Vec<String>,
    /// Each seat's plate, `@j=mk1… mk1…`.
    plates: Vec<String>,
    /// Each seat's check number, `<set id>:@j=sc:…`.
    checks: Vec<String>,
}

/// `api::create` of the drawn shapes, each seat's plate and check number.
fn make(x: &Drawn) -> Result<Card, String> {
    // One seed, one letter.
    let letters: Vec<String> = (x.keys.iter())
        .map(|k| {
            let first = x.keys.iter().position(|o| o.fingerprint == k.fingerprint);
            char::from(b'A' + u8::try_from(first.unwrap()).unwrap()).to_string()
        })
        .collect();
    let seeds: BTreeSet<&str> = letters.iter().map(String::as_str).collect();
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), x.shapes()).unwrap();
    let mut a = api::CreateRequest::default();
    a.shapes = Some(file.path().to_owned());
    a.height = Some(324_700);
    a.time = Some(1_790_985_704);
    a.accept_tip = true;
    a.accept_deadline = true;
    a.accept_set_end = x.templates.iter().any(|t| t.contains("after("));
    a.same_seed = seeds.len() < x.keys.len();
    a.hot_cold_seed = true;
    a.no_fingerprints = !x.fps;
    if !x.fps {
        a.accept_typed_letter = (0..x.keys.len()).map(|i| format!("@{i}")).collect();
    }
    a.keys = KeyRequest {
        keys: x.keys.iter().map(Key::record).collect(),
        ..Default::default()
    };
    a.role = vec![format!(
        "creator=creator:{}",
        seeds.into_iter().collect::<Vec<_>>().join(",")
    )];
    a.seat_map = Some(letters.join(","));
    a.no_other_cards_on_these_paths = true;
    let mut io = ScriptedIo::new("");
    let o = api::create(a, Network::Signet, &mut io);
    let err = o.stderr().as_str().to_owned();
    let card = match o.result {
        Ok((0, Some(c))) => c,
        Ok((c, _)) => return Err(format!("code {c}: {err}")),
        Err(f) => return Err(f.message),
    };
    let plates = api::record_plates(
        card.strings.clone(),
        x.keys.iter().map(Key::record).collect(),
        Network::Signet,
        PlateUse::Cut,
    )
    .map_err(|f| f.message)?;
    let xpubs: Vec<_> = x.keys.iter().map(|k| k.xpub).collect();
    let decoded = mr_codec::chunked::decode_strings(&card.strings, Network::Signet).unwrap();
    let checks = (0..x.keys.len())
        .map(|i| {
            let sc = mr_codec::render::seat_check_xpubs(
                decoded.set_id().as_bytes(),
                u8::try_from(i).unwrap(),
                &xpubs,
            );
            format!("{}:@{i}={sc}", card.set_id)
        })
        .collect();
    Ok(Card {
        card: card.strings,
        plates,
        checks,
    })
}

fn decode_plate(plate: &str) -> mk_codec::KeyCard {
    let strings = plate.split_once('=').unwrap().1;
    let strings: Vec<&str> = strings.split_whitespace().collect();
    mk_codec::decode(&strings).unwrap()
}

fn encode_plate(seat: usize, card: &mk_codec::KeyCard) -> String {
    let text = format!("@{seat}={}", mk_codec::encode(card).unwrap().join(" "));
    assert_eq!(decode_plate(&text).short_path, card.short_path, "{text}");
    text
}

/// The plate with its path in the short or the long form.
fn replate(seat: usize, plate: &str, short: bool) -> String {
    let mut card = decode_plate(plate);
    card.short_path = short;
    encode_plate(seat, &card)
}

/// Plates that are not this wallet's, for `seat`: another path of the seat's seed and another
/// seed at the seat's path, each in the short and the long form.
fn wrong_plates(x: &Drawn, seat: usize, plate: &str) -> Vec<(&'static str, String)> {
    let ties = decode_plate(plate).wallet_ties;
    let cut = |k: &Key, at: DerivationPath, short: bool| {
        let fingerprint = Some(k.fingerprint);
        let mut card = mk_codec::KeyCard::new(ties.clone(), fingerprint, at, k.xpub);
        card.short_path = short;
        encode_plate(seat, &card)
    };
    let own = u8::try_from(seat).unwrap();
    let elsewhere = key(x.who[seat], own + 16);
    let there = DerivationPath::from_str(&format!("m/270028'/1'/{}'", own + 16)).unwrap();
    let other = key(x.stranger, own);
    vec![
        (
            "the seat's seed, another path, short",
            cut(&elsewhere, there.clone(), true),
        ),
        (
            "the seat's seed, another path, long",
            cut(&elsewhere, there, false),
        ),
        (
            "another seed, the seat's path, short",
            cut(&other, path(own), true),
        ),
        (
            "another seed, the seat's path, long",
            cut(&other, path(own), false),
        ),
    ]
}

// ---- the program ---------------------------------------------------------------------------

/// What `mr` gave: its exit code, stdout and stderr.
struct Said {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Said {
    /// stdout's lines, then stderr's.
    fn lines(&self) -> Vec<String> {
        let both = self.out.lines().chain(self.err.lines());
        both.map(str::to_owned).collect()
    }
}

fn mr(args: &[String]) -> Said {
    let program = std::env::var("MR_BIN").unwrap_or_else(|_| "mr".to_owned());
    let o = Command::new(&program)
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("the program {program:?} (set MR_BIN) does not run: {e}"));
    Said {
        code: o.status.code(),
        out: String::from_utf8(o.stdout).unwrap(),
        err: String::from_utf8(o.stderr).unwrap(),
    }
}

/// `mr`'s stdout; a failure of `mr` fails the test.
fn mr_ok(args: &[String]) -> String {
    let said = mr(args);
    assert_eq!(said.code, Some(0), "mr {}: {}", args.join(" "), said.err);
    said.out
}

/// `mr <command> --network signet <card> --keys <plates> [--seat-check …]`, `more` in front of
/// the card.
fn mr_args(
    command: &str,
    more: &[String],
    card: &Card,
    plates: &[String],
    checks: &[String],
) -> Vec<String> {
    let mut a: Vec<String> = [command, "--network", "signet"].map(String::from).into();
    a.extend_from_slice(more);
    a.extend_from_slice(&card.card);
    a.push("--keys".into());
    a.extend_from_slice(plates);
    for c in checks {
        a.extend(["--seat-check".to_owned(), c.clone()]);
    }
    a
}

fn tip(height: u64, time: u64) -> Vec<String> {
    vec![
        "--height".into(),
        height.to_string(),
        "--time".into(),
        time.to_string(),
    ]
}

/// `mr address`; where `mr` will not give so late an epoch at this tip, again at a tip two years
/// on (an address does not depend on the tip).
fn mr_address(more: &[String], card: &Card, plates: &[String], checks: &[String]) -> String {
    let at = |tip: Vec<String>| {
        let more = [more, &tip].concat();
        mr(&mr_args("address", &more, card, plates, checks))
    };
    let mut said = at(tip(TIP_HEIGHT, TIP_TIME));
    if said.err.contains("beyond the heir's default scan") {
        let mut later = tip(TIP_HEIGHT + 105_120, TIP_TIME + 63_072_000);
        later.push("--accept-tip".into());
        said = at(later);
    }
    assert_eq!(said.code, Some(0), "mr address {more:?}: {}", said.err);
    said.out
}

/// The descriptors in the calls that `mr export` prints.
fn mr_descriptors(export: &str) -> BTreeSet<String> {
    export
        .split("\"desc\": \"")
        .skip(1)
        .map(|s| s.split_once('"').unwrap().0.to_owned())
        .collect()
}

// ---- the page ------------------------------------------------------------------------------

/// Restore's page after Check.
struct Page {
    m: RestoreModel,
    node: Node,
    sc: ScriptedCore,
}

impl Page {
    fn check(card: &Card, plates: &[String], checks: &[String]) -> Page {
        let (mut node, sc) = connected();
        let plates: Vec<&str> = plates.iter().map(String::as_str).collect();
        let checks: Vec<&str> = checks.iter().map(String::as_str).collect();
        let mut m = model(&card.card.join("\n"), &plates, &checks);
        check_at(&mut m, &mut node, &sc, &RealApi, TIP_HEIGHT);
        Page { m, node, sc }
    }

    /// What the page shows mr printed on Check's verify, line by line.
    fn print(&self) -> Vec<String> {
        let panels = self.m.step5(&self.node).panels;
        let lines = panels[0].shown.panel().lines();
        lines.iter().map(|l| l.text.clone()).collect()
    }

    fn offers_the_watch(&self) -> bool {
        self.m.step5(&self.node).state.watchable() || self.m.watch_gate(&self.node).enabled
    }

    /// "Watch this Refugium" on a new wallet: the descriptors the page gave Core, each with
    /// what the page holds of it.
    fn watched(&mut self) -> Vec<WatchDescriptor> {
        let set_id = self.m.step5(&self.node).set_id.unwrap();
        let wallet = format!("watch-{}", &set_id[..8]);
        let sc = &self.sc;
        sc.reply(Method::ListWallets, json!([wallet]));
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        sc.reply(
            Method::ListDescriptors,
            json!({ "wallet_name": wallet, "descriptors": [] }),
        );
        start_block(sc);
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        sc.reply(Method::ImportDescriptors, import_ok(1));
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        observe_empty(sc);
        let before = sc.events().len();
        watch(&mut self.m, &mut self.node, &self.sc);
        let state = self.m.step6(&self.node, Duration::ZERO).state;
        assert_eq!(state, Step6State::Watching);
        let kept = self.m.kept(&self.node).unwrap();
        let given: Vec<String> = (self.sc.events().into_iter().skip(before))
            .filter_map(|e| match e {
                Event::Call {
                    method: Method::ImportDescriptors,
                    params,
                    ..
                } => Some(params),
                _ => None,
            })
            .flat_map(|p| p[0].as_array().unwrap().clone())
            .map(|o: Value| o["desc"].as_str().unwrap().to_owned())
            .collect();
        given
            .iter()
            .map(|d| {
                let of = kept.descriptors.iter().find(|k| k.descriptor == *d);
                of.unwrap_or_else(|| panic!("given to Core, not kept: {d}"))
                    .clone()
            })
            .collect()
    }
}

// ---- the comparison ------------------------------------------------------------------------

fn address_of(descriptor: &str, index: u32) -> String {
    Descriptor::<DescriptorPublicKey>::from_str(descriptor)
        .unwrap()
        .derive_at_index(index)
        .unwrap()
        .address(bitcoin::Network::Signet)
        .unwrap()
        .to_string()
}

/// (shape, epoch, slot) of a label "member (e, s) …" (of several shapes, "member (k:e, s) …" or
/// "… shape k …").
fn member_of(label: &str, shapes: usize) -> (Option<String>, String, String) {
    let inner = label.split_once("member (").unwrap().1;
    let (e, s) = inner.split_once(')').unwrap().0.split_once(", ").unwrap();
    let (mut shape, e) = match e.split_once(':') {
        Some((k, e)) => (Some(k.to_owned()), e),
        None => (None, e),
    };
    if shape.is_none() {
        shape = label
            .split_once("shape ")
            .map(|(_, x)| x.chars().take_while(char::is_ascii_digit).collect());
    }
    assert!(shapes == 1 || shape.is_some(), "no shape in {label:?}");
    (shape, e.to_owned(), s.to_owned())
}

/// The first two addresses of each member and chain of `watched`, by `mr address`.
fn compare_addresses(
    watched: &[WatchDescriptor],
    shapes: usize,
    card: &Card,
    plates: &[String],
    seen: &Seen,
) {
    let mut label = "";
    let mut chains: BTreeMap<(Option<String>, String, String), BTreeSet<bool>> = BTreeMap::new();
    for w in watched.iter().filter(|w| !w.discovery) {
        // A member's change descriptor carries no label of its own.
        if !w.label.is_empty() {
            label = &w.label;
        }
        let (shape, e, s) = member_of(label, shapes);
        let at = (shape.clone(), e.clone(), s.clone());
        chains.entry(at).or_default().insert(w.change);
        for index in [0u32, 1] {
            let ours = address_of(&w.descriptor, index);
            let mut more: Vec<String> =
                ["--epoch", &e, "--slot", &s, "--index", &index.to_string()]
                    .map(String::from)
                    .into();
            if let Some(k) = &shape {
                more.extend(["--shape".to_owned(), k.clone()]);
            }
            if w.change {
                more.push("--change".into());
            }
            let said = mr_address(&more, card, plates, &card.checks);
            assert!(
                said.split_whitespace().any(|a| a == ours),
                "{} address {index} of shape {shape:?} member ({e}, {s}): the page's descriptor \
                 gives {ours}, mr says {said}",
                if w.change { "change" } else { "receive" },
            );
            let counter = if w.change {
                &seen.change
            } else {
                &seen.receive
            };
            counter.fetch_add(1, Ordering::Relaxed);
        }
    }
    assert!(!chains.is_empty());
    for (member, of) in &chains {
        assert_eq!(of.len(), 2, "member {member:?} lacks receive or change");
    }
    let found: BTreeSet<_> = chains.keys().map(|(k, _, _)| k).collect();
    assert_eq!(found.len(), shapes, "shapes of the descriptors: {found:?}");
}

/// What was compared.
#[derive(Default)]
struct Seen {
    refuges: [AtomicU64; 3],
    restores: AtomicU64,
    receive: AtomicU64,
    change: AtomicU64,
    refused: AtomicU64,
}

/// Prints the input of the case when a check of it fails.
struct Input(String);

impl Input {
    fn add(&mut self, what: &str, lines: &[String]) {
        self.0 += &format!("\n{what}:\n{}", lines.join("\n"));
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!("{}", self.0);
        }
    }
}

fn compare(seed: u64, case: u64, seen: &Seen) {
    let mut r = Rng(seed ^ case.wrapping_mul(0x2545_f491_4f6c_dd1d));
    let mut input = Input(format!(
        "FAILED INPUT: RW_AS_MR_SEED={seed}, case {case} (any RW_AS_MR_CASES above {case})"
    ));
    let mut refused_draws = 0;
    let (x, card) = loop {
        let x = draw(1 + case % 3, &mut r);
        match stack(|| make(&x)) {
            Ok(card) => break (x, card),
            Err(e) => {
                refused_draws += 1;
                assert!(
                    refused_draws < 20,
                    "Create refused 20 draws: {e}\n{}",
                    x.shapes()
                );
            }
        }
    };
    let shapes = x.templates.len();
    seen.refuges[shapes - 1].fetch_add(1, Ordering::Relaxed);
    input.add("shapes", &[x.shapes()]);
    input.add(
        "keys (public test keys)",
        &x.keys.iter().map(Key::record).collect::<Vec<_>>(),
    );
    input.add("card", &card.card);
    input.add("seat checks", &card.checks);

    let decoded = mr_ok(
        &[
            ["decode", "--network", "signet"]
                .map(String::from)
                .as_slice(),
            &card.card,
        ]
        .concat(),
    );
    let set_id = (decoded.lines())
        .find_map(|l| l.trim().strip_prefix("set id: "))
        .unwrap()
        .to_owned();
    let policy_ids: BTreeSet<&str> = (decoded.lines())
        .map(str::trim)
        .filter(|l| l.contains("policy id"))
        .collect();

    let mut first_watched: Option<Vec<WatchDescriptor>> = None;
    for form in ["all short", "all long", "mixed"] {
        let plates: Vec<String> = (card.plates.iter().enumerate())
            .map(|(i, p)| {
                let short = match form {
                    "all short" => true,
                    "all long" => false,
                    // The first two differ, the rest by chance.
                    _ if i < 2 => (i == 0) == case.is_multiple_of(2),
                    _ => r.below(2) == 0,
                };
                replate(i, p, short)
            })
            .collect();
        input.add(&format!("plates, {form}"), &plates);

        let said = mr(&mr_args("verify", &[], &card, &plates, &card.checks));
        assert_eq!(said.code, Some(0), "{form}: mr verify: {}", said.err);
        let mut page = Page::check(&card, &plates, &card.checks);
        let step5 = page.m.step5(&page.node);
        assert!(
            page.offers_the_watch(),
            "{form}: no watch offered: {:?} {:?} {:?}",
            step5.state,
            step5.text,
            step5.lead
        );
        let print = page.print();
        assert_eq!(
            print,
            said.lines(),
            "{form}: the page's verify print (left) is not mr's (right)"
        );
        assert_eq!(step5.set_id.as_deref(), Some(set_id.as_str()), "{form}");
        let of_page: BTreeSet<&str> = (print.iter())
            .map(|l| l.trim())
            .filter(|l| l.contains("policy id"))
            .collect();
        assert!(!of_page.is_empty(), "{form}: no policy id on the page");
        assert!(
            of_page.is_subset(&policy_ids),
            "{form}: policy ids {of_page:?}, mr decode's {policy_ids:?}"
        );

        let watched = page.watched();
        match &first_watched {
            None => {
                let at = tip(TIP_HEIGHT, TIP_TIME);
                let export = mr_ok(&mr_args("export", &at, &card, &plates, &card.checks));
                let given: BTreeSet<String> =
                    watched.iter().map(|w| w.descriptor.clone()).collect();
                assert_eq!(
                    given,
                    mr_descriptors(&export),
                    "{form}: the descriptors the page gave Core (left) are not mr export's (right)"
                );
                first_watched = Some(watched);
            }
            Some(f) => assert_eq!(&watched, f, "{form}: other descriptors than all short"),
        }
        seen.restores.fetch_add(1, Ordering::Relaxed);
        if form == "mixed" {
            compare_addresses(
                first_watched.as_ref().unwrap(),
                shapes,
                &card,
                &plates,
                seen,
            );
        }
    }

    let seat = usize::try_from(r.below(x.keys.len() as u64)).unwrap();
    for (what, wrong) in wrong_plates(&x, seat, &card.plates[seat]) {
        let mut plates = card.plates.clone();
        plates[seat] = wrong;
        for checks in [card.checks.as_slice(), &[]] {
            let with = if checks.is_empty() { "without" } else { "with" };
            input.add(
                &format!("plates, seat {seat} {what}, {with} seat checks"),
                &plates,
            );
            let said = mr(&mr_args("verify", &[], &card, &plates, checks));
            let page = Page::check(&card, &plates, checks);
            assert_ne!(
                said.code,
                Some(0),
                "mr accepts seat {seat} {what}, {with} seat checks: {}",
                said.out
            );
            assert!(
                !page.offers_the_watch(),
                "the page accepts seat {seat} {what}, {with} seat checks, which mr refuses: {}",
                said.err
            );
            assert_eq!(
                page.print(),
                said.lines(),
                "seat {seat} {what}, {with} seat checks: the page's refusal (left) is not mr's (right)"
            );
            seen.refused.fetch_add(1, Ordering::Relaxed);
        }
    }
}

fn number(name: &str, default: u64) -> u64 {
    std::env::var(name).map_or(default, |v| v.parse().unwrap())
}

#[test]
fn random_refugiums_restore_as_mr() {
    let seed = number("RW_AS_MR_SEED", DEFAULT_SEED);
    let cases = number("RW_AS_MR_CASES", DEFAULT_CASES);
    // A missing program fails here, once.
    mr_ok(&["--version".to_owned()]);
    let (next, seen) = (AtomicU64::new(0), Seen::default());
    std::thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                loop {
                    let case = next.fetch_add(1, Ordering::SeqCst);
                    if case >= cases {
                        break;
                    }
                    compare(seed, case, &seen);
                }
            });
        }
    });
    let of = |c: &AtomicU64| c.load(Ordering::SeqCst);
    println!(
        "seed {seed}, cases {cases}: {} of one refuge, {} of two, {} of three; {} restores, \
         {} receive and {} change addresses, {} wrong plates refused",
        of(&seen.refuges[0]),
        of(&seen.refuges[1]),
        of(&seen.refuges[2]),
        of(&seen.restores),
        of(&seen.receive),
        of(&seen.change),
        of(&seen.refused),
    );
}

/// The picker, the actual Receive read, an independently parsed exported
/// descriptor and the released command must agree for the SAME choice.
/// Public signet fixtures only. The scripted Core reply is also checked
/// against the actual deriveaddresses argument so a crossed request fails.
#[test]
fn rc_random_selected_wallet() {
    use balance_support::{AT, REAL, balances, calls_with, receive_read_wallet};
    use refugium_view::{
        balance::{BalanceModel, ReceiveStart, choice::needs_tick},
        wallet::{PickerRowKind, ReceiveEntry},
    };
    use watch_support::{CLOCK, tip_reply};
    const SEED: u64 = 20270101;
    const CASES: usize = 48;
    let mut rng = Rng(SEED);
    let mut chosen = BTreeSet::new();
    let mut results = 0;
    for case in 0..CASES {
        let (x, card) = (0..100)
            .find_map(|_| {
                let draw = draw(1 + rng.below(3), &mut rng);
                stack(|| make(&draw)).ok().map(|card| (draw, card))
            })
            .expect("no usable public fixture");
        let mut page = Page::check(&card, &card.plates, &card.checks);
        let watched = page.watched();
        let Page { sc, m, mut node } = page;
        let mut b = BalanceModel::new();
        let height = TIP_HEIGHT + 8 * 52560;
        let time = TIP_TIME + 8 * 31536000;
        sc.clear();
        sc.reply(Method::GetBlockchainInfo, tip_reply(height, time));
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        sc.reply_text(Method::ListUnspent, "[]");
        sc.reply_text(Method::GetBalances, &balances("0.00000000", "0.00000000"));
        stack(|| b.read(&m, &mut node, &mut sc.clone(), &CLOCK, AT, &REAL)).unwrap();
        let names = m.kept(&node).unwrap().refuges;
        let all: Vec<_> = (0..names.len()).collect();
        let options = match b.receive_entry(&m, &node, &all) {
            ReceiveEntry::Off(line) => panic!("seed {SEED} case {case}: {line}"),
            ReceiveEntry::Open { k, e, refuge } => vec![(k, e, refuge)],
            ReceiveEntry::Pick(p) => p
                .rows
                .into_iter()
                .filter(|r| matches!(r.kind, PickerRowKind::Suggested | PickerRowKind::Other))
                .map(|r| {
                    assert!(r.enabled);
                    let title = refugium_view::dashboard::format::epoch_title(r.e);
                    assert_eq!(
                        r.heading,
                        if names[r.k].is_empty() {
                            title
                        } else {
                            format!("{}, {title}", names[r.k])
                        }
                    );
                    (r.k, r.e, r.refuge)
                })
                .collect(),
        };
        assert!(!options.is_empty(), "seed {SEED} case {case}");
        let (k, e, name) = &options[rng.below(options.len() as u64) as usize];
        let (k, e) = (*k, *e);
        assert_eq!(name, &names[k]);
        let desc = watched
            .iter()
            .find(|w| {
                if w.change || w.discovery {
                    return false;
                }
                let (shape, epoch, slot) = member_of(&w.label, x.templates.len());
                shape.as_deref().unwrap_or("0") == k.to_string()
                    && epoch == e.to_string()
                    && slot == "0"
            })
            .expect("selected member absent from export");
        let expected = address_of(&desc.descriptor, 0);
        let mut args = tip(height, time);
        args.extend([
            "--epoch".into(),
            e.to_string(),
            "--slot".into(),
            "0".into(),
            "--index".into(),
            "0".into(),
            "--min-lead".into(),
            "180".into(),
            "--accept-tip".into(),
        ]);
        if k != 0 {
            args.extend(["--shape".into(), k.to_string()]);
        }
        let v = b.epoch_values(&m, &node).unwrap();
        let kind = refugium_view::balance::choice::receive_kind(e, &v.d[k], &v.o[k]).unwrap();
        if needs_tick(kind) {
            b.set_receive_ack(Some((k, e, kind)));
            args.push("--accept-deadline".into());
        }
        let said = mr(&mr_args(
            "address",
            &args,
            &card,
            &card.plates,
            &card.checks,
        ));
        assert_eq!(
            said.code,
            Some(0),
            "seed {SEED} case {case}, ({k},{e}): {}",
            said.err
        );
        assert!(said.out.split_whitespace().any(|a| a == expected));
        let before = sc.events().len();
        sc.reply(Method::GetBlockchainInfo, tip_reply(height, time));
        sc.reply(Method::DeriveAddresses, json!([expected]));
        sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
        receive_read_wallet(
            &mut b,
            &m,
            &mut node,
            &sc,
            &REAL,
            (k, e),
            ReceiveStart::ShowNext,
        )
        .unwrap();
        let shown = b.receive(&m, &node, Duration::ZERO);
        assert_eq!(shown.wallet, Some((k, e)));
        assert_eq!(
            shown.address.as_ref(),
            Some(&expected),
            "seed {SEED} case {case} ({k},{e}): {:?}",
            shown.lines
        );
        let calls = calls_with(&sc, before);
        let derive = calls
            .iter()
            .find(|(_, method, _)| *method == Method::DeriveAddresses)
            .unwrap();
        assert_eq!(derive.2[0], desc.descriptor);
        assert_eq!(derive.2[1], json!([0, 0]));
        chosen.insert((k, e));
        results += 1;
    }
    eprintln!("rc_random_selected_wallet seed={SEED} cases={results} choices={chosen:?}");
    assert!(chosen.iter().any(|(k, _)| *k > 0));
    assert!(chosen.iter().any(|(_, e)| *e > 0));
}
