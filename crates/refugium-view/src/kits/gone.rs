//! A kit that is gone, a broken seal and a kit in the wrong hands (spec 10): the lines.
//!
//! A line may begin `**Act today.**`: the words between the stars are bold, and part of the text.
//! A wallet is never left out without a word; what cannot be counted reads as the whole wallet.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{BTreeMap, BTreeSet};

use mr_codec::paths::LockKind;
use refugium_node::node::Tip;
use refugium_words::kits as kit_words;
use refugium_words::kits_care as words;
use refugium_words::kits_page as page_words;

use super::cover::{self, Facts, Way};
use super::page::{self, Seen};
use super::people::{self, Person};
use super::record::{GoneHow, Role, Where};
use super::{KitsModel, NodeView, seed_names};
use crate::dashboard::grid::GridRead;
use crate::saveload::format::Record;

/// The counted coins of the last read: one entry for each wallet of the card, each coin
/// (satoshis, confirmations). `None`: that wallet was not read. An empty list is a wallet that was
/// read and holds no coin; a list of another length says nothing about any wallet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    /// Amounts and confirmations by refuge.
    pub amounts: Vec<Option<Vec<(u64, u64)>>>,
    members: Vec<crate::dashboard::grid::GridWallet>,
}
impl From<Vec<Option<Vec<(u64, u64)>>>> for Held {
    fn from(amounts: Vec<Option<Vec<(u64, u64)>>>) -> Self {
        Self {
            amounts,
            members: vec![],
        }
    }
}
use crate::wallet::locked::{CoinAt, Locked, Opens};
mod locked;

/// What the last look at the node gave [The coins are in new wallets].
#[derive(Clone, Copy, Debug)]
pub enum Looked<'a> {
    /// No node is connected: the person's own Yes stands (spec 10.4).
    NoNode,
    /// A node, but not synced, or its read failed; the name of the node's state.
    Waits(&'a str),
    /// A synced node's read that holds every coin the node counts.
    Coins(&'a Held),
    /// A synced node's read that does not: what it placed, and Balance's own lines about the
    /// rest. Never stored on.
    Incomplete(&'a Held, &'a [String]),
}

/// What [The coins are in new wallets] may do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Moved {
    /// `moved` may be stored.
    Store,
    /// KP-86, one line for each wallet that still holds coins.
    Holds(Vec<String>),
    /// Nothing is known well enough: the reason.
    Unknown(Vec<String>),
}

const KP_81_WAIT: &str = "for <W> blocks (<d1> to <d2> days)";
const KP_82_MONTHS: &str = ", expected between <month year> and <month year>";
const KP_82_BLOCK: &str = "block <H>";

/// Whether the person's seed may be in wrong hands: a kit lost, or a `seals` entry with `ok`
/// false. Nothing once the coins are said to be in new wallets.
fn suspect(model: &KitsModel, at: &[usize]) -> bool {
    model.record().moved.is_none()
        && at.iter().filter_map(|&j| model.person_state(j)).any(|s| {
            s.gone.as_ref().is_some_and(|g| g.how == GoneHow::Lost) || s.seals.iter().any(|s| !s.ok)
        })
}

/// Every seat whose seed is counted with `me`'s, and the names of the other people counted.
fn counted(model: &KitsModel, me: &Person) -> (BTreeSet<u8>, Vec<String>) {
    let mut seats = me.seats();
    let mine = people::same_form(&me.name);
    let mut names: Vec<String> = Vec::new();
    let mut seen: Vec<String> = vec![mine];
    for i in 0..model.people().len() {
        let Some((other, at)) = page::one_name(model.people(), i) else {
            continue;
        };
        let form = people::same_form(&other.name);
        if seen.contains(&form) {
            continue;
        }
        seen.push(form);
        if suspect(model, &at) {
            seats.extend(other.seats());
            names.push(other.name);
        }
    }
    (seats, names)
}

/// The names of the people, each once, without the owner's.
fn not_the_owner(all: &[Person]) -> Vec<String> {
    let owners: Vec<String> = all
        .iter()
        .filter(|p| p.role == Role::Owner)
        .map(|p| people::same_form(&p.name))
        .collect();
    let mut out: Vec<(String, String)> = Vec::new();
    for p in all {
        let form = people::same_form(&p.name);
        if !owners.contains(&form) && !out.iter().any(|(f, _)| *f == form) {
            out.push((form, p.name.clone()));
        }
    }
    out.into_iter().map(|(_, n)| n).collect()
}

/// KP-75, without its two buttons.
pub fn kp_75(model: &KitsModel) -> String {
    words::KP_75.split(" [").next().unwrap_or_default().replace(
        "<names of every person but the owner>",
        &cover::and_list(&not_the_owner(model.people())),
    )
}

/// How soon a line has to be acted on: KP-80 first, KP-84 last.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Urgency {
    /// Who can sign could not be worked out: said before everything else.
    Unknown,
    Now,
    Rested,
    Later,
    Never,
}

/// How urgent a path the counted seeds sign alone is, and the value it is ranked by: the shorter
/// wait, or the lower block or date.
fn urgency(way: &Way) -> (Urgency, i64) {
    match (way.wait, way.until) {
        (_, Some((_, v))) if !way.reached => (Urgency::Later, v),
        (Some((kind, v)), _) => (
            Urgency::Rested,
            if kind == LockKind::Blocks {
                v.saturating_mul(600)
            } else {
                v.saturating_mul(512)
            },
        ),
        _ => (Urgency::Now, 0),
    }
}

/// The early end of the band a block height is expected in, as a time.
fn early(height: i64, tip: Tip) -> i64 {
    let at = mr_codec::eval::Tip {
        height: i64::try_from(tip.blocks).unwrap_or(0),
        time: i64::try_from(tip.mediantime).unwrap_or(0),
    };
    chrono::NaiveDate::parse_from_str(&mr_codec::tip::height_band(height, at).0, "%Y-%m-%d")
        .ok()
        .and_then(|d| d.and_hms_opt(0, 0, 0))
        .map_or(0, |d| d.and_utc().timestamp())
}

/// The order of two wallets that cannot be spent from yet. With a tip both are times. Without one
/// a height and a date cannot be compared: dates come first, each kind nearest first.
fn later_key(height: Option<i64>, date: Option<i64>, tip: Option<Tip>) -> (u8, i64) {
    match (tip, date) {
        (Some(tip), _) => {
            let height = height.map(|h| early(h, tip));
            (0, [height, date].into_iter().flatten().min().unwrap_or(0))
        }
        (None, Some(date)) => (0, date),
        (None, None) => (1, height.unwrap_or(0)),
    }
}

/// `3 May 2044`.
fn day_text(secs: i64) -> String {
    chrono::DateTime::from_timestamp(secs, 0)
        // not words: a chrono format.
        .map(|t| t.format("%-d %B %Y").to_string())
        .unwrap_or_default()
}

/// KP-81's `<amount>` and the sentence it adds.
fn at_risk(way: &Way, coins: Option<&[(u64, u64)]>, synced: bool) -> (String, bool) {
    if !synced {
        return (words::KP_81_NO_NODE.to_owned(), false);
    }
    let (Some((LockKind::Blocks, wait)), Some(coins)) = (way.wait, coins) else {
        return (words::KP_81_DAYS.to_owned(), false);
    };
    let wait = u64::try_from(wait).unwrap_or(0).max(1);
    let old = coins
        .iter()
        .filter(|(_, c)| *c >= wait)
        .fold(0u64, |a, (s, _)| a.saturating_add(*s));
    (
        crate::balance::sbtc(old),
        coins.iter().any(|(_, c)| *c < wait),
    )
}

/// One wallet's line, its `<w>` still to be named. `date` is a calendar date that may come before
/// the block of `way`.
fn line_of(way: &Way, date: Option<i64>, coins: Option<&[(u64, u64)]>, synced: bool) -> String {
    match urgency(way).0 {
        // `urgency` never gives `Unknown`; were it to, the strongest line is the safe one.
        Urgency::Unknown | Urgency::Now => words::KP_80.to_owned(),
        Urgency::Rested => {
            let wait = match way.wait {
                Some((LockKind::Blocks, v)) => {
                    format!("for {}", mr_codec::hot::blocks_wait_text(i128::from(v)))
                }
                Some((_, v)) => format!("for {}", page_words::ABOUT_DAYS)
                    .replace("<D>", &(i128::from(v) * 512 / 86_400).to_string()),
                None => String::new(),
            };
            let (amount, more) = at_risk(way, coins, synced);
            // The amount's own full stop, where it has one, ends the sentence.
            let amount = amount.strip_suffix('.').unwrap_or(&amount).to_owned();
            let mut line = words::KP_81
                .replace(KP_81_WAIT, &wait)
                .replace("<amount>", &amount);
            if more {
                line.push(' ');
                line.push_str(words::KP_81_MORE);
            }
            line
        }
        Urgency::Later | Urgency::Never => {
            let mut line = words::KP_82.to_owned();
            match way.until {
                Some((LockKind::Time, secs)) => {
                    line = line
                        .replace(KP_82_MONTHS, "")
                        .replace(KP_82_BLOCK, &day_text(secs));
                }
                Some((_, height)) => {
                    let block = mr_codec::tip::fmt_int(i128::from(height));
                    if let Some(date) = date {
                        let either = words::or_whichever_comes_first_2(day_text(date));
                        let with = if way.months.is_some() && synced {
                            format!("{KP_82_MONTHS}{either}")
                        } else {
                            words::or_whichever_comes_first(day_text(date))
                        };
                        line = line.replace(KP_82_MONTHS, &with);
                    }
                    match (&way.months, synced) {
                        (Some((a, b)), true) => {
                            line =
                                line.replacen("<month year>", a, 1)
                                    .replacen("<month year>", b, 1);
                        }
                        _ if date.is_none() => line = line.replace(KP_82_MONTHS, ""),
                        _ => {}
                    }
                    line = line.replace("<H>", &block);
                    if !synced {
                        line.push(' ');
                        line.push_str(words::KP_82_NO_NODE);
                    }
                }
                None => {}
            }
            line
        }
    }
}

/// The people's seats a `name` form holds, for the coalitions of KP-84.
fn others_of(all: &[Person], held: &BTreeSet<u8>) -> Vec<(String, BTreeSet<u8>)> {
    let mut out: Vec<(String, String, BTreeSet<u8>)> = Vec::new();
    for p in all {
        let form = people::same_form(&p.name);
        let seats: BTreeSet<u8> = p.seats().difference(held).copied().collect();
        if seats.is_empty() {
            continue;
        }
        match out.iter_mut().find(|(f, _, _)| *f == form) {
            Some((_, _, s)) => s.extend(seats),
            None => out.push((form, p.name.clone(), seats)),
        }
    }
    // Seats rising, as the cover's lines name people.
    out.sort_by_key(|(_, _, s)| s.first().copied());
    out.into_iter().map(|(_, n, s)| (n, s)).collect()
}

/// The next `k`-subset of `0..n` after `at`, rising; `false` when there is none.
fn next_subset(at: &mut [usize], n: usize) -> bool {
    let k = at.len();
    for i in (0..k).rev() {
        if at[i] < n - k + i {
            at[i] += 1;
            for j in i + 1..k {
                at[j] = at[j - 1] + 1;
            }
            return true;
        }
    }
    false
}

/// Who more has to sign: the fewest people with whom `signs` is true, and their names. With more
/// than four, one coalition that signs and that loses the power without any one of its people.
fn coalitions(n: usize, signs: &dyn Fn(&[usize]) -> bool) -> Vec<Vec<usize>> {
    for k in 1..=n.min(4) {
        let mut at: Vec<usize> = (0..k).collect();
        let mut found = Vec::new();
        loop {
            if signs(&at) {
                found.push(at.clone());
            }
            if !next_subset(&mut at, n) {
                break;
            }
        }
        if !found.is_empty() {
            return found;
        }
    }
    let mut all: Vec<usize> = (0..n).collect();
    if !signs(&all) {
        return Vec::new();
    }
    for i in (0..n).rev() {
        let fewer: Vec<usize> = all.iter().copied().filter(|&p| p != i).collect();
        if signs(&fewer) {
            all = fewer;
        }
    }
    vec![all]
}

/// KP-84 for wallet `k`, its `<w>` still to be named. An error: nobody listed can sign it, or the
/// card could not be worked out; never a reason to say nothing.
fn nothing_alone(seen: &Seen, k: usize, held: &BTreeSet<u8>, all: &[Person]) -> Result<String, ()> {
    let card =
        mr_codec::app::common::read_card(&seen.read.card, seen.read.network).map_err(drop)?;
    let shape = card.shape(k).map_err(drop)?;
    let seats = shape.seats();
    let epoch = *seen
        .read
        .wallets
        .get(k)
        .ok_or(())?
        .epoch
        .as_ref()
        .unwrap_or(&0);
    let paths = shape.evaluator().member_key_sets(epoch, 0).map_err(drop)?;
    let others = others_of(all, held);
    let failed = std::cell::Cell::new(false);
    let signs = |who: &[usize]| {
        let mut with = held.clone();
        for &p in who {
            with.extend(others[p].1.iter().copied());
        }
        let local: BTreeSet<u8> = (0..)
            .zip(&seats)
            .filter(|(_, seat)| with.contains(seat))
            .map(|(j, _)| j)
            .collect();
        // Only a path the counted seeds are on: "with more of them it can spend".
        paths
            .iter()
            .filter(|(path, _)| {
                path.keys
                    .iter()
                    .filter_map(|j| seats.get(usize::from(*j)))
                    .any(|seat| held.contains(seat))
            })
            .any(
                |(path, _)| match shape.evaluator().min_signers_within(0, path, &local) {
                    Ok(signers) => signers.is_some(),
                    Err(_) => {
                        failed.set(true);
                        false
                    }
                },
            )
    };
    let found = coalitions(others.len(), &signs);
    let first = found.first().filter(|_| !failed.get()).ok_or(())?;
    let size = first.len();
    let mut union: Vec<usize> = found.iter().flatten().copied().collect();
    union.sort_unstable();
    union.dedup();
    // "<k> of <names>" only when every k of them will do; else one set that does.
    let every = found.len() == cover::choose(union.len(), size);
    let names: Vec<String> = if every { &union } else { first }
        .iter()
        .map(|&p| others[p].0.clone())
        .collect();
    Ok(words::KP_84
        .replace("<k>", &cover::count_word(size))
        .replace("<names>", &cover::and_list(&names)))
}

/// Where a line stands: its urgency, then the order within it.
type Rank = (Urgency, u8, i64);

/// The blocks of 10.3 for the seats `held`, the most urgent first, equal lines joined.
fn blocks(
    seen: &Seen,
    held: &BTreeSet<u8>,
    all: &[Person],
    coins: Option<&Held>,
    tip: Option<Tip>,
) -> Vec<String> {
    let synced = tip.is_some();
    let coins = coins.filter(|c| synced && c.amounts.len() == seen.wallets.len());
    let mut lines: Vec<(Rank, String, Vec<String>)> = Vec::new();
    for (k, wallet) in seen.wallets.iter().enumerate() {
        if wallet.ways.iter().all(|w| w.spend.seats.is_disjoint(held)) {
            continue;
        }
        let own_coins = coins.and_then(|c| c.amounts.get(k)?.as_deref());
        let alone: Vec<&Way> = wallet.ways.iter().filter(|w| w.spend.alone(held)).collect();
        let (rank, line) = match alone.iter().min_by_key(|w| urgency(w)) {
            Some(first) => match urgency(first) {
                (Urgency::Later, _) => {
                    // The lowest block and the lowest date: either may come first.
                    let lowest = |time: bool| {
                        alone
                            .iter()
                            .filter_map(|w| Some((*w, w.until?)))
                            .filter(|(_, (kind, _))| (*kind == LockKind::Time) == time)
                            .min_by_key(|(_, (_, v))| *v)
                            .map(|(w, (_, v))| (w, v))
                    };
                    let (height, date) = (lowest(false), lowest(true));
                    let way = height.map_or(*first, |(w, _)| w);
                    let key = later_key(height.map(|(_, v)| v), date.map(|(_, v)| v), tip);
                    (
                        (Urgency::Later, key.0, key.1),
                        line_of(way, date.map(|(_, v)| v), own_coins, synced),
                    )
                }
                (rank, value) => ((rank, 0, value), line_of(first, None, own_coins, synced)),
            },
            None => match nothing_alone(seen, k, held, all) {
                Ok(line) => ((Urgency::Never, 0, 0), line),
                Err(()) => ((Urgency::Unknown, 0, 0), words::DANGER_UNKNOWN.to_owned()),
            },
        };
        let line = if wallet.locked() && rank.0 != Urgency::Unknown {
            locked::message(line, own_coins, locked::opening(coins, k, tip))
        } else {
            line
        };
        // A line that names an amount is that wallet's own, whatever the amount.
        let own = line.contains(crate::balance::amount::unit());
        match lines.iter_mut().find(|l| !own && l.1 == line) {
            Some(l) => {
                l.0 = l.0.min(rank);
                l.2.push(wallet.name.clone());
            }
            None => lines.push((rank, line, vec![wallet.name.clone()])),
        }
    }
    lines.sort_by_key(|l| l.0);
    lines
        .into_iter()
        .map(|(_, line, names)| line.replace("<w>", &cover::and_list(&names)))
        .collect()
}

/// The card read with the seats `held` asked about.
fn read(
    records: &[Record],
    model: &KitsModel,
    node: &NodeView,
    held: &BTreeSet<u8>,
) -> Option<Seen> {
    let mut seen = page::see(records, node, model.people(), std::slice::from_ref(held))?;
    // With no tip, a date the program's own clock has passed counts as come.
    if node.tip.is_none() {
        let now = i64::try_from(model.seams.clock.now_secs()).unwrap_or(i64::MAX);
        for way in seen.wallets.iter_mut().flat_map(|w| w.ways.iter_mut()) {
            if matches!(way.until, Some((LockKind::Time, date)) if date <= now) {
                way.reached = true;
            }
        }
    }
    Some(seen)
}

/// [`Held`] from a watched read: nothing for a read of another setup, and no entry's list for a
/// wallet the read has no member of.
pub fn held_of(model: &KitsModel, read: &GridRead) -> Option<Held> {
    if read.set_id != model.record().set {
        return None;
    }
    Some(Held {
        members: read.wallets.clone(),
        amounts: (0..model.read.wallets.len())
            .map(|k| {
                let mut members = read.wallets.iter().filter(|w| w.k == k).peekable();
                members.peek()?;
                Some(
                    members
                        .flat_map(|w| w.coins.iter().map(|c| (c.sats, c.confirmations)))
                        .collect(),
                )
            })
            .collect(),
    })
}

/// The coins the danger lines' amounts come from: [`held_of`] a complete read. Any other read
/// is not known.
pub fn amounts_of(model: &KitsModel, read: &GridRead) -> Option<Held> {
    held_of(model, read).filter(|_| read.complete)
}

/// The line for a card that cannot be read at all: it stands for every wallet.
fn unknown(model: &KitsModel) -> String {
    words::DANGER_UNKNOWN.replace("<w>", &cover::and_list(&model.read.names))
}

/// KP-87 when another person is counted, then the blocks of 10.3. `None`: there is no person
/// `i`.
pub fn danger_lines(
    records: &[Record],
    model: &KitsModel,
    i: usize,
    node: &NodeView,
    coins: Option<&Held>,
) -> Option<Vec<String>> {
    let (me, _) = page::one_name(model.people(), i)?;
    let (held, others) = counted(model, &me);
    let mut out = Vec::new();
    if !others.is_empty() {
        out.push(words::KP_87.replace("<names>", &cover::and_list(&others)));
    }
    match blocks_for(records, model, node, coins, &held, model.people()) {
        Some(blocks) => out.extend(blocks),
        None => out.push(unknown(model)),
    }
    Some(out)
}

/// The blocks of 10.3 for the seats `held`, with `people` as those who could sign with them.
pub fn blocks_for(
    records: &[Record],
    model: &KitsModel,
    node: &NodeView,
    coins: Option<&Held>,
    held: &BTreeSet<u8>,
    people: &[Person],
) -> Option<Vec<String>> {
    page::on_stack(|| {
        let seen = read(records, model, node, held)?;
        Some(blocks(&seen, held, people, coins, node.tip))
    })
}

/// KP-73 when the person's every seed was only with them.
fn all_brought(model: &KitsModel, me: &Person, at: &[usize]) -> Option<String> {
    let brought = |seat: u8| {
        at.iter()
            .filter_map(|&j| model.person_state(j))
            .any(|s| s.wheres.get(&seat) == Some(&Where::Person))
    };
    let seeds = cover::seeds_by_seat(me);
    if seeds.is_empty() || !seeds.iter().all(|s| brought(s.seat())) {
        return None;
    }
    let letters: Vec<char> = seeds.iter().map(|s| s.letter).collect();
    Some(
        words::KP_73
            .replace("SEED <L>", &seed_names(&letters))
            .replace("<name>", &me.name),
    )
}

/// What the person's page says of a gone kit or a seed that may be copied; empty when neither.
pub fn page_lines(
    records: &[Record],
    model: &KitsModel,
    i: usize,
    node: &NodeView,
    coins: Option<&Held>,
) -> Vec<String> {
    let Some((me, at)) = page::one_name(model.people(), i) else {
        return Vec::new();
    };
    let states: Vec<_> = at.iter().filter_map(|&j| model.person_state(j)).collect();
    let gone = states.iter().find_map(|s| s.gone.as_ref()).map(|g| g.how);
    let copied = states.iter().any(|s| s.seals.iter().any(|s| !s.ok));
    let named = |t: &str| t.replace("<name>", &me.name);
    if model.record().moved.is_some() {
        return match gone {
            Some(_) => vec![named(kit_words::KP_98)],
            None => Vec::new(),
        };
    }
    let mut out = Vec::new();
    let brought = all_brought(model, &me, &at);
    match gone {
        Some(GoneHow::Destroyed) => match &brought {
            Some(kp_73) => out.push(locked::append(
                kp_73.clone(),
                model,
                &me.seats(),
                coins,
                node.tip,
            )),
            None if copied => out.push(words::KP_74.to_owned()),
            None => return vec![words::KP_71.to_owned()],
        },
        Some(GoneHow::Lost) => out.push(named(words::KP_72)),
        None if copied => out.push(words::KP_76.to_owned()),
        None => return Vec::new(),
    }
    // Destroyed with the only plates, and nobody else ever had them: nothing more to say.
    if gone == Some(GoneHow::Destroyed) && !copied {
        return out;
    }
    out.extend(danger_lines(records, model, i, node, coins).unwrap_or_default());
    out.push(kp_75(model));
    out
}

/// KP-77 and KP-75: `other` got the kit of person `i`. `None`: the card could not be read.
pub fn somebody_else(
    records: &[Record],
    model: &KitsModel,
    i: usize,
    other: usize,
    node: &NodeView,
) -> Option<Vec<String>> {
    somebody_else_at(records, model, i, other, node, None)
}
/// KP-77 uses only the read already in hand when the question was answered.
pub fn somebody_else_at(
    records: &[Record],
    model: &KitsModel,
    i: usize,
    other: usize,
    node: &NodeView,
    coins: Option<&Held>,
) -> Option<Vec<String>> {
    let (me, _) = page::one_name(model.people(), i)?;
    let (them, _) = page::one_name(model.people(), other)?;
    let mut held = me.seats();
    held.extend(them.seats());
    let said = page::on_stack(|| {
        let seen = read(records, model, node, &held)?;
        // A path these seeds sign alone after a waiting time only: the time may have run while
        // the kit was in other hands, as KP-81 says of a lost one.
        let waits = seen
            .wallets
            .iter()
            .flat_map(|w| &w.ways)
            .any(|w| w.spend.alone(&held) && urgency(w).0 == Urgency::Rested);
        let facts = Facts {
            wallets: seen.wallets,
            people: model.people(),
            creator: page::creator(records),
        };
        let said = cover::said(&facts, &held, &BTreeMap::new());
        let now = waits || said.now.iter().any(|l| l.today);
        let mut lines: Vec<String> = Vec::new();
        for l in said.now.iter().chain(&said.later) {
            if !lines.contains(&l.text) {
                lines.push(l.text.clone());
            }
        }
        Some((lines.join(" "), now))
    });
    let Some((can, now)) = said else {
        return Some(vec![unknown(model), kp_75(model)]);
    };
    let line = words::KP_77
        .replace("<name>", &me.name)
        .replace("<other>", &them.name)
        .replace(
            "<CV lines for both people's seats together, Now first>.",
            &can,
        )
        .replace(
            "<CV lines for both people's seats together, Now first>",
            &can,
        );
    let line = if now { words::act_today(line) } else { line };
    Some(vec![
        locked::append(line, model, &held, coins, node.tip),
        kp_75(model),
    ])
}

/// The text of a refused [Make a new kit]: KP-73 or KP-74.
pub fn refused_new_kit(model: &KitsModel, i: usize, seed_only_with_them: bool) -> Option<String> {
    refused_new_kit_at(model, i, seed_only_with_them, None, None)
}
/// A replacement kit cannot be made. Include the opening of each affected refuge, if known.
pub fn refused_new_kit_at(
    model: &KitsModel,
    i: usize,
    seed_only_with_them: bool,
    coins: Option<&Held>,
    tip: Option<Tip>,
) -> Option<String> {
    let (me, at) = page::one_name(model.people(), i)?;
    if seed_only_with_them {
        all_brought(model, &me, &at).map(|s| locked::append(s, model, &me.seats(), coins, tip))
    } else {
        Some(words::KP_74.to_owned())
    }
}

/// The verdict after the payments out: `listunspent` leaves out the coins that a payment with 0
/// confirmations spends, so `moved` is not stored while there is one, or while that is not known.
pub fn settled(verdict: Moved, unconfirmed_out: Option<bool>) -> Moved {
    match (verdict, unconfirmed_out) {
        (Moved::Store, Some(true)) => Moved::Unknown(vec![words::KP_85_UNCONFIRMED.to_owned()]),
        (Moved::Store, None) => Moved::Unknown(vec![page_words::FAILED.to_owned()]),
        (other, _) => other,
    }
}

/// What [The coins are in new wallets] may do, after the person's Yes (spec 10.4).
pub fn still_held(
    records: &[Record],
    model: &KitsModel,
    node: &NodeView,
    looked: Looked<'_>,
) -> Moved {
    let failed = || Moved::Unknown(vec![page_words::FAILED.to_owned()]);
    let (coins, rest) = match looked {
        Looked::NoNode => return Moved::Store,
        // A synced node whose read failed: there is no state to wait for.
        Looked::Waits("Synced") => return failed(),
        Looked::Waits(state) => {
            return Moved::Unknown(vec![kit_words::KP_55.replace("<state>", state)]);
        }
        Looked::Coins(coins) => (coins, None),
        Looked::Incomplete(coins, rest) => (coins, Some(rest)),
    };
    let Some(titles) =
        page::on_stack(|| read(records, model, node, &BTreeSet::new()).map(|s| s.titles))
    else {
        return failed();
    };
    if node.tip.is_none() || coins.amounts.len() != titles.len() {
        return failed();
    }
    let mut lines = Vec::new();
    for (title, wallet) in titles.iter().zip(&coins.amounts) {
        let Some(wallet) = wallet else {
            // An incomplete read is refused below in any case; the wallets with coins are said.
            if rest.is_some() {
                continue;
            }
            return failed();
        };
        let sum = wallet.iter().fold(0u64, |a, (s, _)| a.saturating_add(*s));
        if sum == 0 {
            continue;
        }
        if title.is_empty() {
            return failed();
        }
        lines.push(
            words::KP_86
                .replace("<w>", title)
                .replace("<amount>", &crate::balance::sbtc(sum)),
        );
    }
    if !lines.is_empty() {
        return Moved::Holds(lines);
    }
    match rest {
        None => Moved::Store,
        Some([]) => failed(),
        Some(rest) => Moved::Unknown(rest.to_vec()),
    }
}

/// KP-76a, without its buttons.
pub fn question(model: &KitsModel, i: usize) -> Option<String> {
    let (me, _) = page::one_name(model.people(), i)?;
    let text = if me.seeds.len() > 1 {
        words::KP_76A_SEVERAL
    } else {
        words::KP_76A
    };
    Some(
        text.split(" [")
            .next()
            .unwrap_or_default()
            .replace("<name>", &me.name),
    )
}

/// Whether the person's seed may be copied: the broken seal then goes straight to KP-76.
pub fn copied(model: &KitsModel, i: usize) -> bool {
    page::one_name(model.people(), i).is_some_and(|(_, at)| {
        at.iter()
            .filter_map(|&j| model.person_state(j))
            .any(|s| s.seals.iter().any(|s| !s.ok))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A date that comes before a height is said first; a height never wins for being a smaller
    /// number.
    #[test]
    fn kits_later_order_is_one_scale() {
        let tip = Tip {
            blocks: 331_300,
            mediantime: 1_797_805_524,
        };
        let soon = later_key(None, Some(1_800_000_000), Some(tip));
        let far = later_key(Some(1_260_000), None, Some(tip));
        assert!(soon < far, "{soon:?} {far:?}");
        // Without a tip a date and a height cannot be compared: dates first.
        assert!(later_key(None, Some(4_000_000_000), None) < later_key(Some(400_000), None, None));
    }

    #[test]
    fn kits_coalitions_are_fewest_first() {
        assert_eq!(
            coalitions(3, &|w| w.len() >= 2),
            vec![vec![0, 1], vec![0, 2], vec![1, 2]]
        );
        // Past four, one set that signs and needs every one of its people.
        assert_eq!(
            coalitions(7, &|w| w.len() >= 6),
            vec![vec![0, 1, 2, 3, 4, 5]]
        );
        assert!(coalitions(3, &|_| false).is_empty());
    }
}
