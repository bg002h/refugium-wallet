//! What the save file keeps of a reading (SPEC_no_trace 4.7, record 0x0015): UTF-8 JSON.

use std::collections::{BTreeMap, HashSet};

use miniscript::bitcoin::Txid;
use refugium_node::node::Network;
use serde::{Deserialize, Serialize};

use super::{Behind, Coin, FULL, ItemKey, Kept, LocalWallet, Mark, State};

/// The most payments the save file keeps, spent ones included.
pub(crate) const MOST_COINS: usize = 2_000;
/// Blocks read since the last write that are worth one while a run is still reading: less than an
/// hour of it.
const LONG: u64 = 20_000;
/// Blocks that are not worth a write on their own.
const STALE: u64 = 144;
/// All coins there will ever be, in satoshis.
const MAX_SATS: u64 = 2_100_000_000_000_000;

/// A coin: transaction, output, amount, chain, index, height, time, whether a block's reward paid
/// it, and the transaction and height that spent it.
type Line = (
    String,
    u32,
    u64,
    usize,
    u32,
    u64,
    u64,
    Option<bool>,
    Option<(String, u64)>,
);

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    v: u32,
    wallet: String,
    chain: String,
    inputs: String,
    chains: Vec<String>,
    high: Vec<Option<u32>>,
    from: u64,
    complete: bool,
    owed: bool,
    again: bool,
    behind: Option<(u64, Vec<usize>)>,
    top: Option<(u64, String)>,
    base: Option<(u64, String)>,
    coins: Vec<Line>,
}

/// `kept` as a record of `wallet`.
pub(crate) fn write(kept: &Kept, wallet: &str) -> Vec<u8> {
    let mark = |m: &Mark| (m.height, m.hash.clone());
    let record = Record {
        v: 1,
        wallet: wallet.to_owned(),
        chain: Network::session().chain().to_owned(),
        inputs: kept.inputs.clone(),
        chains: kept.chains.clone(),
        high: kept.high.clone(),
        from: kept.from,
        complete: kept.complete,
        owed: kept.owed,
        again: kept.again,
        behind: (kept.behind.as_ref()).map(|b| (b.next, b.chains.clone())),
        top: kept.top.as_ref().map(mark),
        base: kept.base.as_ref().map(mark),
        coins: (kept.coins.iter())
            .map(|((txid, vout), c)| {
                let spent = c.spent.map(|(by, height)| (by.to_string(), height));
                (
                    txid.to_string(),
                    *vout,
                    c.sats,
                    c.chain,
                    c.index,
                    c.height,
                    c.time,
                    c.coinbase,
                    spent,
                )
            })
            .collect(),
    };
    // No map with keys that are no text, and no value that can fail: this cannot fail.
    serde_json::to_vec(&record).unwrap_or_default()
}

/// The record in `bytes`; `None`, as if there were none, when it is not one of `wallet` on this
/// chain or says something that cannot be.
pub(crate) fn read(bytes: &[u8], wallet: &str) -> Option<Kept> {
    let r: Record = serde_json::from_slice(bytes).ok()?;
    let mark = |m: Option<(u64, String)>| m.map(|(height, hash)| Mark { height, hash });
    let kept = Kept {
        inputs: r.inputs,
        chains: r.chains,
        high: r.high,
        from: r.from,
        complete: r.complete,
        owed: r.owed,
        again: r.again,
        behind: r.behind.map(|(next, chains)| Behind { next, chains }),
        top: mark(r.top),
        base: mark(r.base),
        coins: BTreeMap::new(),
    };
    let count = r.coins.len();
    let coins = (r.coins.into_iter())
        .map(
            |(txid, vout, sats, chain, index, height, time, coinbase, spent)| {
                let spent = match spent {
                    Some((by, height)) => Some((by.parse().ok()?, height)),
                    None => None,
                };
                let coin = Coin {
                    sats,
                    chain,
                    index,
                    height,
                    time,
                    coinbase,
                    spent,
                };
                Some(((txid.parse().ok()?, vout), coin))
            },
        )
        .collect::<Option<BTreeMap<(Txid, u32), Coin>>>()?;
    let ours = r.v == 1 && r.wallet == wallet && r.chain == Network::session().chain();
    let names: HashSet<&String> = kept.chains.iter().collect();
    let highs = kept.high.iter().flatten();
    let fits = ours
        && names.len() == kept.chains.len()
        && kept.high.len() == kept.chains.len()
        && highs.clone().all(|h| (*h as usize) < FULL)
        && kept.from >= 1
        && coins.len() == count
        && marks_fit(&kept, coins.is_empty())
        && coins.values().all(|c| coin_fits(c, &kept));
    fits.then_some(Kept { coins, ..kept })
}

/// Whether the marks and the owed blocks can stand together. Without a last block there is
/// nothing else either, and the record only says where to begin.
fn marks_fit(kept: &Kept, no_coins: bool) -> bool {
    let Some(top) = &kept.top else {
        return no_coins && kept.base.is_none() && kept.behind.is_none() && !kept.complete;
    };
    top.height >= kept.from
        && kept.base.as_ref().is_none_or(|b| b.height < top.height)
        && kept.behind.as_ref().is_none_or(|b| {
            (kept.from..=top.height).contains(&b.next)
                && !b.chains.is_empty()
                && b.chains.iter().all(|c| *c < kept.chains.len())
        })
}

fn coin_fits(coin: &Coin, kept: &Kept) -> bool {
    let top = kept.top.as_ref().map_or(0, |t| t.height);
    let high = kept.high.get(coin.chain).copied().flatten();
    coin.sats <= MAX_SATS
        && high.is_some_and(|h| coin.index <= h)
        && (kept.from..=top).contains(&coin.height)
        && coin
            .spent
            .is_none_or(|(_, h)| (coin.height..=top).contains(&h))
}

impl LocalWallet {
    /// The record to write in place of `held`, the save file's; `None` when what it says is still
    /// good enough.
    pub(crate) fn due(&self, held: Option<&[u8]>) -> Option<Vec<u8>> {
        let state = self.state()?;
        let top = state.top.as_ref()?.height;
        let now = state.kept();
        let before = held.and_then(|bytes| read(bytes, &state.wallet));
        if now.coins.len() > MOST_COINS {
            // Too many to keep. An older record stays, unless a coin it should have is missing
            // there: then the next opening must read all again.
            let old = before?;
            let last = old.top.as_ref()?.height;
            let lacks =
                |(at, c): (&(Txid, u32), &Coin)| c.height <= last && !old.coins.contains_key(at);
            return now.coins.iter().any(lacks).then(|| {
                let start = Kept {
                    high: vec![None; now.chains.len()],
                    complete: false,
                    owed: false,
                    again: true,
                    behind: None,
                    top: None,
                    base: None,
                    coins: BTreeMap::new(),
                    ..now.clone()
                };
                write(&start, &state.wallet)
            });
        }
        let good = before.is_some_and(|old| {
            let last = old.top.as_ref().map_or(old.from, |t| t.height);
            let same = Kept {
                top: now.top.clone(),
                base: now.base.clone(),
                ..old
            };
            same == now && top < last + STALE
        });
        (!good).then(|| write(&now, &state.wallet))
    }

    /// As [`Self::due`], when what is known belongs to the open `item`. While a run is `reading`,
    /// only once it has read many blocks more than `held` says.
    pub fn due_for(&self, item: &ItemKey, held: Option<&[u8]>, reading: bool) -> Option<Vec<u8>> {
        let state = self.state()?;
        if state.item.as_ref() != Some(item) || reading && !read_long(&state, held) {
            return None;
        }
        self.due(held)
    }

    /// Whether there are more payments than the save file keeps.
    pub(crate) fn too_many(&self) -> bool {
        self.state().is_some_and(|s| s.coins.len() > MOST_COINS)
    }
}

/// Whether `state`, still being read, is [`LONG`] blocks past what `held` says: past its start when
/// they are not of one reading.
fn read_long(state: &State, held: Option<&[u8]>) -> bool {
    let from = state.from;
    let old = (held.and_then(|bytes| read(bytes, &state.wallet)))
        .filter(|old| old.from == from && (state.complete || !old.complete));
    let last = |at: Option<u64>, was: Option<u64>| {
        at.is_some_and(|at| at >= was.unwrap_or(from).saturating_add(LONG))
    };
    let old = old.as_ref();
    let top = |m: &Option<Mark>| m.as_ref().map(|m| m.height);
    let next = |b: &Option<Behind>| b.as_ref().map(|b| b.next);
    last(top(&state.top), old.and_then(|o| top(&o.top)))
        || last(next(&state.behind), old.and_then(|o| next(&o.behind)))
}
