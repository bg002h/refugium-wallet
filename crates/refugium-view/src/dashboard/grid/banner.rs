//! The arrival banners (design/SPEC_grid.md GR-12): coins that arrived in an epoch already open to the
//! heirs, the Main banner (wallet (k, e), slot 0) and the variant banner (a hidden variant), each judged
//! over its own coins not in the Refugium's dismissed set. No D-2 next-action banner exists in v1 (GR-12.4).

use super::settings::dismissed_entry;
use super::texts::{fill, t};
use super::{GridRead, GridWallet, Lock, Now, PartKind, openings, passed_of, reading_of};
use crate::balance::{FirstEpoch, sbtc};
use crate::dashboard::format::{block, epoch_title};
use crate::epoch::Kind;

/// One arrived coin (GR-12.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arrived {
    /// The refuge, the epoch and the slot of the wallet that holds it.
    pub k: usize,
    pub e: u64,
    pub s: usize,
    /// Its amount in satoshis.
    pub sats: u64,
    /// Its confirmation height; none while unconfirmed.
    pub height: Option<u64>,
    /// Its transaction id and output index.
    pub txid: String,
    pub vout: u32,
}

/// One banner (GR-12.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Banner {
    /// The variant banner (false: the Main banner).
    pub variant: bool,
    /// T-GR-66.
    pub heading: String,
    /// The body: T-GR-67 to T-GR-69, or T-GR-117 to T-GR-119, filled.
    pub body: String,
    /// T-GR-70 filled with `<E>` of the first cell; none on the variant banner.
    pub open: Option<String>,
    /// T-GR-71.
    pub dismiss: String,
    /// The cells (k, e) holding its coins, in refuge order then epoch order, each once.
    pub cells: Vec<(usize, u64)>,
    /// The sum of its coins, in satoshis.
    pub amount: u64,
    /// The coins it shows, as the dismissed set takes them.
    pub coins: Vec<(String, u32)>,
}

/// The banners of a read: the Main banner above the variant banner, each only when it has coins to show.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Banners {
    pub main: Option<Banner>,
    pub variant: Option<Banner>,
}

/// The arrival height of a wallet (GR-12.1): its epoch date H; with none, when every heir part of its label
/// is a floored wait whose floor is a `from height` lock, the smallest such floor; else none.
fn arrival_height(w: &GridWallet) -> Option<u64> {
    let r = reading_of(w)?;
    if let Some(h) = r.epoch_date {
        return u64::try_from(h).ok();
    }
    let heirs: Vec<_> = r
        .parts
        .iter()
        .filter(|p| p.kind != PartKind::Open)
        .collect();
    if heirs.is_empty() || heirs.iter().any(|p| p.kind != PartKind::Floored) {
        return None;
    }
    heirs
        .iter()
        .map(|p| {
            p.locks.iter().find_map(|l| match l {
                Lock::FromHeight(x) => u64::try_from(*x).ok(),
                _ => None,
            })
        })
        .collect::<Option<Vec<_>>>()?
        .into_iter()
        .min()
}

/// Every arrived coin of the read (GR-12.1), whatever the dismissed set holds.
pub fn arrived(read: &GridRead) -> Vec<Arrived> {
    let blocks = read.epochs.blocks;
    let now = Now {
        blocks,
        mediantime: read.epochs.mediantime,
    };
    let mut out = vec![];
    for w in &read.wallets {
        if crate::wallet::locked::Locked::read(&w.descriptor, &w.label).is_some() {
            continue;
        }
        if matches!(read.epochs.o.get(w.k), Some(FirstEpoch::Refused(_)))
            || read.epochs.kind(w.k, w.e) != Some(Kind::Open)
        {
            continue;
        }
        let Some(r) = reading_of(w) else { continue };
        let arrival = arrival_height(w);
        // A date part counts only once its date is reached, not by the epoch's kind alone.
        let passed = passed_of(w, &r, now, read.epochs.date_passed(w.k, w.e), true);
        for c in &w.coins {
            let hit = if c.confirmations == 0 {
                // An unconfirmed coin arrives when a date part of the label has all its locks reached.
                openings(&r, None, now, passed)
                    .date
                    .is_some_and(|d| d.f <= blocks)
            } else {
                let h = blocks.saturating_sub(c.confirmations).saturating_add(1);
                let own = openings(&r, Some((h, c.time)), now, passed);
                let open = [own.date, own.wait].iter().flatten().any(|o| o.f <= blocks);
                arrival.is_some_and(|a| h >= a) && open
            };
            if hit {
                out.push(Arrived {
                    k: w.k,
                    e: w.e,
                    s: w.s,
                    sats: c.sats,
                    height: (c.confirmations > 0)
                        .then(|| blocks.saturating_sub(c.confirmations).saturating_add(1)),
                    txid: c.txid.clone(),
                    vout: c.vout,
                });
            }
        }
    }
    out
}

fn banner(read: &GridRead, coins: &[&Arrived], variant: bool) -> Option<Banner> {
    if coins.is_empty() {
        return None;
    }
    let mut cells: Vec<(usize, u64)> = coins.iter().map(|c| (c.k, c.e)).collect();
    cells.sort_unstable();
    cells.dedup();
    let amount = coins.iter().fold(0u64, |t, c| t.saturating_add(c.sats));
    let (k0, e0) = cells[0];
    let name = read.refuges.get(k0).cloned().unwrap_or_default();
    let w = format!("{name}, {}", epoch_title(e0));
    let all_confirmed = coins.iter().all(|c| c.height.is_some());
    let newest = coins.iter().filter_map(|c| c.height).max();
    let id = match (variant, cells.len() > 1, all_confirmed) {
        (false, true, _) => "T-GR-69",
        (false, false, true) => "T-GR-67",
        (false, false, false) => "T-GR-68",
        (true, true, _) => "T-GR-119",
        (true, false, true) => "T-GR-117",
        (true, false, false) => "T-GR-118",
    };
    let height = newest.map(|h| block(i64::try_from(h).unwrap_or(i64::MAX)));
    let body = fill(
        id,
        &[
            ("<AMOUNT>", &sbtc(amount)),
            ("<COUNT>", &cells.len().to_string()),
            ("<W>", &w),
            ("<HEIGHT>", height.as_deref().unwrap_or_default()),
        ],
    );
    Some(Banner {
        variant,
        heading: t("T-GR-66").to_owned(),
        body,
        open: (!variant).then(|| fill("T-GR-70", &[("<E>", &epoch_title(e0))])),
        dismiss: t("T-GR-71").to_owned(),
        cells,
        amount,
        coins: coins.iter().map(|c| (c.txid.clone(), c.vout)).collect(),
    })
}

/// The banners of `read` given the Refugium's dismissed set (hex entries, GR-21 item 6).
pub fn banners(read: &GridRead, dismissed: &[String]) -> Banners {
    let shown: Vec<Arrived> = arrived(read)
        .into_iter()
        .filter(|c| {
            c.txid.is_empty()
                || !dismissed.contains(&dismissed_entry(&read.set_id, &c.txid, c.vout))
        })
        .collect();
    let main: Vec<&Arrived> = shown.iter().filter(|c| c.s == 0).collect();
    let variant: Vec<&Arrived> = shown.iter().filter(|c| c.s > 0).collect();
    Banners {
        main: banner(read, &main, false),
        variant: banner(read, &variant, true),
    }
}

/// The dismissed set after `Dismiss` on `banner` of `read`: the old entries still listed by the read, plus the
/// banner's coins (a spent coin leaves the set at the next read that does not list it, GR-12.3).
pub fn dismiss(read: &GridRead, dismissed: &[String], banner: &Banner) -> Vec<String> {
    let mut out = prune(read, dismissed);
    for (txid, vout) in &banner.coins {
        // An absent outpoint cannot identify a coin on the next read.
        if txid.is_empty() {
            continue;
        }
        let e = dismissed_entry(&read.set_id, txid, *vout);
        if !out.contains(&e) {
            out.push(e);
        }
    }
    out
}

/// The dismissed set without the coins the read no longer lists (GR-12.3).
pub fn prune(read: &GridRead, dismissed: &[String]) -> Vec<String> {
    let listed: Vec<String> = read
        .wallets
        .iter()
        .flat_map(|w| w.coins.iter())
        .filter(|c| !c.txid.is_empty())
        .map(|c| dismissed_entry(&read.set_id, &c.txid, c.vout))
        .collect();
    dismissed
        .iter()
        .filter(|d| listed.contains(d))
        .cloned()
        .collect()
}
