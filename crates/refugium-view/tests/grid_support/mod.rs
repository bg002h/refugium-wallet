//! The fake read of GR-23: three refuges (Family vault, Long horizon, Rainy-day refuge), tip
//! `blocks` 1,302,560, built from typed labels. A row's own H, o, d override the anchors.
#![allow(dead_code)]

use refugium_view::balance::FirstEpoch;
use refugium_view::dashboard::grid::{Grid, GridCoin, GridRead, GridWallet};
use refugium_view::epoch::EpochValues;

pub const TIP: u64 = 1_302_560;
/// 2030-01-01 00:00:00 UTC.
pub const MEDIANTIME: u64 = 1_893_456_000;
/// mr's lead of 180 days in blocks.
pub const LEAD: i64 = 25_920;
/// How many epochs each fake refuge has wallets for.
pub const EPOCHS: u64 = 10;

/// A label of `fixtures/grid/<name>.txt` (paths only).
pub fn paths_of(name: &str) -> String {
    let p = format!(
        "{}/tests/fixtures/grid/{name}.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("fixture {p}: {e}"))
        .trim()
        .to_owned()
}

/// A number with comma separators.
pub fn n(v: i64) -> String {
    let digits = v.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if v < 0 { format!("-{out}") } else { out }
}

/// A full receive label of member (e, s) of shape k with `paths`.
pub fn label(k: usize, e: u64, s: usize, paths: &str) -> String {
    format!(
        "member ({e}, {s}) [card 0011aabb]: chain 0, change chain 1; {paths}; shape {k} (id 0102030{k})"
    )
}

const EST: &str = "(estimated between 2034-11-27 and 2035-05-26)";

/// Paths of a date wallet with epoch date `h`.
pub fn date_paths(h: i64) -> String {
    format!("@0 any time; @1 from height {} {EST}", n(h))
}

/// What kind of refuge a fake refuge is.
#[derive(Clone, Copy, Debug)]
pub enum Kind {
    /// Epoch dates by `from height`.
    Date,
    /// A wait of N blocks with epoch dates.
    Wait(u64),
}

pub struct Fx {
    pub read: GridRead,
    pub tip: u64,
    /// H(0) and delta of each refuge, for the default labels, o and d.
    pub anchors: Vec<(i64, i64, Kind)>,
    /// How many epochs each refuge has wallets for.
    pub epochs: u64,
    next_tx: u32,
}

impl Fx {
    /// The three refuges of GR-23 at tip 1,302,560.
    pub fn new() -> Fx {
        Fx::at(TIP)
    }

    pub fn at(tip: u64) -> Fx {
        let t = tip as i64;
        let anchors = vec![
            (t - 20_000, 52_560, Kind::Date),
            (t - 40_000, 105_120, Kind::Date),
            (t + 10_000, 52_560, Kind::Wait(52_560)),
        ];
        let names = ["Family vault", "Long horizon", "Rainy-day refuge"];
        let mut fx = Fx {
            read: GridRead {
                refuges: names.iter().map(|s| (*s).to_owned()).collect(),
                wallets: vec![],
                epochs: EpochValues {
                    blocks: tip,
                    mediantime: MEDIANTIME,
                    d: vec![],
                    o: vec![],
                    limit: vec![],
                    time_axis: vec![],
                },
                set_id: "52f7710efc8c50c5".to_owned(),
                complete: true,
                roles_known: true,
            },
            tip,
            anchors,
            epochs: EPOCHS,
            next_tx: 0,
        };
        fx.rebuild();
        fx
    }

    /// The default label's paths of (k, e).
    pub fn default_paths(&self, k: usize, e: u64) -> String {
        let (h0, delta, kind) = self.anchors[k];
        let h = h0 + delta * e as i64;
        match kind {
            Kind::Date => format!("@0 any time; @1 from height {} {EST}", n(h)),
            Kind::Wait(w) => format!(
                "@0 any time; @1 each UTXO's confirmation + {} blocks; @1 from height {} {EST}",
                n(w as i64),
                n(h)
            ),
        }
    }

    /// H(k, e) by the anchors.
    pub fn h(&self, k: usize, e: u64) -> i64 {
        let (h0, delta, _) = self.anchors[k];
        h0 + delta * e as i64
    }

    fn rebuild(&mut self) {
        let old = std::mem::take(&mut self.read.wallets);
        let mut wallets = vec![];
        for k in 0..self.anchors.len() {
            for e in 0..self.epochs {
                let coins = old
                    .iter()
                    .find(|w| w.k == k && w.e == e && w.s == 0)
                    .map(|w| w.coins.clone())
                    .unwrap_or_default();
                let lab = old
                    .iter()
                    .find(|w| w.k == k && w.e == e && w.s == 0)
                    .map(|w| w.label.clone())
                    .unwrap_or_else(|| label(k, e, 0, &self.default_paths(k, e)));
                wallets.push(GridWallet {
                    descriptor: String::new(),
                    k,
                    e,
                    s: 0,
                    label: lab,
                    coins,
                });
            }
        }
        wallets.extend(old.into_iter().filter(|w| w.s > 0));
        self.read.wallets = wallets;
        let (mut o, mut d) = (vec![], vec![]);
        let tip = self.tip as i64;
        for k in 0..self.anchors.len() {
            let first = |lead: i64| {
                (0..self.epochs)
                    .find(|e| self.h(k, *e) - tip > lead)
                    .map_or(FirstEpoch::None, FirstEpoch::Epoch)
            };
            o.push(first(0));
            d.push(first(LEAD));
        }
        self.read.epochs.o = o;
        self.read.epochs.d = d;
    }

    /// Add a refuge (k = the next number) with default labels from `h0` and `delta`.
    pub fn add_refuge(&mut self, name: &str, h0: i64, delta: i64, kind: Kind) -> usize {
        self.anchors.push((h0, delta, kind));
        self.read.refuges.push(name.to_owned());
        self.rebuild();
        self.anchors.len() - 1
    }

    /// Re-anchor refuge k: its default labels, o and d follow `h0` and `delta`.
    pub fn reanchor(&mut self, k: usize, h0: i64, delta: i64) -> &mut Fx {
        self.anchors[k].0 = h0;
        self.anchors[k].1 = delta;
        self.read.wallets.retain(|w| !(w.k == k && w.s == 0));
        self.rebuild();
        self
    }

    /// Give every refuge `n` epochs of wallets.
    pub fn with_epochs(&mut self, n: u64) -> &mut Fx {
        self.epochs = n;
        self.rebuild();
        self
    }

    pub fn set_o(&mut self, k: usize, o: FirstEpoch) -> &mut Fx {
        self.read.epochs.o[k] = o;
        self
    }

    pub fn set_d(&mut self, k: usize, d: FirstEpoch) -> &mut Fx {
        self.read.epochs.d[k] = d;
        self
    }

    /// Replace the paths of wallet (k, e, s), adding the member when it is a variant.
    pub fn paths(&mut self, k: usize, e: u64, s: usize, paths: &str) -> &mut Fx {
        let lab = label(k, e, s, paths);
        self.wallet(k, e, s).label = lab;
        self
    }

    pub fn wallet(&mut self, k: usize, e: u64, s: usize) -> &mut GridWallet {
        let at = self
            .read
            .wallets
            .iter()
            .position(|w| w.k == k && w.e == e && w.s == s);
        let at = at.unwrap_or_else(|| {
            let paths = self.default_paths(k, e);
            self.read.wallets.push(GridWallet {
                descriptor: String::new(),
                k,
                e,
                s,
                label: label(k, e, s, &paths),
                coins: vec![],
            });
            self.read.wallets.len() - 1
        });
        &mut self.read.wallets[at]
    }

    /// A coin confirmed at height `at` (the block it is in): confirmations tip - at + 1.
    pub fn coin(&mut self, k: usize, e: u64, s: usize, at: u64, sats: u64) -> &mut Fx {
        let tip = self.tip;
        self.next_tx += 1;
        let tx = self.next_tx;
        let c = tip.saturating_sub(at) + 1;
        self.wallet(k, e, s).coins.push(GridCoin {
            before: None,
            sats,
            confirmations: c,
            txid: format!("{tx:064x}"),
            vout: 0,
            time: None,
        });
        self
    }

    /// An unconfirmed coin.
    pub fn unconfirmed(&mut self, k: usize, e: u64, s: usize, sats: u64) -> &mut Fx {
        self.next_tx += 1;
        let tx = self.next_tx;
        self.wallet(k, e, s).coins.push(GridCoin {
            before: None,
            sats,
            confirmations: 0,
            txid: format!("{tx:064x}"),
            vout: 0,
            time: None,
        });
        self
    }

    /// Drop refuge k's wallets above epoch `max_e`.
    pub fn trim(&mut self, k: usize, max_e: u64) -> &mut Fx {
        self.read.wallets.retain(|w| w.k != k || w.e <= max_e);
        self
    }

    pub fn dating(&self) -> refugium_view::dashboard::format::Dating {
        refugium_view::dashboard::format::Dating::Live(refugium_view::dashboard::format::Tip {
            height: self.tip as i64,
            time: MEDIANTIME as i64,
        })
    }

    pub fn grid(&self) -> Grid {
        Grid::build(&self.read)
    }
}
