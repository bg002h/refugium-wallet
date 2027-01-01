//! A Refugium's payments, read from Bitcoin Core's chain and kept in memory (SPEC_no_trace):
//! no wallet is made in Bitcoin Core. [`read`] reads the chain, [`core`] answers the calls that
//! would go to a Core wallet, [`fund`] builds the transaction, [`record`] is what the save file
//! keeps.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use miniscript::bitcoin::secp256k1::Secp256k1;
use miniscript::bitcoin::{ScriptBuf, Txid};
use miniscript::{Descriptor, DescriptorPublicKey};
use mr_codec::api::WatchDescriptor;
use mr_codec::seatcheck::SeatCheckArg;
use refugium_node::core::Method;
use sha2::{Digest, Sha256};

pub mod core;
#[cfg(debug_assertions)]
#[doc(hidden)]
pub mod fake;
pub(crate) mod fund;
pub(crate) mod read;
pub(crate) mod record;
/// SPEC_no_trace 6.1: the reading, the answers, the transaction and the record, without a node.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
pub(crate) mod tests {
    include!("tests/mod.rs");
}

use read::ReadStop;

/// Raise it when a new `mr-codec` exports other chains for the same card and tip than the old one:
/// those chains are then read from [`State::from`], not for the last 30 days only.
const EXPORT_RULE: u32 = 1;
/// The scripts of a chain that is read for the first time (indexes 0 to 999).
pub(crate) const FULL: usize = 1_000;
/// The scripts watched past a chain's last used one.
pub(crate) const AHEAD: usize = 100;
/// The blocks read for a new chain when only the tip made the list longer: 30 days.
const NEW_CHAIN_BLOCKS: u64 = 4_320;
/// The indexes one thread derives at a time.
const CHUNK: usize = 50;

/// The save file's path and the item's id.
pub type ItemKey = (PathBuf, [u8; 16]);

/// The open Refugium's payments. A clone is the same wallet.
#[derive(Clone, Default)]
pub struct LocalWallet(Arc<Mutex<Option<State>>>);

/// A script's chain and index.
pub(crate) type Place = (usize, u32);

/// What is known of one Refugium's payments.
#[derive(Clone)]
pub(crate) struct State {
    /// `run::wallet_name` of the set id: a name in memory only.
    pub(crate) wallet: String,
    /// One for each exported descriptor, in the export's order.
    pub(crate) chains: Vec<Chain>,
    /// The chain and index of each derived script.
    pub(crate) by_script: Arc<HashMap<ScriptBuf, Place>>,
    /// The first block read, at least 1.
    pub(crate) from: u64,
    /// The open item this state belongs to; `None`: work not saved yet.
    pub(crate) item: Option<ItemKey>,
    /// What the chains were worked out from ([`inputs_id`]).
    pub(crate) inputs: String,
    /// Bitcoin Core has worked out the same first addresses, in this run.
    pub(crate) checked: bool,
    /// The reading that began at `from` has reached a tip.
    pub(crate) complete: bool,
    /// That reading, or one of new chains, has ended, and the birth observation for it is not made.
    pub(crate) owed: bool,
    /// `from` was chosen by a button or a restart, or kept when no chain matched.
    pub(crate) again: bool,
    /// The last block read.
    pub(crate) top: Option<Mark>,
    /// A block at least 100 below `top`.
    pub(crate) base: Option<Mark>,
    /// The blocks up to `top` that new chains still need.
    pub(crate) behind: Option<Behind>,
    /// The confirmed receives.
    pub(crate) coins: BTreeMap<(Txid, u32), Coin>,
    /// Replaced at each reading, never kept.
    pub(crate) mempool: Mempool,
    /// One more after each change of what the record holds.
    pub(crate) revision: u64,
}

/// The blocks from `next` to the state's `top` that `chains` still need.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Behind {
    pub(crate) next: u64,
    pub(crate) chains: Vec<usize>,
}

/// One address chain.
#[derive(Clone)]
pub(crate) struct Chain {
    /// Its descriptor, as exported.
    pub(crate) text: String,
    pub(crate) parsed: Arc<Descriptor<DescriptorPublicKey>>,
    /// `scripts[i]` is the script of index i.
    pub(crate) scripts: Arc<Vec<ScriptBuf>>,
    /// The highest index that ever had a receive. A reorg does not lower it.
    pub(crate) high: Option<u32>,
}

/// A block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Mark {
    pub(crate) height: u64,
    pub(crate) hash: String,
}

/// A confirmed receive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Coin {
    pub(crate) sats: u64,
    pub(crate) chain: usize,
    pub(crate) index: u32,
    pub(crate) height: u64,
    /// Its block's time.
    pub(crate) time: u64,
    /// `None`: not asked yet.
    pub(crate) coinbase: Option<bool>,
    /// The spending transaction and its height.
    pub(crate) spent: Option<(Txid, u64)>,
}

/// The mempool's part.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Mempool {
    /// Outpoint to amount, chain and index.
    pub(crate) receives: BTreeMap<(Txid, u32), (u64, usize, u32)>,
    /// Outpoint to the spending transaction.
    pub(crate) spends: BTreeMap<(Txid, u32), Txid>,
}

/// What a state knows without its scripts: what the record keeps, with each chain's name
/// ([`chain_id`]) in place of its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Kept {
    pub(crate) inputs: String,
    pub(crate) chains: Vec<String>,
    pub(crate) high: Vec<Option<u32>>,
    pub(crate) from: u64,
    pub(crate) complete: bool,
    pub(crate) owed: bool,
    pub(crate) again: bool,
    pub(crate) behind: Option<Behind>,
    pub(crate) top: Option<Mark>,
    pub(crate) base: Option<Mark>,
    pub(crate) coins: BTreeMap<(Txid, u32), Coin>,
}

/// The first 8 bytes of `text`'s SHA-256, as hex.
fn hash8(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .take(8)
        .fold(String::new(), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

/// A chain's name in the record.
pub(crate) fn chain_id(text: &str) -> String {
    hash8(text)
}

/// What the chains were worked out from: the kept results' entries of the card, of the keys and of
/// the seat checks, and [`EXPORT_RULE`].
pub(crate) fn inputs_id(card: &[String], keys: &[String], seat_checks: &[SeatCheckArg]) -> String {
    let checks: Vec<String> = seat_checks
        .iter()
        .map(|c| {
            let set = c.set_id.as_deref().unwrap_or_default();
            format!("{set}@{}={}", c.seat, c.check)
        })
        .collect();
    let lists = [card.join("\n"), keys.join("\n"), checks.join("\n")];
    // not words: Input framing for the export identifier hash.
    hash8(&format!("export {EXPORT_RULE}\n{}", lists.join("\n\n")))
}

/// How many scripts of a chain are read while nothing is known of it.
static FULL_NOW: AtomicUsize = AtomicUsize::new(FULL);

/// The window tests read 10 scripts ahead in place of [`FULL`] and [`AHEAD`]: they open hundreds of
/// windows, some at blocks far in the future, and with 1,000 for each chain that takes minutes.
#[doc(hidden)]
pub fn few_scripts() {
    FULL_NOW.store(10, Ordering::Relaxed);
}

/// Fake chains: the signet address of `text` at `index`; `None` when it does not parse.
#[doc(hidden)]
pub fn address_of(text: &str, index: u32) -> Option<String> {
    let d: Descriptor<DescriptorPublicKey> = text.parse().ok()?;
    let a = d
        .derive_at_index(index)
        .ok()?
        .address(miniscript::bitcoin::Network::Signet)
        .ok()?;
    Some(a.to_string())
}

/// Fake chains: the script of `text` at `index`, in hex; `None` when it does not parse.
#[doc(hidden)]
pub fn script_of_index(text: &str, index: u32) -> Option<String> {
    let d: Descriptor<DescriptorPublicKey> = text.parse().ok()?;
    Some(format!(
        "{:x}",
        d.derive_at_index(index).ok()?.script_pubkey()
    ))
}

impl std::fmt::Debug for LocalWallet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("LocalWallet(..)")
    }
}

impl State {
    /// Whether its amounts and addresses may show.
    pub(crate) fn ready(&self) -> bool {
        self.complete && self.behind.is_none() && self.checked
    }

    /// How many of `chain`'s scripts a reading needs now.
    pub(crate) fn needed(&self, chain: usize) -> usize {
        let first = FULL_NOW.load(Ordering::Relaxed);
        let behind = self.behind.as_ref();
        if !self.complete || behind.is_some_and(|b| b.chains.contains(&chain)) {
            return first;
        }
        let ahead = AHEAD.min(first);
        match self.chains.get(chain).and_then(|c| c.high) {
            Some(high) => (high as usize + 1 + ahead).min(FULL),
            None => ahead,
        }
    }

    /// Derive what is missing of the scripts of each (chain, count) of `want`.
    pub(crate) fn derive(&mut self, want: &[(usize, usize)]) -> Result<(), ReadStop> {
        let unreadable = || ReadStop::Unreadable(Method::DeriveAddresses);
        let mut work = Vec::new();
        for &(chain, count) in want {
            let c = self.chains.get(chain).ok_or_else(unreadable)?;
            let mut start = c.scripts.len();
            while start < count {
                let end = count.min(start + CHUNK);
                work.push((chain, start, end));
                start = end;
            }
        }
        if work.is_empty() {
            return Ok(());
        }
        let chains = &self.chains;
        let next = AtomicUsize::new(0);
        let one = || -> Option<Vec<(usize, Vec<ScriptBuf>)>> {
            let secp = Secp256k1::verification_only();
            let mut done = Vec::new();
            loop {
                let at = next.fetch_add(1, Ordering::Relaxed);
                let Some(&(chain, start, end)) = work.get(at) else {
                    return Some(done);
                };
                let parsed = &chains.get(chain)?.parsed;
                let mut scripts = Vec::with_capacity(end - start);
                for i in start..end {
                    let index = u32::try_from(i).ok()?;
                    let d = parsed.derived_descriptor(&secp, index).ok()?;
                    scripts.push(d.script_pubkey());
                }
                done.push((at, scripts));
            }
        };
        let threads = std::thread::available_parallelism()
            .map_or(1, usize::from)
            .min(8)
            .min(work.len());
        let mut parts = Vec::new();
        std::thread::scope(|s| -> Option<()> {
            let all: Vec<_> = (0..threads).map(|_| s.spawn(one)).collect();
            for t in all {
                parts.extend(t.join().ok()??);
            }
            Some(())
        })
        .ok_or_else(unreadable)?;
        parts.sort_by_key(|(at, _)| *at);
        let by_script = Arc::make_mut(&mut self.by_script);
        for (at, scripts) in parts {
            let Some(&(chain, start, _)) = work.get(at) else {
                continue;
            };
            let Some(c) = self.chains.get_mut(chain) else {
                continue;
            };
            for (i, s) in (start..).zip(&scripts) {
                by_script.insert(s.clone(), (chain, u32::try_from(i).unwrap_or(u32::MAX)));
            }
            Arc::make_mut(&mut c.scripts).extend(scripts);
        }
        Ok(())
    }

    /// The chain at `chain` had a receive at `index`.
    pub(crate) fn raise(&mut self, chain: usize, index: u32) {
        if let Some(c) = self.chains.get_mut(chain) {
            c.high = c.high.max(Some(index));
        }
    }

    /// `by_script` from the chains' scripts, and no mempool: both hold chain numbers.
    fn renumber(&mut self) {
        let all = self.chains.iter().enumerate().flat_map(|(chain, c)| {
            c.scripts
                .iter()
                .zip(0u32..)
                .map(move |(s, i)| (s.clone(), (chain, i)))
        });
        self.by_script = Arc::new(all.collect());
        self.mempool = Mempool::default();
    }

    /// No coin, no mark: the reading starts at `from`.
    pub(crate) fn forget_reading(&mut self) {
        self.coins.clear();
        self.mempool = Mempool::default();
        self.top = None;
        self.base = None;
        self.behind = None;
        self.complete = false;
        self.owed = false;
        for c in &mut self.chains {
            c.high = None;
        }
    }

    /// What the record keeps of it.
    pub(crate) fn kept(&self) -> Kept {
        Kept {
            inputs: self.inputs.clone(),
            chains: self.chains.iter().map(|c| chain_id(&c.text)).collect(),
            high: self.chains.iter().map(|c| c.high).collect(),
            from: self.from,
            complete: self.complete,
            owed: self.owed,
            again: self.again,
            behind: self.behind.clone(),
            top: self.top.clone(),
            base: self.base.clone(),
            coins: self.coins.clone(),
        }
    }

    /// Whether `other` would give another record.
    fn differs(&self, other: &State) -> bool {
        self.inputs != other.inputs
            || self.from != other.from
            || (self.complete, self.owed, self.again) != (other.complete, other.owed, other.again)
            || self.behind != other.behind
            || self.top != other.top
            || self.base != other.base
            || self.coins != other.coins
            || self.chains.len() != other.chains.len()
            || (self.chains.iter().zip(&other.chains))
                .any(|(a, b)| a.high != b.high || a.text != b.text)
    }

    /// Transactions among the receives and spends, the mempool's included.
    pub(crate) fn txcount(&self) -> u64 {
        let confirmed = self.coins.iter().flat_map(|((txid, _), c)| {
            std::iter::once(*txid).chain(c.spent.as_ref().map(|(by, _)| *by))
        });
        let pending = self.mempool.receives.keys().map(|(txid, _)| *txid);
        let ids: HashSet<Txid> = confirmed
            .chain(pending)
            .chain(self.mempool.spends.values().copied())
            .collect();
        ids.len() as u64
    }
}

/// The state for `chains` from what counted before, by SPEC_no_trace 4.2, "The list has changed".
/// `scripts` holds what is derived already, by the chains' names.
fn carried(
    mut chains: Vec<Chain>,
    kept: Kept,
    scripts: &HashMap<String, Arc<Vec<ScriptBuf>>>,
    inputs: &str,
    was_checked: bool,
) -> State {
    let names: Vec<String> = chains.iter().map(|c| chain_id(&c.text)).collect();
    let old: HashMap<&str, usize> = kept.chains.iter().map(String::as_str).zip(0..).collect();
    // The new number of each old chain.
    let mut place: HashMap<usize, usize> = HashMap::new();
    let mut new_chains = Vec::new();
    for (at, (chain, name)) in chains.iter_mut().zip(&names).enumerate() {
        if let Some(s) = scripts.get(name) {
            chain.scripts = Arc::clone(s);
        }
        match old.get(name.as_str()) {
            Some(&was) => {
                place.insert(was, at);
                chain.high = kept.high.get(was).copied().flatten();
            }
            None => new_chains.push(at),
        }
    }
    let same_list = names == kept.chains;
    let mut state = State {
        wallet: String::new(),
        chains,
        by_script: Arc::default(),
        from: kept.from,
        item: None,
        inputs: inputs.to_owned(),
        checked: was_checked && same_list,
        complete: kept.complete,
        owed: kept.owed,
        again: kept.again,
        top: kept.top,
        base: kept.base,
        behind: None,
        coins: BTreeMap::new(),
        mempool: Mempool::default(),
        revision: 0,
    };
    if place.is_empty() {
        // Every chain was wrong: what was read, and the birth seen in it, count for nothing.
        state.again |= state.top.is_some();
        state.forget_reading();
        return state;
    }
    state.coins = kept
        .coins
        .into_iter()
        .filter_map(|(at, mut coin)| {
            coin.chain = *place.get(&coin.chain)?;
            Some((at, coin))
        })
        .collect();
    let (mut next, mut owing) = kept.behind.map_or((None, Vec::new()), |b| {
        let chains = b.chains.iter().filter_map(|c| place.get(c).copied());
        (Some(b.next), chains.collect())
    });
    if let Some(top) = state.top.as_ref().filter(|_| !new_chains.is_empty()) {
        let since = if kept.inputs == inputs {
            let recent = (top.height + 1).saturating_sub(NEW_CHAIN_BLOCKS);
            state.from.max(recent)
        } else {
            state.from
        };
        next = Some(next.map_or(since, |n: u64| n.min(since)));
        owing.extend(new_chains);
    }
    owing.sort_unstable();
    state.behind = next.filter(|_| !owing.is_empty()).map(|next| Behind {
        next,
        chains: owing,
    });
    state
}

impl LocalWallet {
    fn lock(&self) -> MutexGuard<'_, Option<State>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A copy of what is known.
    pub(crate) fn state(&self) -> Option<State> {
        self.lock().clone()
    }

    /// Put a state in directly.
    #[cfg(test)]
    pub(crate) fn put(&self, state: State) {
        *self.lock() = Some(state);
    }

    /// Write a reading's `work` back, whole. The stored `item` stays: the holder may have saved
    /// under another name meanwhile. `Cancelled` when the work it was for has ended.
    pub(crate) fn store(&self, work: &State) -> Result<(), ReadStop> {
        let mut held = self.lock();
        match held.as_mut() {
            Some(s) if s.wallet == work.wallet => {
                let mut new = work.clone();
                new.item = s.item.take();
                new.revision = s.revision + u64::from(s.differs(work));
                *s = new;
                Ok(())
            }
            _ => Err(ReadStop::Cancelled),
        }
    }

    /// Take over the chains of `wallet`, worked out from `inputs`, for the open `item`; `held` is
    /// its record. What is known already stays as far as it still fits (SPEC_no_trace 4.2).
    pub(crate) fn load(
        &self,
        cancel: &AtomicBool,
        item: Option<ItemKey>,
        wallet: &str,
        descriptors: &[WatchDescriptor],
        inputs: &str,
        held: Option<&[u8]>,
    ) -> Result<(), ReadStop> {
        let mut chains = Vec::with_capacity(descriptors.len());
        for d in descriptors {
            let parsed = d.descriptor.parse::<Descriptor<DescriptorPublicKey>>();
            match parsed {
                Ok(parsed) if parsed.has_wildcard() => chains.push(Chain {
                    text: d.descriptor.clone(),
                    parsed: Arc::new(parsed),
                    scripts: Arc::default(),
                    high: None,
                }),
                _ => return Err(ReadStop::Unreadable(Method::DeriveAddresses)),
            }
        }
        let read = held.and_then(|bytes| record::read(bytes, wallet));
        let mut stored = self.lock();
        if cancel.load(Ordering::SeqCst) {
            return Err(ReadStop::Cancelled);
        }
        let mine = stored.as_mut().filter(|s| {
            s.wallet == wallet && (s.item == item || (s.item.is_none() && held.is_none()))
        });
        if let Some(s) = mine {
            let same = s.chains.len() == chains.len()
                && (s.chains.iter().zip(&chains)).all(|(a, b)| a.text == b.text);
            if same {
                s.revision += u64::from(s.inputs != inputs);
                inputs.clone_into(&mut s.inputs);
                s.item = item;
                return Ok(());
            }
            let scripts = (s.chains.iter())
                .map(|c| (chain_id(&c.text), Arc::clone(&c.scripts)))
                .collect();
            let revision = s.revision + 1;
            let mut new = carried(chains, s.kept(), &scripts, inputs, s.checked);
            new.renumber();
            wallet.clone_into(&mut new.wallet);
            new.item = item;
            new.revision = revision;
            *s = new;
            return Ok(());
        }
        let revision = stored.as_ref().map_or(0, |s| s.revision) + 1;
        let kept = read.unwrap_or_else(|| Kept {
            inputs: inputs.to_owned(),
            chains: chains.iter().map(|c| chain_id(&c.text)).collect(),
            high: vec![None; chains.len()],
            from: 1,
            complete: false,
            owed: false,
            again: false,
            behind: None,
            top: None,
            base: None,
            coins: BTreeMap::new(),
        });
        let mut new = carried(chains, kept, &HashMap::new(), inputs, false);
        wallet.clone_into(&mut new.wallet);
        new.item = item;
        new.revision = revision;
        *stored = Some(new);
        Ok(())
    }

    /// Forget what was read: the reading starts at `start`, 1 at least.
    pub(crate) fn reset(
        &self,
        cancel: &AtomicBool,
        start: u64,
        again: bool,
    ) -> Result<(), ReadStop> {
        let mut stored = self.lock();
        match stored.as_mut() {
            Some(s) if !cancel.load(Ordering::SeqCst) => {
                s.forget_reading();
                s.from = start.max(1);
                s.again = again;
                s.revision += 1;
                Ok(())
            }
            _ => Err(ReadStop::Cancelled),
        }
    }

    /// Tests: change what is known, when it is `wallet`'s.
    #[cfg(test)]
    pub(crate) fn update(&self, wallet: &str, change: impl FnOnce(&mut State)) {
        if let Some(s) = self.lock().as_mut().filter(|s| s.wallet == wallet) {
            let before = s.clone();
            change(s);
            s.revision = before.revision + u64::from(before.differs(s));
        }
    }

    /// What is known of `wallet`, or, with `None`, of any, belongs to the save file's `item`, when
    /// it was `before`'s or work never saved. What another file left in memory stays that file's.
    pub(crate) fn set_item(
        &self,
        wallet: Option<&str>,
        before: Option<&ItemKey>,
        item: Option<ItemKey>,
    ) {
        let mut stored = self.lock();
        if let Some(s) = stored.as_mut().filter(|s| {
            wallet.is_none_or(|w| s.wallet == w) && (s.item.is_none() || s.item.as_ref() == before)
        }) {
            s.item = item;
        }
    }

    /// The birth observation that a reading of `wallet` owed is made: its first block and whether
    /// it was asked for by a button; `None` when nothing was owed.
    pub(crate) fn settle(&self, wallet: &str) -> Option<(u64, bool)> {
        let mut stored = self.lock();
        let s = (stored.as_mut()).filter(|s| s.wallet == wallet && s.owed)?;
        s.owed = false;
        s.revision += 1;
        Some((s.from, std::mem::take(&mut s.again)))
    }

    /// Forget everything known.
    pub fn clear(&self) {
        *self.lock() = None;
    }

    /// Unsaved work has ended: forget it. What belongs to a save file's item stays.
    pub(crate) fn clear_unsaved(&self) {
        let mut stored = self.lock();
        if stored.as_ref().is_some_and(|s| s.item.is_none()) {
            *stored = None;
        }
    }

    /// The lowest block with a payment to this Refugium.
    pub(crate) fn first_height(&self) -> Option<u64> {
        self.lock().as_ref()?.coins.values().map(|c| c.height).min()
    }

    /// One more after each change of what the record holds; 0 when nothing is loaded.
    pub fn revision(&self) -> u64 {
        self.lock().as_ref().map_or(0, |s| s.revision)
    }
}
