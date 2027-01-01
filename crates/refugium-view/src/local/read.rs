//! Reading the chain (SPEC_no_trace 4.3): which blocks are asked, what their payments change, and
//! what happens when the chain moves meanwhile.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};

use miniscript::bitcoin::address::NetworkUnchecked;
use miniscript::bitcoin::{Address, ScriptBuf, Txid};
use refugium_node::core::{CallResult, Failure, Method, Value};
use refugium_node::reply::not_in_chain;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};
use serde_json::json;
use serde_json::value::RawValue;

use super::{Behind, Coin, LocalWallet, Mark, Mempool, State};
use crate::balance::amount::sats;

/// Blocks asked in one call.
pub(crate) const BATCH_BLOCKS: u64 = 100;
/// Scripts sent in one call: Core refuses a request above 32 MiB.
pub(crate) const SCRIPTS_PER_CALL: usize = 200_000;
/// How often a moving chain is read again before the reading gives up.
const ROUNDS: usize = 5;
/// How far below the tip a new `base` lies.
const STEP_BACK: u64 = 144;
/// A derivation of more scripts than this is reported first.
const REPORT_ABOVE: usize = 5_000;

/// One Core call of the reading; its failure comes back with the method.
pub(crate) type Ask<'a> = &'a mut dyn FnMut(Method, Vec<Value>) -> CallResult;

/// Why a reading ended early.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ReadStop {
    /// A call failed.
    Ask(Method, Failure),
    /// An answer that cannot be read.
    Unreadable(Method),
    /// It was stopped, or its work has ended.
    Cancelled,
    /// The chain moved in each round.
    Moving,
    /// `gettxout` and the block differ on a coin.
    CoinDiffers,
    /// The node has fewer blocks than the reading needs.
    Behind,
    /// The chain changed below both marks, and the reading may not start over.
    Restart,
}

/// What the reading does now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReadStep {
    /// It works out many scripts.
    Deriving,
    /// It has read the blocks up to `height`.
    Block {
        /// The last block read.
        height: u64,
        /// The node's last block.
        tip: u64,
    },
}

/// Why a round ended early.
enum Halt {
    /// The chain moved: a new round.
    Moved,
    Stop(ReadStop),
}

impl From<ReadStop> for Halt {
    fn from(stop: ReadStop) -> Self {
        Halt::Stop(stop)
    }
}

type Step<T> = Result<T, Halt>;

#[derive(Deserialize)]
struct Info {
    blocks: u64,
    bestblockhash: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Receive,
    Spend,
}

#[derive(Deserialize)]
struct Script {
    #[serde(deserialize_with = "script")]
    hex: ScriptBuf,
}

/// A transaction id.
#[derive(Clone, Copy, Deserialize)]
#[serde(try_from = "String")]
struct Id(Txid);

impl TryFrom<String> for Id {
    type Error = <Txid as std::str::FromStr>::Err;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse().map(Id)
    }
}

fn script<'de, D: Deserializer<'de>>(d: D) -> Result<ScriptBuf, D::Error> {
    ScriptBuf::from_hex(&String::deserialize(d)?).map_err(serde::de::Error::custom)
}

#[derive(Deserialize)]
struct Entry {
    #[serde(rename = "type")]
    kind: Kind,
    amount: Option<Box<RawValue>>,
    height: Option<u64>,
    txid: Option<Id>,
    vout: Option<u32>,
    output_spk: Option<Script>,
    spend_txid: Option<Id>,
    prevout_txid: Option<Id>,
    prevout_vout: Option<u32>,
    prevout_spk: Option<Script>,
}

#[derive(Deserialize)]
struct Activity {
    activity: Vec<Entry>,
}

#[derive(Deserialize)]
struct Header {
    time: u64,
    previousblockhash: Option<String>,
}

/// What `gettxout` says of an unspent output.
#[derive(Deserialize)]
pub(crate) struct TxOut {
    value: Box<RawValue>,
    #[serde(rename = "scriptPubKey")]
    script: Script,
    pub(crate) coinbase: bool,
}

impl TxOut {
    /// Whether it is the coin of `amount` to `script`.
    pub(crate) fn is(&self, amount: u64, script: Option<&ScriptBuf>) -> bool {
        sats(self.value.get()) == Some(amount) && script == Some(&self.script.hex)
    }
}

/// A receive: outpoint, amount, chain, index and height.
struct Receive {
    at: (Txid, u32),
    sats: u64,
    chain: usize,
    index: u32,
    height: Option<u64>,
}

/// A spend: outpoint, spending transaction and height.
struct Spend {
    at: (Txid, u32),
    by: Txid,
    height: Option<u64>,
}

struct Reader<'a> {
    ask: Ask<'a>,
}

/// `raw(<script hex>)`. By hand: a first reading asks this of each script for every 100 blocks,
/// and the script's own `LowerHex` takes ten times as long.
fn raw_text(script: &ScriptBuf) -> Value {
    let digit = |n: u8| char::from(if n < 10 { b'0' + n } else { b'a' + n - 10 });
    let bytes = script.as_bytes();
    let mut text = String::with_capacity(2 * bytes.len() + 5);
    text.push_str("raw(");
    for b in bytes {
        text.push(digit(b >> 4));
        text.push(digit(b & 15));
    }
    text.push(')');
    Value::String(text)
}

/// `raw` as a `T`.
pub(crate) fn parse<T: DeserializeOwned>(method: Method, raw: &RawValue) -> Result<T, ReadStop> {
    serde_json::from_str(raw.get()).map_err(|_| ReadStop::Unreadable(method))
}

impl Reader<'_> {
    fn call<T: DeserializeOwned>(&mut self, method: Method, params: Vec<Value>) -> Step<T> {
        match (self.ask)(method, params) {
            Ok(raw) => Ok(parse(method, &raw)?),
            Err(f) if not_in_chain(method, &f) => Err(Halt::Moved),
            Err(f) => Err(ReadStop::Ask(method, f).into()),
        }
    }

    fn info(&mut self) -> Step<Info> {
        self.call(Method::GetBlockchainInfo, vec![])
    }

    fn hash(&mut self, height: u64) -> Step<String> {
        self.call(Method::GetBlockHash, vec![json!(height)])
    }

    /// The blocks `first` to `last`.
    fn marks(&mut self, first: u64, last: u64) -> Step<Vec<Mark>> {
        let mut all = Vec::new();
        for height in first..=last {
            let hash = self.hash(height)?;
            all.push(Mark { height, hash });
        }
        Ok(all)
    }

    /// Whether `mark` is still in the chain of `tip` blocks.
    fn stands(&mut self, mark: Option<&Mark>, tip: u64) -> Step<bool> {
        let Some(mark) = mark.filter(|m| m.height <= tip) else {
            return Ok(false);
        };
        match self.hash(mark.height) {
            Ok(hash) => Ok(hash == mark.hash),
            Err(Halt::Moved) => Ok(false),
            Err(stop) => Err(stop),
        }
    }

    /// The payments to `scripts` in `blocks`, and in the mempool when `mempool`: all receives,
    /// then all spends. What is not ours is left out.
    fn activity(
        &mut self,
        state: &State,
        blocks: &[String],
        scripts: &[ScriptBuf],
        mempool: bool,
    ) -> Step<(Vec<Receive>, Vec<Spend>)> {
        let method = Method::GetDescriptorActivity;
        let bad = || Halt::Stop(ReadStop::Unreadable(method));
        let (mut receives, mut spends) = (Vec::new(), Vec::new());
        for part in scripts.chunks(SCRIPTS_PER_CALL) {
            let raws: Vec<Value> = part.iter().map(raw_text).collect();
            let params = vec![json!(blocks), Value::Array(raws), json!(mempool)];
            let answer: Activity = self.call(method, params)?;
            for e in answer.activity {
                match e.kind {
                    Kind::Receive => {
                        let script = e.output_spk.ok_or_else(bad)?.hex;
                        let Some(&(chain, index)) = state.by_script.get(&script) else {
                            continue;
                        };
                        let amount = e.amount.as_ref().and_then(|a| sats(a.get()));
                        receives.push(Receive {
                            at: e.txid.map(|t| t.0).zip(e.vout).ok_or_else(bad)?,
                            sats: amount.ok_or_else(bad)?,
                            chain,
                            index,
                            height: e.height,
                        });
                    }
                    Kind::Spend => {
                        let script = e.prevout_spk.ok_or_else(bad)?.hex;
                        if state.by_script.contains_key(&script) {
                            spends.push(Spend {
                                at: e
                                    .prevout_txid
                                    .map(|t| t.0)
                                    .zip(e.prevout_vout)
                                    .ok_or_else(bad)?,
                                by: e.spend_txid.ok_or_else(bad)?.0,
                                height: e.height,
                            });
                        }
                    }
                }
            }
        }
        Ok((receives, spends))
    }

    /// Read `blocks` into `state`, for `chains`; `also` is one more block of the chain that every
    /// call names. Scripts that a new receive makes necessary
    /// are asked for the same blocks.
    fn blocks(
        &mut self,
        state: &mut State,
        chains: &[usize],
        blocks: &[Mark],
        also: Option<&Mark>,
    ) -> Step<()> {
        let method = Method::GetDescriptorActivity;
        let also = also.filter(|m| !blocks.contains(m));
        let named: BTreeMap<u64, String> = (blocks.iter().chain(also))
            .map(|m| (m.height, m.hash.clone()))
            .collect();
        let hashes: Vec<String> = named.values().cloned().collect();
        let mut sent: BTreeMap<usize, usize> = chains.iter().map(|c| (*c, 0)).collect();
        let mut new_times = BTreeSet::new();
        let asked = |height: Option<u64>| {
            (height.filter(|h| named.contains_key(h))).ok_or(ReadStop::Unreadable(method))
        };
        loop {
            let want: Vec<(usize, usize)> = chains.iter().map(|c| (*c, state.needed(*c))).collect();
            let scripts = next_scripts(state, &want, &mut sent)?;
            if scripts.is_empty() {
                break;
            }
            let (receives, spends) = self.activity(state, &hashes, &scripts, false)?;
            for r in receives {
                let height = asked(r.height)?;
                state.raise(r.chain, r.index);
                state.coins.entry(r.at).or_insert_with(|| {
                    new_times.insert(height);
                    Coin {
                        sats: r.sats,
                        chain: r.chain,
                        index: r.index,
                        height,
                        time: 0,
                        coinbase: None,
                        spent: None,
                    }
                });
            }
            for s in spends {
                let height = asked(s.height)?;
                if let Some(coin) = state.coins.get_mut(&s.at) {
                    coin.spent = Some((s.by, height));
                }
            }
        }
        for height in new_times {
            let hash = named.get(&height).ok_or(ReadStop::Unreadable(method))?;
            let header: Header = self.call(Method::GetBlockHeader, vec![json!(hash)])?;
            for coin in state.coins.values_mut().filter(|c| c.height == height) {
                coin.time = header.time;
            }
        }
        Ok(())
    }
}

/// The scripts of each (chain, count) of `want` that `sent` does not count yet, derived when
/// they are not in memory; `sent` then counts them.
fn next_scripts(
    state: &mut State,
    want: &[(usize, usize)],
    sent: &mut BTreeMap<usize, usize>,
) -> Result<Vec<ScriptBuf>, ReadStop> {
    state.derive(want)?;
    let mut scripts = Vec::new();
    for &(chain, count) in want {
        let from = sent.entry(chain).or_default();
        if let Some(c) = state.chains.get(chain).filter(|_| *from < count) {
            scripts.extend(c.scripts.iter().take(count).skip(*from).cloned());
            *from = count;
        }
    }
    Ok(scripts)
}

/// Bring `wallet` up to the node's last block (SPEC_no_trace 4.3). What was read stays when it
/// ends early.
pub(crate) fn catch_up(
    ask: Ask<'_>,
    wallet: &LocalWallet,
    may_restart: bool,
    cancel: &AtomicBool,
    report: &mut dyn FnMut(ReadStep),
) -> Result<(), ReadStop> {
    let mut reader = Reader { ask };
    for _ in 0..ROUNDS {
        match round(&mut reader, wallet, may_restart, cancel, report) {
            Ok(()) => return Ok(()),
            Err(Halt::Moved) => {}
            Err(Halt::Stop(stop)) => return Err(stop),
        }
    }
    Err(ReadStop::Moving)
}

fn round(
    r: &mut Reader<'_>,
    wallet: &LocalWallet,
    may_restart: bool,
    cancel: &AtomicBool,
    report: &mut dyn FnMut(ReadStep),
) -> Step<()> {
    let mut state = wallet.state().ok_or(ReadStop::Cancelled)?;
    // 1. The node's last block.
    let Info {
        blocks: tip,
        bestblockhash: best,
    } = r.info()?;
    if tip < state.from || state.base.as_ref().is_some_and(|b| tip < b.height) {
        return Err(ReadStop::Behind.into());
    }
    // 2. Still the same chain?
    if state.top.is_some() && !r.stands(state.top.as_ref(), tip)? {
        if r.stands(state.base.as_ref(), tip)? {
            back_to_base(&mut state);
        } else if may_restart {
            state.again |= state.complete;
            state.forget_reading();
        } else {
            return Err(ReadStop::Restart.into());
        }
    }
    wallet.store(&state)?;
    // 3. The scripts.
    let every: Vec<usize> = (0..state.chains.len()).collect();
    let want: Vec<(usize, usize)> = every.iter().map(|c| (*c, state.needed(*c))).collect();
    let missing = |&(c, n): &(usize, usize)| {
        let have = state.chains.get(c).map_or(0, |c| c.scripts.len());
        n.saturating_sub(have)
    };
    if want.iter().map(missing).sum::<usize>() > REPORT_ABOVE {
        report(ReadStep::Deriving);
    }
    state.derive(&want)?;
    // 4. The blocks new chains still need.
    while let (Some(behind), Some(top)) = (state.behind.clone(), state.top.clone()) {
        if cancel.load(Ordering::SeqCst) {
            return Err(ReadStop::Cancelled.into());
        }
        let last = (behind.next + BATCH_BLOCKS - 1).min(top.height);
        let blocks = r.marks(behind.next, last)?;
        r.blocks(&mut state, &behind.chains, &blocks, Some(&top))?;
        if last == top.height {
            state.behind = None;
            state.owed = true;
        } else {
            state.behind = Some(Behind {
                next: last + 1,
                chains: behind.chains,
            });
        }
        wallet.store(&state)?;
        report(ReadStep::Block { height: last, tip });
    }
    // 5. The new blocks.
    loop {
        let first = state.top.as_ref().map_or(state.from, |t| t.height + 1);
        if first > tip {
            break;
        }
        if cancel.load(Ordering::SeqCst) {
            return Err(ReadStop::Cancelled.into());
        }
        let last = (first + BATCH_BLOCKS - 1).min(tip);
        let blocks = r.marks(first, last)?;
        if let Some((top, next)) = state.top.as_ref().zip(blocks.first()) {
            let header: Header = r.call(Method::GetBlockHeader, vec![json!(next.hash)])?;
            if header.previousblockhash.as_ref() != Some(&top.hash) {
                return Err(Halt::Moved);
            }
        }
        r.blocks(&mut state, &every, &blocks, None)?;
        let before = std::mem::replace(&mut state.top, blocks.last().cloned());
        if last - first + 1 == BATCH_BLOCKS && before.is_some() {
            state.base = before;
        }
        wallet.store(&state)?;
        report(ReadStep::Block { height: last, tip });
    }
    // 6. Which coins a block's reward paid, and whether Core knows each of them.
    let open: Vec<(Txid, u32)> = (state.coins.iter())
        .filter(|(_, c)| c.spent.is_none() && c.coinbase.is_none())
        .map(|(at, _)| *at)
        .collect();
    for at in open {
        let params = vec![json!(at.0.to_string()), json!(at.1), json!(false)];
        let found: Option<TxOut> = r.call(Method::GetTxOut, params)?;
        let out = found.ok_or(Halt::Moved)?;
        let Some(coin) = state.coins.get_mut(&at) else {
            continue;
        };
        let script =
            (state.chains.get(coin.chain)).and_then(|c| c.scripts.get(coin.index as usize));
        if !out.is(coin.sats, script) {
            return Err(ReadStop::CoinDiffers.into());
        }
        coin.coinbase = Some(out.coinbase);
    }
    wallet.store(&state)?;
    // 7. The mempool.
    let mut sent = BTreeMap::new();
    loop {
        let want: Vec<(usize, usize)> = every.iter().map(|c| (*c, state.needed(*c))).collect();
        if next_scripts(&mut state, &want, &mut sent)?.is_empty() {
            break;
        }
        // Each time with every script: the mempool can have changed.
        let all = next_scripts(&mut state, &want, &mut BTreeMap::new())?;
        let (receives, spends) = r.activity(&state, &[], &all, true)?;
        let mut mempool = Mempool::default();
        for r in receives {
            state.raise(r.chain, r.index);
            mempool.receives.insert(r.at, (r.sats, r.chain, r.index));
        }
        for s in spends {
            if state.coins.contains_key(&s.at) || mempool.receives.contains_key(&s.at) {
                mempool.spends.insert(s.at, s.by);
            }
        }
        state.mempool = mempool;
    }
    // 8. Still the block it began with?
    let now = r.info()?;
    if now.bestblockhash != best || state.top.as_ref().map(|t| &t.hash) != Some(&best) {
        return Err(Halt::Moved);
    }
    state.owed |= !state.complete;
    state.complete = true;
    let far = state
        .base
        .as_ref()
        .is_none_or(|b| b.height + 2 * STEP_BACK < tip);
    if tip >= state.from + STEP_BACK && far {
        let height = tip - STEP_BACK;
        state.base = Some(Mark {
            height,
            hash: r.hash(height)?,
        });
    }
    wallet.store(&state)?;
    Ok(())
}

/// `base` is the last block read: what came after it goes.
fn back_to_base(state: &mut State) {
    state.top = state.base.take();
    let last = state.top.as_ref().map_or(0, |t| t.height);
    state.coins.retain(|_, c| c.height <= last);
    for coin in state.coins.values_mut() {
        if coin
            .spent
            .as_ref()
            .is_some_and(|(_, height)| *height > last)
        {
            coin.spent = None;
        }
    }
    if state.behind.as_ref().is_some_and(|b| b.next > last) {
        state.behind = None;
        state.owed = true;
    }
}

/// Whether Core works out the same first address for each chain (SPEC_no_trace 4.2); the state
/// then says so, and is not asked again in this run.
pub(crate) fn same_addresses(ask: Ask<'_>, wallet: &LocalWallet) -> Result<bool, ReadStop> {
    let method = Method::DeriveAddresses;
    let mut state = wallet.state().ok_or(ReadStop::Cancelled)?;
    if state.checked {
        return Ok(true);
    }
    let want: Vec<(usize, usize)> = (0..state.chains.len()).map(|c| (c, 1)).collect();
    state.derive(&want)?;
    for chain in &state.chains {
        let params = vec![json!(chain.text), json!([0, 0])];
        let raw = ask(method, params).map_err(|f| ReadStop::Ask(method, f))?;
        let all: Vec<String> = parse(method, &raw)?;
        let first = all
            .first()
            .and_then(|a| a.parse::<Address<NetworkUnchecked>>().ok());
        let script = first.map(|a| a.assume_checked().script_pubkey());
        if script.is_none() || script.as_ref() != chain.scripts.first() {
            return Ok(false);
        }
    }
    state.checked = true;
    wallet.store(&state)?;
    Ok(true)
}
