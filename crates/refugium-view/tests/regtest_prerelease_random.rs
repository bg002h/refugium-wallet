//! Pre-release review, half A: random Refugiums, worked out again here from the rules alone.
//!
//! The expected values come from this file's own arithmetic and from Bitcoin Core's
//! `deriveaddresses`, never from mr or from the wallet:
//! - member (e, s) of refuge k uses the chains `c` and `c + 1` with `c = 2 * (S_total * e + base_k + s)`;
//!   every `after()` moves by `e` deltas of its kind, every `older()` stays (mr1 spec, section 5);
//! - an `after(H)` is final in block H + 1, so it is open at the tip H (BIP 65, nLockTime);
//!   an `after(T)` once the median time past is above T (BIP 113);
//! - an `older(n)` is open in block `h + n` of a coin confirmed in block h (BIP 68), and with bit 22
//!   once `n * 512` seconds have passed.
//!
//! Needs Bitcoin Core 31.1 for `deriveaddresses`, so `#[ignore]`d like the other regtest rows.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod regtest_support;
mod watch_support;

use std::str::FromStr;

use mr_codec::api::{
    self, AddressRequest, CreateRequest, ExportRequest, GuardRequest, KeyRequest, Network,
    PlateUse, ScriptedIo, SeatCheckRequest, TipRequest,
};
use refugium_node::node::Tip;
use refugium_view::balance::{AddressApi, FirstEpoch, RealAddressApi, epoch_calls, title};
use refugium_view::dashboard::grid::{Grid, GridCoin, GridRead, GridWallet, date_unix};
use refugium_view::wallet::{Coin, Floor, Lock, WalletInput, read_label, wallet_screen};
use regtest_support::{Regtest, cards};

const HEIGHT_DELTA: u64 = 52_560;
const TIME_DELTA: u64 = 31_536_000;
const DAY: u64 = 86_400;
/// The slots `create` keeps free for later refuges (mr1 spec, "room"); they count in `S_total`.
const ROOM: u64 = 16;
/// A signet tip the linked codec takes without a question, and its time.
const TIP: (u64, u64) = (330_000, 1_794_157_060);

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn pick(&mut self, from: u64, to: u64) -> u64 {
        from + self.below(to - from)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum L {
    /// `after(H)`.
    Height(u64),
    /// `after(T)`, midnight UTC.
    Date(u64),
    /// `older(n)` in blocks.
    Blocks(u64),
    /// `older(4194304 + n)`: `n` units of 512 seconds.
    Units(u64),
}

#[derive(Clone, Debug)]
struct SpendPath {
    keys: Vec<usize>,
    need: usize,
    locks: Vec<L>,
}

#[derive(Clone, Debug)]
struct Refuge {
    paths: Vec<SpendPath>,
    sorted: bool,
}

impl L {
    fn at(self, e: u64) -> L {
        match self {
            L::Height(h) => L::Height(h + e * HEIGHT_DELTA),
            L::Date(t) => L::Date(t + e * TIME_DELTA),
            other => other,
        }
    }
    fn text(self) -> String {
        match self {
            L::Height(v) | L::Date(v) => format!("after({v})"),
            L::Blocks(n) => format!("older({n})"),
            L::Units(n) => format!("older({})", 4_194_304 + n),
        }
    }
}

impl SpendPath {
    fn text(&self, e: u64, key: &dyn Fn(usize) -> String) -> String {
        let keys: Vec<String> = self.keys.iter().map(|&j| key(j)).collect();
        let locks: Vec<String> = self.locks.iter().map(|l| l.at(e).text()).collect();
        let lock = match locks.as_slice() {
            [] => {
                return if let [k] = keys.as_slice() {
                    format!("pk({k})")
                } else {
                    format!("multi({},{})", self.need, keys.join(","))
                };
            }
            [a] => a.clone(),
            [a, b] => format!("and_v(v:{a},{b})"),
            _ => unreachable!(),
        };
        if let [k] = keys.as_slice() {
            format!("and_v(v:pkh({k}),{lock})")
        } else {
            format!("and_v(v:multi({},{}),{lock})", self.need, keys.join(","))
        }
    }
}

impl Refuge {
    fn text(&self, e: u64, key: &dyn Fn(usize) -> String) -> String {
        if self.sorted {
            let p = &self.paths[0];
            let keys: Vec<String> = p.keys.iter().map(|&j| key(j)).collect();
            return format!("wsh(sortedmulti({},{}))", p.need, keys.join(","));
        }
        let mut parts = self.paths.iter().rev().map(|p| p.text(e, key));
        let mut t = parts.next().unwrap();
        for p in parts {
            t = format!("or_i({p},{t})");
        }
        format!("wsh({t})")
    }
    fn locks(&self) -> impl Iterator<Item = L> + '_ {
        self.paths.iter().flat_map(|p| p.locks.iter().copied())
    }
    fn has_axis(&self) -> bool {
        self.locks().any(|l| matches!(l, L::Height(_) | L::Date(_)))
    }
    /// The first epoch none of whose dates is nearer than the lead: heights `lead_blocks` above the
    /// tip, dates `lead_seconds` above the median time.
    fn first_epoch(&self, tip: (u64, u64), lead_blocks: u64, lead_seconds: u64) -> u64 {
        if !self.has_axis() {
            return 0;
        }
        (0..)
            .find(|&e| {
                self.locks().all(|l| match l.at(e) {
                    L::Height(h) => h >= tip.0 + lead_blocks,
                    L::Date(t) => t >= tip.1 + lead_seconds,
                    _ => true,
                })
            })
            .unwrap()
    }
    /// The height a coin opens at to a path with a lock, at the earliest; `None` while no path has a
    /// known height.
    fn opens(&self, e: u64, coin: Option<(u64, u64)>, tip: (u64, u64)) -> Option<u64> {
        self.paths
            .iter()
            .filter(|p| !p.locks.is_empty())
            .filter_map(|p| {
                let mut at = 0;
                for l in &p.locks {
                    let f = match l.at(e) {
                        L::Height(h) => h,
                        L::Blocks(n) => coin?.0 + n,
                        L::Units(n) => {
                            let end = coin?.1 + n * 512;
                            tip.0 + end.saturating_sub(tip.1).div_ceil(600)
                        }
                        // A date behind the tip holds nothing back; the block it was reached in is
                        // not known, so a path of nothing but that date is placed at the tip.
                        L::Date(t) if t < tip.1 => 0,
                        L::Date(_) => return None,
                    };
                    at = at.max(f);
                }
                Some(if at == 0 { tip.0 } else { at })
            })
            .min()
    }
}

/// A refuge with keys from `first` on; how many keys it took.
fn refuge(rng: &mut Rng, first: usize) -> (Refuge, usize) {
    let mut at = first;
    let mut take = |n: usize| -> Vec<usize> {
        let v = (at..at + n).collect();
        at += n;
        v
    };
    if rng.below(6) == 0 {
        let r = Refuge {
            paths: vec![SpendPath {
                keys: take(3),
                need: 2,
                locks: vec![],
            }],
            sorted: true,
        };
        return (r, 3);
    }
    let owner = if rng.below(2) == 0 {
        SpendPath {
            keys: take(1),
            need: 1,
            locks: vec![],
        }
    } else {
        SpendPath {
            keys: take(3),
            need: 2,
            locks: vec![],
        }
    };
    let mut paths = vec![owner];
    for _ in 0..1 + rng.below(3) {
        let height = L::Height(rng.pick(TIP.0 + 60_000, TIP.0 + 200_000));
        let date = L::Date((TIP.1 / DAY + rng.pick(400, 1_500)) * DAY);
        let blocks = L::Blocks(rng.pick(26_000, 65_536));
        let units = L::Units(rng.pick(31_000, 65_536));
        let locks = match rng.below(7) {
            0 | 1 => vec![height],
            2 => vec![blocks],
            3 => vec![units],
            4 => vec![date],
            5 => vec![height, blocks],
            _ => vec![date, blocks],
        };
        let keys = take(if rng.below(4) == 0 { 2 } else { 1 });
        paths.push(SpendPath {
            need: keys.len(),
            keys,
            locks,
        });
    }
    let r = Refuge {
        paths,
        sorted: false,
    };
    (r, at - first)
}

/// A made Refugium: its card, its seats' plates and the seat checks of its kit notes.
struct Made {
    card: Vec<String>,
    keys: Vec<String>,
    checks: Vec<mr_codec::seatcheck::SeatCheckArg>,
}

/// The card of `refuges`, or mr's refusal.
fn mint(refuges: &[Refuge], seats: usize, name: &str) -> Result<Made, String> {
    let mut blocks = vec![];
    for (k, r) in refuges.iter().enumerate() {
        let mut b = vec![
            format!("template {}", r.text(0, &|j| format!("@{j}"))),
            "slots none".to_owned(),
        ];
        if r.locks().any(|l| matches!(l, L::Height(_))) {
            b.push(format!("delta-blocks {HEIGHT_DELTA}"));
        }
        if r.locks().any(|l| matches!(l, L::Date(_))) {
            b.push(format!("delta-seconds {TIME_DELTA}"));
        }
        b.push(format!("name Refuge {k}"));
        blocks.push(b.join("\n"));
    }
    let file = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("pr-random-{}-{name}.txt", std::process::id()));
    std::fs::write(&file, format!("{}\n", blocks.join("\n\n"))).unwrap();
    let letters: Vec<String> = (0..seats)
        .map(|i| char::from(b'B' + u8::try_from(i).unwrap()).to_string())
        .collect();
    let records: Vec<String> = (0..seats).map(cards::record).collect();
    let mut a = CreateRequest::default();
    a.shapes = Some(file.clone());
    a.preset = Some("none".into());
    a.height = u32::try_from(TIP.0).ok();
    a.time = u32::try_from(TIP.1).ok();
    a.accept_tip = true;
    a.accept_deadline = true;
    a.keys = KeyRequest {
        keys: records.clone(),
        ..Default::default()
    };
    a.role = vec![format!("creator=creator:{}", letters.join(","))];
    a.seat_map = Some(letters.join(","));
    a.no_other_cards_on_these_paths = true;
    let mut io = ScriptedIo::new("");
    let o = api::create(a, Network::Signet, &mut io);
    let err = o.stderr().as_str().to_owned();
    std::fs::remove_file(&file).unwrap();
    match o.result {
        Ok((0, Some(c))) => {
            let keys =
                api::record_plates(c.strings.clone(), records, Network::Signet, PlateUse::Cut)
                    .unwrap_or_else(|_| panic!("the plates"));
            let mut set = [0u8; 8];
            for (i, b) in set.iter_mut().enumerate() {
                *b = u8::from_str_radix(&c.set_id[2 * i..2 * i + 2], 16).unwrap();
            }
            let path = |j| bitcoin::bip32::DerivationPath::from_str(&format!("m/270028'/1'/{j}'"));
            let xpubs: Vec<_> = (0..seats)
                .map(|j| {
                    cards::seed(j)
                        .xpub_at(&path(j).unwrap(), Network::Signet)
                        .ok()
                })
                .collect();
            let checks = mr_codec::render::seat_checks_of(&set, &xpubs)
                .unwrap()
                .iter()
                .enumerate()
                .map(|(j, x)| mr_codec::seatcheck::parse(&format!("@{j}={x}")).unwrap())
                .collect();
            Ok(Made {
                card: c.strings,
                keys,
                checks,
            })
        }
        // This draw does not grant the set-end override. No other mint
        // failure is an expected rejection, even if the majority succeed.
        Err(f)
            if f.code == 8
                && f.message
                    .lines()
                    .filter(|l| l.starts_with("override: "))
                    .eq(["override: --accept-set-end"]) =>
        {
            Err(err)
        }
        other => panic!("create: {:?}\n{err}", other.map(|(c, m)| (c, m.is_some()))),
    }
}

/// The address's program, whatever its network's prefix.
fn script(address: &str) -> String {
    bitcoin::Address::from_str(address)
        .unwrap()
        .assume_checked()
        .script_pubkey()
        .to_hex_string()
}

/// Core's address `index` of `descriptor`.
fn core_address(r: &Regtest, descriptor: &str, index: u64) -> String {
    let info: serde_json::Value =
        serde_json::from_str(&r.cli(&["getdescriptorinfo", descriptor])).unwrap();
    let with = format!("{descriptor}#{}", info["checksum"].as_str().unwrap());
    let out: Vec<String> =
        serde_json::from_str(&r.cli(&["deriveaddresses", &with, &format!("[{index},{index}]")]))
            .unwrap();
    script(&out[0])
}

fn ymd(t: u64) -> String {
    chrono::DateTime::from_timestamp(i64::try_from(t).unwrap(), 0)
        .unwrap()
        .format("%Y-%m-%d")
        .to_string()
}

/// Every path's locks as the wallet reads them out of mr's label, sorted.
fn read_locks(label: &str) -> Vec<Vec<String>> {
    let mut all: Vec<Vec<String>> = read_label(label)
        .unwrap_or_else(|| panic!("not read: {label}"))
        .parts
        .iter()
        .map(|p| {
            let mut v: Vec<String> = p
                .locks
                .iter()
                .filter(|l| **l != Lock::AnyTime)
                .map(|l| match l {
                    Lock::Wait { n, seconds: false } => format!("blocks {n}"),
                    Lock::Wait { n, seconds: true } => format!("seconds {n}"),
                    Lock::FromHeight(h) => format!("height {h}"),
                    Lock::FromDate(d) => format!("date {d}"),
                    other => format!("{other:?}"),
                })
                .collect();
            v.sort();
            v
        })
        .collect();
    all.sort();
    all
}

fn my_locks(r: &Refuge, e: u64) -> Vec<Vec<String>> {
    let mut all: Vec<Vec<String>> = r
        .paths
        .iter()
        .map(|p| {
            let mut v: Vec<String> = p
                .locks
                .iter()
                .map(|l| match l.at(e) {
                    L::Height(h) => format!("height {h}"),
                    L::Date(t) => format!("date {}", ymd(t)),
                    L::Blocks(n) => format!("blocks {n}"),
                    L::Units(n) => format!("seconds {}", n * 512),
                })
                .collect();
            v.sort();
            v
        })
        .collect();
    all.sort();
    all
}

fn tip_of(t: (u64, u64)) -> Tip {
    Tip {
        blocks: t.0,
        mediantime: t.1,
    }
}

/// One random Refugium; `None` when mr would not make it.
#[allow(clippy::too_many_lines)]
fn one(r: &Regtest, seed: u64, wrong: &mut Vec<String>) -> Option<usize> {
    let mut rng = Rng(seed);
    let mut refuges = vec![];
    let mut seats = 0;
    for _ in 0..1 + rng.below(3) {
        let (x, n) = refuge(&mut rng, seats);
        if seats + n > 14 {
            break;
        }
        refuges.push(x);
        seats += n;
    }
    let Made { card, keys, checks } = match mint(&refuges, seats, &seed.to_string()) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("seed {seed}: not made: {}", e.lines().last().unwrap_or(""));
            return None;
        }
    };
    let mut checked = 0;
    let mut miss = |what: String| wrong.push(format!("seed {seed}: {what}"));

    // d(k) and o(k), at the Mint's tip, at random tips and on both sides of every first deadline.
    let mut tips = vec![TIP];
    for _ in 0..3 {
        let h = rng.below(400_000);
        tips.push((TIP.0 + h, TIP.1 + h * 600 + rng.below(9_000)));
    }
    for x in &refuges {
        for l in x.locks() {
            match l {
                L::Height(h) => {
                    for at in [h - 25_921, h - 25_920, h - 25_919, h - 1, h, h + 1] {
                        tips.push((at, TIP.1 + (at - TIP.0) * 600));
                    }
                }
                L::Date(t) => {
                    for at in [
                        t - 180 * DAY - 1,
                        t - 180 * DAY,
                        t - 180 * DAY + 1,
                        t,
                        t + 1,
                    ] {
                        tips.push((TIP.0 + (at - TIP.1) / 600, at));
                    }
                }
                _ => {}
            }
        }
    }
    for &t in &tips {
        let v = epoch_calls(
            &card,
            refuges.len(),
            Network::Signet,
            tip_of(t),
            &RealAddressApi,
        );
        for (k, x) in refuges.iter().enumerate() {
            let (d, o) = (x.first_epoch(t, 25_920, 180 * DAY), x.first_epoch(t, 1, 0));
            if v.d[k] != FirstEpoch::Epoch(d) || v.o[k] != FirstEpoch::Epoch(o) {
                miss(format!(
                    "tip {t:?} refuge {k}: d {:?}, mine {d}; o {:?}, mine {o}",
                    v.d[k], v.o[k]
                ));
            }
            checked += 1;
        }
    }

    // The export at a random tip: every member's chain, locks and addresses.
    let t = tips[usize::try_from(rng.below(4)).unwrap()];
    let mut io = ScriptedIo::new("");
    let req = ExportRequest {
        card: card.clone(),
        keys: KeyRequest {
            keys: keys.clone(),
            ..KeyRequest::default()
        },
        height: u32::try_from(t.0).ok(),
        time: u32::try_from(t.1).ok(),
        ..ExportRequest::default()
    };
    let out = api::export(req, Network::Signet, &mut io);
    let err = out.stderr().as_str().to_owned();
    let Ok((_, descriptors)) = out.result else {
        miss(format!("export refused: {err}"));
        return Some(checked);
    };
    let total = refuges.len() as u64 + ROOM;
    let mine = |x: &Refuge, e: u64, chain: u64| {
        x.text(e, &|j| {
            let record = cards::record(j);
            format!("{}/{chain}/*", record.split_once('=').unwrap().1)
        })
    };
    let mut epochs = vec![vec![]; refuges.len()];
    let mut wallets: Vec<GridWallet> = vec![];
    for pair in descriptors.chunks(2) {
        let label = pair[0].label.clone();
        let (e, s) = title::member_of(&label).unwrap();
        let k: usize = label
            .rsplit("; shape ")
            .next()
            .and_then(|x| x.split(' ').next())
            .and_then(|x| x.parse().ok())
            .unwrap();
        let x = &refuges[k];
        epochs[k].push(e);
        let c = 2 * (total * e + k as u64);
        assert_eq!(s, 0, "no variants here");
        if read_locks(&label) != my_locks(x, e) {
            miss(format!(
                "({k}, {e}): label {label}, mine {:?}",
                my_locks(x, e)
            ));
        }
        for (d, chain) in [(&pair[0], c), (&pair[1], c + 1)] {
            if !d.descriptor.contains(&format!("/{chain}/*")) || d.change != (chain % 2 == 1) {
                miss(format!("({k}, {e}): chain {chain} not in {}", d.descriptor));
            }
        }
        if e < 2 || rng.below(6) == 0 {
            for (d, chain) in [(&pair[0], c), (&pair[1], c + 1)] {
                let i = rng.below(1_000);
                let theirs = mr_codec::export::addresses(&d.descriptor, [i, i], Network::Signet)
                    .unwrap()[0]
                    .clone();
                let core = core_address(r, &mine(x, e, chain), i);
                if script(&theirs) != core {
                    miss(format!(
                        "({k}, {e}) chain {chain} index {i}: {theirs} is not {core}"
                    ));
                }
                checked += 1;
            }
        }
        // Coins of this wallet, at random heights up to the tip.
        let coins = (0..rng.below(4))
            .map(|v| {
                let confirmations = rng.below(90_000).min(t.0 - 200_000);
                GridCoin {
                    before: None,
                    sats: 10_000 + v,
                    confirmations,
                    txid: format!("{:064x}", rng.next()),
                    vout: 0,
                    time: (confirmations > 0).then(|| t.1 - (confirmations - 1) * 600),
                }
            })
            .collect();
        wallets.push(GridWallet {
            descriptor: String::new(),
            k,
            e,
            s,
            label,
            coins,
        });
    }

    // What Receive hands out: the address of refuge k in its first epoch with 180 days to go.
    for (k, x) in refuges.iter().enumerate() {
        let d = x.first_epoch(t, 25_920, 180 * DAY);
        let mut sorted = epochs[k].clone();
        sorted.sort_unstable();
        let whole = (0..sorted.len() as u64).collect::<Vec<_>>();
        if sorted != whole || !sorted.contains(&d) {
            miss(format!(
                "refuge {k}: the export lists {sorted:?}, Receive hands out {d}"
            ));
        }
        let i = u32::try_from(rng.below(1_000)).unwrap();
        let req = AddressRequest {
            card: card.clone(),
            epoch: d,
            slot: 0,
            shape: (k > 0).then_some(k),
            guards: GuardRequest {
                min_lead: 180,
                ..GuardRequest::default()
            },
            index: i,
            keys: KeyRequest {
                keys: keys.clone(),
                ..KeyRequest::default()
            },
            seat_checks: SeatCheckRequest {
                seat_check: checks.clone(),
            },
            tip: TipRequest {
                height: u32::try_from(t.0).unwrap(),
                time: u32::try_from(t.1).unwrap(),
                accept_tip: false,
            },
            ..AddressRequest::default()
        };
        let mut io = ScriptedIo::new("");
        let got = RealAddressApi.address(req, Network::Signet, &mut io);
        let err = got.stderr().as_str().to_owned();
        let core = core_address(r, &mine(x, d, 2 * (total * d + k as u64)), u64::from(i));
        match got.result {
            Ok((_, Some(a))) if script(&a) == core => {}
            other => miss(format!(
                "refuge {k} epoch {d} index {i}: {:?} is not {core}; {err}",
                other.map(|x| x.1).ok()
            )),
        }
        checked += 1;
    }

    // The grid's first opening of every cell with coins.
    let epochs = epoch_calls(
        &card,
        refuges.len(),
        Network::Signet,
        tip_of(t),
        &RealAddressApi,
    );
    let read = GridRead {
        refuges: (0..refuges.len()).map(|k| format!("Refuge {k}")).collect(),
        wallets: wallets.clone(),
        epochs,
        set_id: String::new(),
        complete: true,
        roles_known: true,
    };
    let grid = Grid::build(&read);
    for w in &wallets {
        let cell = grid.cell(w.k, w.e).unwrap();
        let x = &refuges[w.k];
        let mine = w
            .coins
            .iter()
            .filter_map(|c| {
                let coin = c.time.map(|time| (t.0 - c.confirmations + 1, time));
                x.opens(w.e, coin, t)
            })
            .min();
        // Every date a text names: opened exactly when that date is behind the median time.
        let reading = cell.reading.as_ref().unwrap();
        let floor = match &reading.floor {
            Floor::Calendar(d) => Some(d.clone()),
            _ => None,
        };
        let behind = |d: &String| date_unix(d).unwrap() < i64::try_from(t.1).unwrap();
        let named = reading.calendar_date.clone().or_else(|| floor.clone());
        let past = |d: &Option<String>| d.as_ref().is_some_and(behind);
        if cell.calendar_reached != past(&named) || cell.floor_reached != past(&floor) {
            miss(format!(
                "cell ({}, {}) tip {t:?}: date {named:?} reached {}, floor {floor:?} reached {}",
                w.k, w.e, cell.calendar_reached, cell.floor_reached
            ));
        }
        // The wallet's page: a block a coin's row names is the block it opens at.
        let coins: Vec<Coin> = w
            .coins
            .iter()
            .map(|c| Coin {
                before: None,
                sats: c.sats,
                confirmations: c.confirmations,
                block_time: c.time,
                change: false,
                from_me: None,
            })
            .collect();
        let page = wallet_screen(&WalletInput {
            descriptor: "",
            refuge: "Refuge",
            e: w.e,
            label: &w.label,
            roles_known: true,
            coins: &coins,
            blocks: t.0,
            mediantime: t.1,
            kind: read.epochs.kind(w.k, w.e),
            d: &read.epochs.d[w.k],
            move_target: false,
            date_passed: read.epochs.date_passed(w.k, w.e),
        });
        let mut newest = w.coins.clone();
        newest.sort_by_key(|c| c.confirmations);
        for (row, c) in page.rows.iter().zip(&newest) {
            let block = row.split_once(" at block ").map(|(_, r)| {
                let digits = r.chars().take_while(|c| c.is_ascii_digit() || *c == ',');
                let digits: String = digits.filter(|c| *c != ',').collect();
                digits.parse::<u64>().unwrap()
            });
            let coin = c.time.map(|time| (t.0 - c.confirmations + 1, time));
            if block.is_some() && block != x.opens(w.e, coin, t) {
                miss(format!(
                    "page ({}, {}) tip {t:?}: {row}, mine {:?}, locks {:?}",
                    w.k,
                    w.e,
                    x.opens(w.e, coin, t),
                    my_locks(x, w.e)
                ));
            }
            checked += 1;
        }
        let theirs = cell.first.map(|f| f.f);
        let sum: u64 = w.coins.iter().map(|c| c.sats).sum();
        // A wallet of dates alone names its earliest date, not a block.
        let calendar = cell.calendar.as_ref().map(|c| c.date.clone());
        let days = x.locks().filter_map(|l| match l.at(w.e) {
            L::Date(d) => Some(d),
            _ => None,
        });
        let agrees = match calendar {
            Some(day) => theirs.is_none() && Some(day) == days.min().map(ymd),
            None => theirs == mine,
        };
        if !agrees || cell.amount != sum {
            miss(format!(
                "cell ({}, {}) tip {t:?}: opens {theirs:?}, mine {mine:?}; at_latest {:?}, calendar {:?}, coins {:?}, locks {:?}",
                w.k,
                w.e,
                cell.at_latest,
                cell.calendar,
                w.coins.iter().map(|c| c.confirmations).collect::<Vec<_>>(),
                my_locks(x, w.e),
            ));
        }
        checked += 1;
    }
    Some(checked)
}

/// Random Refugiums of one to three refuges: every member's chain, locks and addresses, the epoch
/// Receive hands out, the first unopened epoch and each cell's first opening.
#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_random_refugiums_worked_out_again() {
    let Some(r) = Regtest::start("pr-random") else {
        return;
    };
    let seeds: u64 = std::env::var("PR_SEEDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(24);
    cards::stack(move || {
        let (mut made, mut checked, mut wrong) = (0, 0, vec![]);
        for seed in 1..=seeds {
            if let Some(n) = one(&r, seed.wrapping_mul(0x9e37_79b9_7f4a_7c15), &mut wrong) {
                assert!(n > 0, "seed {seed} compared no values");
                made += 1;
                checked += n;
            }
        }
        eprintln!("{made} of {seeds} Refugiums made, {checked} values compared");
        for w in &wrong {
            eprintln!("WRONG {w}");
        }
        assert!(made * 2 > seeds, "only {made} of {seeds} made");
        assert!(wrong.is_empty(), "{} values differ", wrong.len());
    });
}

#[path = "regtest_support/several.rs"]
mod several;
