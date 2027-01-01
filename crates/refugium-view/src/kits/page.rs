//! The page builder (spec 8.1, 8.5, 8.6): the kit runs inside the program on every wallet, and
//! only then is one HTML file made from the public kit. The person's page needs the item's
//! records and the tip of the one Balance read made at the press; the model keeps neither.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use mr_codec::api::{self, ScriptedIo};
use mr_codec::app::member::MemberForm;
use mr_codec::app::request::{GuardRequest, MemberRequest, TipRequest};
use mr_codec::seatcheck::{self, SeatCheckArg};
use refugium_node::node::Tip;
use refugium_words::kits as words;
use refugium_words::kits_page as pages;

use super::cover::{self, Facts, Holder, InBox, WalletFacts, Way};
use super::paths::{Kind, Spend};
use super::people::{self, Person};
use super::record::{Role, Where};
use super::request::{self, WriteError};
use super::{KitsModel, NodeView, Read};
use crate::balance::FirstEpoch;
use crate::balance::receive::{self, RealAddressApi};
use crate::field_guard;
use crate::restore::check::{Inputs, prepared};
use crate::saveload::format::{KIND_KIT_NOTES, Record};

/// What one press brings: the node as the Balance read found it, and the build's address.
#[derive(Clone, Copy, Debug)]
pub struct Press<'a> {
    /// The node and its tip.
    pub node: &'a NodeView,
    /// [`super::DOWNLOAD_ADDRESS`].
    pub address: Option<&'a str>,
    /// Whether this is a release build.
    pub release: bool,
}

/// What a person's kit holds and what their page says to type: public text only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kit {
    /// The card's strings.
    pub card: Vec<String>,
    /// The card digest.
    pub digest: String,
    /// The key of every seat that is not the person's, by seat: its codes.
    pub keys: Vec<(u8, Vec<String>)>,
    /// The person's own `seat key:` lines.
    pub own: Vec<String>,
    /// Every check number, the own ones too.
    pub checks: Vec<String>,
}

/// One call of the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    /// `verify`.
    Verify,
    /// `address`, index 0 of the epoch in use.
    Address,
    /// `member`.
    Member,
    /// `member --for-spend`.
    MemberForSpend,
    /// `export`.
    Export,
}

/// One call on one wallet: `mr`'s first line when it refuses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ran {
    /// The wallet's place on the card.
    pub wallet: usize,
    /// The call.
    pub call: Call,
    /// `None`: it passed.
    pub refusal: Option<String>,
}

/// Why no page was made; each holds the text shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoPage {
    /// KP-55: no synced node.
    Waits(String),
    /// KP-54, once for each path without steps.
    Unwritten(Vec<String>),
    /// KP-50a.
    DoesNotOpen(String),
    /// KP-53: a release build without a download address.
    NoAddress(String),
    /// A square of the page cannot be drawn (spec 8.1).
    NoSquare(String),
    /// The page could not be made, with a synced node (spec 8.1).
    Failed(String),
}

/// KP-50a, `line` as `mr` said it: its full stop is left out, the sentence goes on after it.
pub fn does_not_open(name: &str, wallet: &str, line: &str) -> NoPage {
    NoPage::DoesNotOpen(
        words::KP_50A
            .replace("<name>", name)
            .replace("<wallet>", wallet)
            .replace("<mr's first line>", line.trim_end_matches('.')),
    )
}

/// A page that was made and not yet saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// KP-50, or for the box's page KP-13 once for each card that is not there.
    pub said: Vec<String>,
    /// The file's name.
    pub file: String,
    /// The cover's paragraphs.
    pub cover: Vec<String>,
    /// The plate table's rows: piece, what the steel says, what it is, check number.
    pub table: Vec<[String; 4]>,
    /// The text of each square.
    pub squares: Vec<String>,
    /// The whole file.
    pub html: String,
    /// The names somebody typed that the page can print: the people's, the wallets', and every
    /// name of `mr`'s notes.
    pub names: Vec<String>,
    /// The box's seeds not checked when the box's page was made, as (letter, first seat), seats
    /// rising; empty on a person's page.
    pub unchecked: Vec<(char, u8)>,
}

impl Page {
    /// What the maker is told while a seed of the box is not checked.
    pub fn make_again(&self) -> Option<String> {
        let line = match self.unchecked.len() {
            0 => return None,
            1 => pages::MAKE_AGAIN_ONE,
            _ => pages::MAKE_AGAIN,
        };
        Some(line.replace("<seeds>", &cover::seeds_said(&self.unchecked)))
    }

    /// Write the file into `dir` under its own name.
    pub fn save(&self, dir: &Path) -> Result<PathBuf, WriteError> {
        let path = dir.join(&self.file);
        self.save_to(&path)?;
        Ok(path)
    }

    /// Write the file at `path`, replacing one that is there (the window asks first). Refused,
    /// with nothing written, when its text or a square holds what looks like a seed.
    pub fn save_to(&self, path: &Path) -> Result<(), WriteError> {
        // A name is held to the rule of every field. The page's own sentences and tables are
        // not: with a person called Grace or Will they hold six list words in a row. There only
        // a whole phrase counts.
        let secret = |text: &str| {
            field_guard::check_private_key(text).is_err() || field_guard::holds_phrase(text) || {
                let mut joined = zeroize::Zeroizing::new(String::with_capacity(text.len()));
                joined.extend(text.chars().filter(|c| !c.is_whitespace()));
                request::holds_seed(&joined)
            }
        };
        // Each text node alone: joined labels could make a phrase of public text.
        if request::holds_seed(&self.html)
            || self.names.iter().any(|n| field_guard::check(n).is_err())
            || self
                .html
                .split('<')
                .map(|p| p.split_once('>').map_or(p, |(_, body)| body))
                .any(|body| secret(&unescape(body)))
            || self.squares.iter().any(|s| secret(s))
        {
            return Err(WriteError::Secret);
        }
        crate::saveload::file::write_private(path, self.html.as_bytes()).map_err(WriteError::Io)
    }
}

/// `f` on a thread with the stack `mr`'s calls need.
pub(crate) fn on_stack<T: Send>(f: impl FnOnce() -> Option<T> + Send) -> Option<T> {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(scope, f)
            .ok()
            .and_then(|h| h.join().ok())
            .flatten()
    })
}

/// The check numbers the item holds: its own entries, then the kit notes'.
fn check_values(records: &[Record], set: &str) -> Vec<SeatCheckArg> {
    let mut entries = crate::restore::RestoreModel::new();
    if !entries.from_setup(records) {
        return Vec::new();
    }
    let lines: Vec<String> = super::text_of(records, KIND_KIT_NOTES)
        .flat_map(|n| n.lines().map(str::to_owned))
        .collect();
    let mut values = entries.seat_check_values();
    values.extend(
        crate::create::finish::seat_checks(&lines, set)
            .iter()
            .filter_map(|v| seatcheck::parse(v).ok()),
    );
    values
}

/// Person `i` with every seed their name holds, and the places of those entries: one name is one
/// person (ruling 85), also where `mr`'s notes give a name one kit for each of two parts.
pub(super) fn one_name(people: &[Person], i: usize) -> Option<(Person, Vec<usize>)> {
    let mut person = people.get(i)?.clone();
    let form = people::same_form(&person.name);
    let at: Vec<usize> = (0..people.len())
        .filter(|&j| people::same_form(&people[j].name) == form)
        .collect();
    for &j in at.iter().filter(|&&j| j != i) {
        let other = &people[j];
        person.seeds.extend(other.seeds.iter().cloned());
        if other.role == Role::Owner || person.role == Role::Heir && other.role == Role::CoSigner {
            person.role = other.role;
        }
    }
    person.seeds.sort_by_key(super::people::Seed::seat);
    Some((person, at))
}

/// The creator as `mr`'s notes name them, for a creator who holds no seed.
pub(super) fn creator(records: &[Record]) -> String {
    super::text_of(records, KIND_KIT_NOTES)
        .flat_map(str::lines)
        .find_map(|l| l.strip_prefix("kit ")?.strip_suffix(" (creator):"))
        .unwrap_or_default()
        .to_owned()
}

/// The kit of person `i`.
pub fn kit_of(records: &[Record], model: &KitsModel, i: usize) -> Option<Kit> {
    let (person, _) = one_name(model.people(), i)?;
    let cards = model.cards(i);
    let mine = person.seats();
    on_stack(|| {
        let read = super::read_item(records, &NodeView::default())?;
        let set_id = mr_codec::app::common::read_card(&read.card, read.network)
            .ok()?
            .set_id();
        let values = check_values(records, &read.set);
        let checks = (0..read.letters.len())
            .filter_map(|s| u8::try_from(s).ok())
            .filter_map(|seat| {
                values
                    .iter()
                    .filter(|v| v.seat == u32::from(seat))
                    .find(|v| {
                        super::checked_seats(
                            std::slice::from_ref(*v),
                            set_id.as_bytes(),
                            &read.set,
                            read.letters.len(),
                            &read.keys,
                        )
                        .contains(&seat)
                    })
                    .map(|v| format!("{}:@{seat}={}", read.set, v.check))
            })
            .collect();
        let own = person
            .seats()
            .iter()
            .filter_map(|&seat| {
                let key = read.keys.get(&seat)?;
                let letter = read.letters.get(usize::from(seat))?;
                Some(mr_codec::seatkey::line_text(
                    seat,
                    &format!("letter {letter}"),
                    &format!("m/{}", key.path),
                    &key.xpub,
                    key.fingerprint,
                ))
            })
            .collect();
        Some(Kit {
            card: read.card.clone(),
            digest: read.digest.clone(),
            keys: cards
                .iter()
                .filter_map(|c| Some((c.seat?, c.strings.clone())))
                .filter(|(seat, _)| !mine.contains(seat))
                .collect(),
            own,
            checks,
        })
    })
}

/// The kit as `mr` is given it, its own key lines made plates; `mr`'s refusal otherwise.
fn inputs(kit: &Kit, network: api::Network) -> Result<Inputs, String> {
    let mut keys: Vec<String> = kit.keys.iter().map(|(_, k)| k.join(" ")).collect();
    keys.extend(kit.own.iter().cloned());
    prepared(
        Inputs {
            card: kit.card.clone(),
            digest: Some(kit.digest.clone()),
            keys,
            seat_checks: kit
                .checks
                .iter()
                .filter_map(|c| seatcheck::parse(c).ok())
                .collect(),
        },
        network,
    )
}

fn first_line(text: &str) -> String {
    let line = text.lines().next().unwrap_or_default().trim();
    line.strip_prefix("mr: ").unwrap_or(line).to_owned()
}

/// `mr`'s first line when a call did not answer 0.
pub(crate) fn refusal<T>(o: &api::Outcome<T>) -> Option<String> {
    match &o.result {
        Ok((0, _)) => None,
        Ok((code, _)) => {
            let err = o.stderr();
            let line = err.lines().find(|l| l.starts_with("mr: "));
            Some(line.map_or_else(|| pages::exit_code(code), first_line))
        }
        Err(f) => Some(first_line(&f.message)),
    }
}

/// One `mr member` call for wallet `k`, epoch `e`, slot `s`; Restore's policies are made here too, so
/// that they and the page's cannot differ.
pub(crate) fn member(
    inputs: &Inputs,
    network: api::Network,
    (k, e, s): (usize, u64, usize),
    tip: Tip,
    form: MemberForm,
    for_spend: bool,
) -> api::Outcome<Option<mr_codec::app::member::RegistrationPolicy>> {
    // As `address`: with no epoch that takes deposits any more, the keys still open the wallet.
    let first = crate::balance::first_epoch(
        &inputs.card,
        k,
        crate::epoch::LEAD_DAYS,
        network,
        tip,
        &RealAddressApi,
    );
    let req = MemberRequest {
        card: inputs.card.clone(),
        epoch: e,
        shape: (k > 0).then_some(k),
        slot: s,
        keys: inputs.keys(),
        seat_checks: inputs.seat_checks(),
        tip: TipRequest {
            height: u32::try_from(tip.blocks).unwrap_or(0),
            time: u32::try_from(tip.mediantime).unwrap_or(0),
            accept_tip: false,
        },
        guards: GuardRequest {
            min_lead: crate::epoch::LEAD_DAYS,
            accept_deadline: first == FirstEpoch::None,
            ..GuardRequest::default()
        },
        ..MemberRequest::default()
    };
    let mut report = mr_codec::app::common::Report::default();
    let result = mr_codec::app::member::run(
        &req,
        form,
        for_spend,
        network,
        &mut report,
        &mut ScriptedIo::new(""),
    );
    api::Outcome { report, result }
}

/// `mr address`'s refusal for wallet `k` at epoch `e`.
fn address(
    inputs: &Inputs,
    network: api::Network,
    (k, e): (usize, u64),
    tip: Tip,
) -> Option<String> {
    let first = crate::balance::first_epoch(
        &inputs.card,
        k,
        crate::epoch::LEAD_DAYS,
        network,
        tip,
        &RealAddressApi,
    );
    let Some(req) = receive::request(inputs, (k, e), 0, tip, first == FirstEpoch::None) else {
        return Some(refugium_words::balance::THE_TIP_IS_OUT_OF_RANGE.to_owned());
    };
    refusal(&api::address(req, network, &mut ScriptedIo::new("")))
}

/// Every call of the run, on every wallet, at each wallet's epoch.
fn calls(kit: &Kit, network: api::Network, epochs: &[u64], tip: Tip) -> Vec<Ran> {
    let prepared = inputs(kit, network);
    let card_wide = prepared.as_ref().map(|i| {
        let verify = refusal(&api::verify(
            i.verify_request(),
            network,
            &mut ScriptedIo::new(""),
        ));
        let export = refusal(&api::export(
            i.export_request(tip),
            network,
            &mut ScriptedIo::new(""),
        ));
        (verify, export)
    });
    let mut out = Vec::new();
    for (wallet, &e) in epochs.iter().enumerate() {
        let results: [(Call, Option<String>); 5] = match (&prepared, &card_wide) {
            (Ok(i), Ok((verify, export))) => [
                (Call::Verify, verify.clone()),
                (Call::Address, address(i, network, (wallet, e), tip)),
                (
                    Call::Member,
                    refusal(&member(
                        i,
                        network,
                        (wallet, e, 0),
                        tip,
                        MemberForm::Descriptor,
                        false,
                    )),
                ),
                (
                    Call::MemberForSpend,
                    refusal(&member(
                        i,
                        network,
                        (wallet, e, 0),
                        tip,
                        MemberForm::Descriptor,
                        true,
                    )),
                ),
                (Call::Export, export.clone()),
            ],
            _ => {
                let line = prepared.as_ref().err().map(|e| first_line(e));
                [
                    Call::Verify,
                    Call::Address,
                    Call::Member,
                    Call::MemberForSpend,
                    Call::Export,
                ]
                .map(|c| (c, line.clone()))
            }
        };
        out.extend(results.into_iter().map(|(call, refusal)| Ran {
            wallet,
            call,
            refusal,
        }));
    }
    out
}

/// The run of 8.1 alone, at the tip of the press (nothing without one).
pub fn check_kit(records: &[Record], kit: &Kit, node: &NodeView) -> Vec<Ran> {
    on_stack(|| {
        let tip = node.tip?;
        let read = super::read_item(records, node)?;
        let epochs: Vec<u64> = read
            .wallets
            .iter()
            .map(|w| w.epoch.clone().unwrap_or(0))
            .collect();
        Some(calls(kit, read.network, &epochs, tip))
    })
    .unwrap_or_default()
}

/// `mr address`'s refusal for one wallet of the kit at one epoch.
pub fn address_refusal(
    records: &[Record],
    kit: &Kit,
    node: &NodeView,
    wallet: usize,
    epoch: u64,
) -> Option<String> {
    on_stack(|| {
        let tip = node.tip?;
        let network = super::read_item(records, node)?.network;
        match inputs(kit, network) {
            Ok(i) => Some(address(&i, network, (wallet, epoch), tip)),
            Err(e) => Some(Some(e)),
        }
    })
    .flatten()
}

/// `2043-09-29` as `September 2043`.
fn month(date: &str) -> String {
    chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")
        // not words: a chrono format.
        .map(|d| d.format("%B %Y").to_string())
        .unwrap_or_else(|_| date.to_owned())
}

/// What the builder reads of the card for one press.
pub(super) struct Seen {
    pub(super) read: Read,
    pub(super) wallets: Vec<WalletFacts>,
    /// Each wallet's title part, as Balance shows it.
    pub(super) titles: Vec<String>,
    /// Each wallet's epochs that count: those with a coin and the one in use.
    epochs: Vec<BTreeSet<u64>>,
}

/// The wallets with their locks at the lowest block over the epochs that count.
pub(super) fn see(
    records: &[Record],
    node: &NodeView,
    people: &[Person],
    extra: &[BTreeSet<u8>],
) -> Option<Seen> {
    let mut read = super::read_item(records, node)?;
    let mut asked = super::paths::asked(people);
    asked.extend_from_slice(extra);
    super::ask_over(&mut read, &asked);
    let decoded = mr_codec::app::common::read_card(&read.card, read.network).ok()?;
    let notes: String = super::text_of(records, KIND_KIT_NOTES)
        .collect::<Vec<_>>()
        .join("\n");
    let mut shape_words = Vec::new();
    for k in 0..decoded.shape_count() {
        let shape = decoded.shape(k).ok()?;
        shape_words.push(crate::balance::title::shape_words(shape.evaluator(), false));
    }
    let titles = crate::balance::title::refuge_titles(
        &crate::balance::title::kit_note_names(&notes, decoded.shape_count()),
        &shape_words,
    );
    let mut wallets = Vec::new();
    let mut epochs = Vec::new();
    for (k, wallet) in read.wallets.iter().enumerate() {
        let shape = decoded.shape(k).ok()?;
        let seats = shape.seats();
        let in_use = *wallet.epoch.as_ref().unwrap_or(&0);
        let mut count: BTreeSet<u64> = match (&node.tip, &node.coins) {
            (None, _) => BTreeSet::new(),
            (Some(_), Some(coins)) => coins.get(k).cloned().unwrap_or_default(),
            (Some(_), None) => (0..=in_use).collect(),
        };
        count.insert(if node.tip.is_some() { in_use } else { 0 });
        let mut at: Vec<Vec<Spend>> = Vec::new();
        for &e in &count {
            at.push(
                shape
                    .evaluator()
                    .member_key_sets(e, 0)
                    .ok()?
                    .iter()
                    .map(|(p, q)| Spend::new(p, q, &seats))
                    .collect(),
            );
        }
        let ways = wallet
            .paths
            .iter()
            .enumerate()
            .map(|(i, spend)| way(spend, i, &at, node.tip))
            .collect();
        wallets.push(WalletFacts {
            tip: node.tip,
            name: titles.get(k).cloned().unwrap_or_default(),
            ways,
            taproot: wallet.taproot,
        });
        epochs.push(count);
    }
    Some(Seen {
        read,
        wallets,
        titles,
        epochs,
    })
}

/// One path as the lines say it: of two locks of one kind the later, and the block or date the
/// lowest over `at`.
fn way(spend: &Spend, i: usize, at: &[Vec<Spend>], tip: Option<Tip>) -> Way {
    use mr_codec::paths::LockKind;
    let relative = |k: LockKind| matches!(k, LockKind::Blocks | LockKind::Seconds);
    let wait = spend
        .locks
        .iter()
        .copied()
        .filter(|(k, _)| relative(*k))
        .max_by_key(|(_, v)| *v);
    let each = at.iter().filter_map(|paths| {
        paths
            .get(i)?
            .locks
            .iter()
            .copied()
            .filter(|(k, _)| !relative(*k))
            .max_by_key(|(_, v)| *v)
    });
    let until = each.clone().min_by_key(|(_, v)| *v);
    let raw_reached = |(kind, value): (LockKind, i64)| {
        tip.is_some_and(|t| {
            let now = if kind == LockKind::Time {
                t.mediantime
            } else {
                t.blocks
            };
            i64::try_from(now).is_ok_and(|now| {
                if kind == LockKind::Time {
                    now > value
                } else {
                    now >= value
                }
            })
        })
    };
    let reached = |(kind, value): (LockKind, i64)| {
        if kind == LockKind::Time {
            tip.is_some_and(|t| {
                t.mediantime
                    > crate::send::timing::midnight(u64::try_from(value).unwrap_or_default())
            })
        } else {
            raw_reached((kind, value))
        }
    };
    let months = |until: Option<(LockKind, i64)>| match (until, tip) {
        (Some((LockKind::Height, height)), Some(t)) => {
            let at = mr_codec::eval::Tip {
                height: i64::try_from(t.blocks).unwrap_or(0),
                time: i64::try_from(t.mediantime).unwrap_or(0),
            };
            let (a, b) = mr_codec::tip::height_band(height, at);
            Some((month(&a), month(&b)))
        }
        _ => None,
    };
    let newer = each
        .max_by_key(|(_, v)| *v)
        .filter(|last| Some(*last) != until && !reached(*last))
        .map(|last| (last, months(Some(last))));
    Way {
        spend: spend.clone(),
        wait,
        until,
        months: months(until),
        reached: until.is_some_and(reached),
        raw_reached: until.is_some_and(raw_reached),
        newer,
    }
}

/// KP-54, once for each path of the person that has no steps.
fn unwritten_texts(facts: &Facts<'_>, person: &Person) -> Vec<String> {
    let own = person.seats();
    let mut out = Vec::new();
    for (k, kinds) in facts.kinds(&own).iter().enumerate() {
        for (i, kind) in kinds {
            if *kind != Kind::Unwritten {
                continue;
            }
            let line = facts
                .wallets
                .get(k)
                .and_then(|w| w.ways.get(*i))
                .and_then(|way| cover::bare_line(facts, k, way, &own));
            if let Some(line) = line {
                out.push(
                    words::KP_54
                        .replace("<name>", &person.name)
                        .replace("<the CV line of that path, with its full stop>", &line),
                );
            }
        }
    }
    out
}

/// KP-54 as the person's page shows it from the first opening, before anything is cut. With no
/// synced node the block is epoch 0's and the months are left out.
pub fn unwritten(records: &[Record], model: &KitsModel, i: usize, node: &NodeView) -> Vec<String> {
    let Some((person, _)) = one_name(model.people(), i) else {
        return Vec::new();
    };
    on_stack(|| {
        let seen = see(records, node, model.people(), &[])?;
        let facts = Facts {
            wallets: seen.wallets,
            people: model.people(),
            creator: creator(records),
        };
        Some(unwritten_texts(&facts, &person))
    })
    .unwrap_or_default()
}

/// The blocks of one person in `mr`'s kit notes, unchanged: a name with two parts has two.
fn kit_block(records: &[Record], name: &str, set: &str) -> Option<String> {
    let form = people::same_form(name);
    // Notes of another card's set are no notes.
    // not words: matched with a line of mr's kit notes.
    let ours = format!("set id {set}");
    for notes in super::text_of(records, KIND_KIT_NOTES) {
        let mut block: Vec<&str> = Vec::new();
        let mut inside = false;
        for line in notes.lines() {
            if !line.is_empty() && !line.starts_with(char::is_whitespace) {
                inside = line
                    .strip_prefix("kit ")
                    .and_then(|r| r.strip_suffix("):"))
                    .and_then(|r| r.rsplit_once(" ("))
                    .is_some_and(|(n, _)| people::same_form(n) == form);
            }
            if inside {
                block.push(line);
            }
        }
        while block.last().is_some_and(|l| l.trim().is_empty()) {
            block.pop();
        }
        if block.iter().any(|l| l.trim() == ours) {
            return Some(block.join("\n") + "\n");
        }
    }
    None
}

/// Copies travel with the kit. Only the original backups get separation advice.
struct PlateLines {
    kit: Option<String>,
    originals: Vec<String>,
}

fn plate_lines(person: &Person, notes: Option<&str>, brought: &BTreeSet<u8>) -> PlateLines {
    use crate::create::menu::separation_line;
    let ordered = cover::seeds_by_seat(person);
    let mut has_root = false;
    // kit_block has already selected this person and set. Keep roles separate
    // even when two roles share the same printed name.
    let mut groups = Vec::<(&str, BTreeSet<char>, bool)>::new();
    let mut role = None;
    for line in notes.unwrap_or_default().lines() {
        if line.starts_with("kit ") {
            role = line
                .strip_suffix("):")
                .and_then(|s| s.rsplit_once(" ("))
                .map(|(_, r)| r)
                .filter(|r| matches!(*r, "creator" | "co-signer" | "heir" | "executor"));
            continue;
        }
        let Some(name) = role else { continue };
        let i = groups.iter().position(|g| g.0 == name).unwrap_or_else(|| {
            groups.push((name, BTreeSet::new(), false));
            groups.len() - 1
        });
        let (_, seeds, root) = &mut groups[i];
        if let Some(list) = line.trim_start().strip_prefix("ms1 plates: ") {
            for item in list.split(',') {
                if let Some(id) = item.trim().strip_prefix("seed ") {
                    let letter = id.split('#').next().unwrap_or_default();
                    if let Ok(l) = letter.parse::<char>() {
                        seeds.insert(l);
                    }
                }
            }
        } else if let Some(list) = line.trim_start().strip_prefix("root plates: ") {
            let labels = list.split_once(" (").map_or(list, |(names, _)| names);
            for label in labels.split(", ") {
                if let Some(n) = label
                    .strip_prefix("root ")
                    .and_then(|n| n.parse::<u32>().ok())
                {
                    has_root = true;
                    // The separation sentence specifically names root 1.
                    *root |= n == 1;
                }
            }
        }
    }
    let mut originals: Vec<_> = groups
        .into_iter()
        .filter_map(|(_, seeds, root)| {
            let marked = ordered
                .iter()
                .map(|s| s.letter)
                .filter(|l| seeds.contains(l))
                .collect::<Vec<_>>();
            separation_line(&marked, root)
        })
        .collect();

    // A card alone tells us which seeds the kit needs, never how the originals were kept.
    let kit = if notes.is_none() || !originals.is_empty() {
        let copies: Vec<_> = ordered
            .iter()
            .filter(|s| !brought.contains(&s.seat()))
            .map(|s| (s.letter, s.seat()))
            .collect();
        match copies.len() {
            0 | 1 => None,
            2 => Some(pages::KIT_BOTH.replace("<seeds>", &cover::seeds_said(&copies))),
            _ => Some(pages::KIT_ALL.replace("<seeds>", &cover::seeds_said(&copies))),
        }
    } else {
        None
    };
    if has_root || !originals.is_empty() {
        originals.insert(0, pages::ORIGINAL_BACKUPS.to_owned());
    }
    PlateLines { kit, originals }
}

/// Keep each square with its caption when extra instructions lengthen the page.
/// With no new text the printed file is byte for byte the same as before.
fn plate_guidance(html: &mut String, lines: &[String]) -> &'static str {
    if lines.is_empty() {
        return "<figure>";
    }
    paragraphs(html, lines);
    "<figure style=\"break-inside:avoid\">"
}

/// The plate table (8.5).
fn table(facts: &Facts<'_>, person: &Person, kit: &Kit) -> Vec<[String; 4]> {
    let check = |seat: u8| {
        kit.checks
            .iter()
            .find(|c| c.contains(&format!(":@{seat}=")))
            .and_then(|c| c.split_once('='))
            .map(|(_, v)| v.to_owned())
            .unwrap_or_default()
    };
    let own = person.seats();
    let mine: BTreeSet<u8> = facts
        .wallets
        .iter()
        .map(|w| {
            w.ways
                .iter()
                .flat_map(|w| w.spend.seats.clone())
                .collect::<BTreeSet<u8>>()
        })
        .filter(|seats| !seats.is_disjoint(&own))
        .flatten()
        .collect();
    let total = kit.keys.len() + 1;
    let mut out: Vec<[String; 4]> = cover::seeds_by_seat(person)
        .iter()
        .enumerate()
        .map(|(i, seed)| {
            [
                pages::ROW_PLATE.replace("<n>", &cover::plate_number(i)),
                pages::SEED_TITLE.replace("<L>", &seed.letter.to_string()),
                pages::YOUR_SEED.to_owned(),
                String::new(),
            ]
        })
        .collect();
    let card = |n: usize, what: String, check: String| {
        [
            pages::ROW_CARD.replace("<n>", &n.to_string()),
            pages::CARD_TITLE
                .replace("<n>", &n.to_string())
                .replace("<m>", &total.to_string()),
            what,
            check,
        ]
    };
    out.push(card(1, pages::WALLET_CARD.to_owned(), String::new()));
    for (n, (seat, _)) in kit.keys.iter().enumerate() {
        let name = facts.name_of(*seat).unwrap_or_default();
        let what = if mine.contains(seat) {
            pages::PERSON_KEY
        } else {
            pages::STRANGER_KEY
        }
        .replace("<name>", name);
        out.push(card(n + 2, what, check(*seat)));
    }
    for seat in own {
        out.push([
            pages::THIS_PAGE.to_owned(),
            String::new(),
            pages::OWN_KEY.to_owned(),
            check(seat),
        ]);
    }
    out
}

/// The text of each square (8.1, item 3).
fn squares(kit: &Kit) -> Vec<String> {
    let mut out = vec![format!("card digest: {}", kit.digest)];
    out.extend(kit.card.iter().cloned());
    out.extend(
        kit.keys
            .iter()
            .map(|(seat, k)| format!("@{seat}={}", k.join(" "))),
    );
    out.extend(kit.own.iter().cloned());
    out.extend(kit.checks.iter().cloned());
    out
}

/// What item 5 of the page holds: a heading and the policy under it.
fn spend_parts(
    seen: &Seen,
    facts: &Facts<'_>,
    person: &Person,
    inputs: &Inputs,
    tip: Tip,
    day: &str,
) -> Result<Vec<(String, String)>, (usize, String)> {
    let own = person.seats();
    let network = seen.read.network;
    let date = facts.with_kind(&own, Kind::Date);
    let rest = facts.with_kind(&own, Kind::Rest);
    let with: BTreeSet<usize> = date.iter().chain(&rest).copied().collect();
    let epochs = |k: usize| {
        0..=seen
            .epochs
            .get(k)
            .and_then(|e| e.last().copied())
            .unwrap_or(0)
    };
    let name = |k: usize| {
        facts
            .wallets
            .get(k)
            .map(|w| w.name.clone())
            .unwrap_or_default()
    };
    let policy = |k: usize, e: u64| {
        let o = member(inputs, network, (k, e, 0), tip, MemberForm::Policy, true);
        match refusal(&o) {
            Some(line) => Err((k, line)),
            None => Ok(o.stdout().to_string()),
        }
    };
    let mut out = Vec::new();
    for &k in &with {
        for e in epochs(k) {
            let title = seen
                .titles
                .get(k)
                .map(|t| crate::balance::title::title_line(t, e))
                .unwrap_or_default();
            let head = pages::CV_21
                .replace("<e>", &e.to_string())
                .replace("<shown>", &title)
                .replace("<day>", day)
                .replace("<w>", &name(k));
            out.push((head, policy(k, e)?));
        }
    }
    Ok(out)
}

fn escape(t: &str) -> String {
    t.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The text [`escape`] was given.
fn unescape(t: &str) -> String {
    t.replace("&quot;", "\"")
        .replace("&gt;", ">")
        .replace("&lt;", "<")
        .replace("&amp;", "&")
}

fn paragraphs(out: &mut String, items: &[String]) {
    for p in items {
        out.push_str(&format!("<p>{}</p>\n", escape(p)));
    }
}

const HEAD: &str = "<!doctype html>\n<html><head><meta charset=\"utf-8\"><style>\
body{font-family:sans-serif;margin:2em}pre{white-space:pre-wrap;overflow-wrap:anywhere}\
td{border:1px solid;padding:2px 8px}figure{display:inline-block;margin:1em;max-width:16em;\
overflow-wrap:anywhere;vertical-align:top}</style></head><body>\n";

/// The parts of a person's page before it is rendered.
struct Parts {
    cover: Vec<String>,
    table: Vec<[String; 4]>,
    notes: Option<String>,
    guidance: PlateLines,
    spend: Vec<(String, String)>,
}

#[allow(clippy::too_many_arguments)]
fn parts(
    records: &[Record],
    people: &[Person],
    person: &Person,
    holder: Holder<'_>,
    kit: &Kit,
    press: &Press<'_>,
    wallet_of_refusal: impl Fn(&str, &str) -> NoPage,
) -> Option<Result<Parts, NoPage>> {
    let tip = press.node.tip?;
    let seen = see(records, press.node, people, &[])?;
    let facts = Facts {
        wallets: seen.wallets.clone(),
        people,
        creator: creator(records),
    };
    let unwritten = unwritten_texts(&facts, person);
    if !unwritten.is_empty() {
        return Some(Err(NoPage::Unwritten(unwritten)));
    }
    let refused = |k: usize, line: &str| {
        let name = facts.wallets.get(k).map_or("", |w| w.name.as_str());
        Some(Err(wallet_of_refusal(name, line)))
    };
    let mut epochs = Vec::new();
    for (k, w) in seen.read.wallets.iter().enumerate() {
        match &w.epoch {
            Ok(e) => epochs.push(*e),
            Err(line) => return refused(k, line),
        }
    }
    let ran = calls(kit, seen.read.network, &epochs, tip);
    if let Some((k, line)) = ran
        .iter()
        .find_map(|r| Some((r.wallet, r.refusal.as_deref()?)))
    {
        return refused(k, line);
    }
    if press.release && press.address.is_none() {
        return Some(Err(NoPage::NoAddress(
            words::KP_53.replace("<name>", &person.name),
        )));
    }
    let inputs = match inputs(kit, seen.read.network) {
        Ok(i) => i,
        Err(line) => return refused(0, &first_line(&line)),
    };
    let spend = match spend_parts(&seen, &facts, person, &inputs, tip, &holder.day) {
        Ok(s) => s,
        Err((k, line)) => return refused(k, &line),
    };
    let notes = kit_block(records, &person.name, &seen.read.set);
    Some(Ok(Parts {
        cover: cover::cover(&facts, &holder, super::RELEASE_KEY),
        table: table(&facts, person, kit),
        guidance: plate_lines(person, notes.as_deref(), &holder.brought),
        notes,
        spend,
    }))
}

/// Print just the cover, keeping commands together only when there is a key.
pub(super) fn cover_html(lines: &[String], address: Option<&str>, key: Option<&str>) -> String {
    let mut html = String::from(HEAD);
    paragraphs(&mut html, lines);
    // What is typed off the paper is never broken across two lines. In the key a capital I and a
    // small L must look different (the family is named twice, because browsers draw the bare
    // `monospace` smaller). So far the page holds the cover only.
    let typed = address
        .into_iter()
        .chain(key.into_iter().flat_map(|_| pages::TO_GET_TYPED));
    let typed = typed
        .map(|t| (t, ""))
        .chain(key.map(|k| (k, ";font-family:monospace,monospace")));
    for (whole, face) in typed {
        let whole = escape(whole);
        let kept = format!("<span style=\"white-space:nowrap{face}\">{whole}</span>");
        html = html.replace(&whole, &kept);
    }
    html
}

/// The page of person `i` for `kit`, or why there is none.
pub fn page_of(
    records: &[Record],
    model: &KitsModel,
    i: usize,
    kit: &Kit,
    press: &Press<'_>,
    qr: &dyn Fn(&str) -> Option<String>,
) -> Result<Page, NoPage> {
    if press.node.tip.is_none() {
        return Err(NoPage::Waits(
            words::KP_55.replace("<state>", &press.node.state),
        ));
    }
    let (person, at) = one_name(model.people(), i).ok_or_else(failed)?;
    let person = &person;
    let states: Vec<_> = at.iter().filter_map(|&j| model.person_state(j)).collect();
    let day = day_of(&model.today());
    let holder = Holder {
        person,
        cards: kit.keys.len() + 1,
        brought: states
            .iter()
            .flat_map(|s| &s.wheres)
            .filter(|(_, w)| **w == Where::Person)
            .map(|(s, _)| *s)
            .collect(),
        passphrase: states
            .iter()
            .flat_map(|s| &s.seeds)
            .filter(|s| s.passphrase)
            .map(|s| s.seat)
            .collect(),
        arranged: states.iter().any(|s| s.arranged.is_some()),
        day,
        address: press.address.unwrap_or(ADDRESS_PLACE).to_owned(),
        notes: kit_block(records, &person.name, &model.read.set),
    };
    let refused = |wallet: &str, line: &str| does_not_open(&person.name, wallet, line);
    let people = model.people();
    let parts = on_stack(|| parts(records, people, person, holder, kit, press, refused))
        .ok_or_else(failed)??;

    let squares = squares(kit);
    let mut html = cover_html(&parts.cover, press.address, super::RELEASE_KEY);
    html.push_str("<table>\n");
    for row in &parts.table {
        html.push_str("<tr>");
        for cell in row {
            html.push_str(&format!("<td>{}</td>", escape(cell)));
        }
        html.push_str("</tr>\n");
    }
    html.push_str("</table>\n");
    let figure = plate_guidance(&mut html, parts.guidance.kit.as_slice());
    for (n, text) in squares.iter().enumerate() {
        html.push_str(figure);
        // No square is left out without a word: the page is not made.
        let Some(svg) = qr(text) else {
            let head: String = text.chars().take(SQUARE_NAME).collect();
            return Err(NoPage::NoSquare(
                pages::NO_SQUARE.replace("<first words of the line>", head.trim_end()),
            ));
        };
        html.push_str(&svg);
        html.push_str(&format!("<figcaption>{}</figcaption>", escape(text)));
        if n == 0 {
            html.push_str(&format!("<p>{}</p>", escape(pages::SQUARES)));
        }
        html.push_str("</figure>\n");
    }
    if let Some(notes) = &parts.notes {
        paragraphs(&mut html, &parts.guidance.originals);
        html.push_str(&format!(
            "<p>{}</p>\n<pre>{}</pre>\n",
            escape(pages::MR_NOTES),
            escape(notes)
        ));
    }
    for (head, text) in &parts.spend {
        html.push_str(&format!(
            "<p>{}</p>\n<pre>{}</pre>\n",
            escape(head),
            escape(text)
        ));
    }
    html.push_str("</body></html>\n");

    let set = &model.read.set;
    Ok(Page {
        said: vec![words::KP_50.replace("<name>", &person.name).replace(
            "<every wallet, or every wallet of the person>",
            EVERY_WALLET,
        )],
        file: super::files::page_file_name(set, &person.file_name()),
        cover: parts.cover,
        table: parts.table,
        squares,
        html,
        names: typed_names(records, model),
        unchecked: Vec::new(),
    })
}

/// The names of the page's people and wallets, and those `mr`'s notes give a kit: a creator who
/// holds no seed and an executor without a letter are nobody on the Kits page.
fn typed_names(records: &[Record], model: &KitsModel) -> Vec<String> {
    let people = model.people().iter().map(|p| p.name.clone());
    // not words: matched with the head of a kit in mr's notes.
    let noted = super::text_of(records, KIND_KIT_NOTES)
        .flat_map(str::lines)
        .filter_map(|l| {
            l.strip_prefix("kit ")?
                .strip_suffix("):")?
                .rsplit_once(" (")
        })
        .map(|(name, _)| name.to_owned());
    people
        .chain(model.read.names.iter().cloned())
        .chain(noted)
        .collect()
}

/// [Make <name>'s page].
pub fn make_page(
    records: &[Record],
    model: &KitsModel,
    i: usize,
    press: &Press<'_>,
    qr: &dyn Fn(&str) -> Option<String>,
) -> Result<Page, NoPage> {
    if press.node.tip.is_none() {
        return Err(NoPage::Waits(
            words::KP_55.replace("<state>", &press.node.state),
        ));
    }
    let kit = kit_of(records, model, i).ok_or_else(failed)?;
    page_of(records, model, i, &kit, press, qr)
}

/// [Make the page for my box] (8.6), `answers` by each seed's first seat.
pub fn box_page(
    records: &[Record],
    model: &KitsModel,
    answers: &BTreeMap<u8, InBox>,
    node: &NodeView,
) -> Result<Page, NoPage> {
    if node.tip.is_none() {
        return Err(NoPage::Waits(words::KP_55.replace("<state>", &node.state)));
    }
    let people = model.people();
    let passphrase: BTreeSet<u8> = (0..people.len())
        .filter_map(|j| model.person_state(j))
        .flat_map(|s| &s.seeds)
        .filter(|s| s.passphrase)
        .map(|s| s.seat)
        .collect();
    // A seed is checked once its check file has been read.
    let checked: BTreeSet<u8> = (0..people.len())
        .filter_map(|j| model.person_state(j))
        .flat_map(|s| &s.seeds)
        .map(|s| s.seat)
        .collect();
    // Past `mr`'s cap the seats whose plates are here are asked together too.
    let here: BTreeSet<u8> = people
        .iter()
        .flat_map(|p| &p.seeds)
        .filter(|s| matches!(answers.get(&s.seat()), Some(InBox::Own | InBox::Root)))
        .flat_map(|s| s.seats.iter().copied())
        .collect();
    let (cover, unchecked) = on_stack(|| {
        let seen = see(records, node, people, std::slice::from_ref(&here))?;
        let facts = Facts {
            wallets: seen.wallets,
            people,
            creator: creator(records),
        };
        Some(cover::box_cover(&facts, answers, &passphrase, &checked))
    })
    .ok_or_else(failed)?;
    let mut said = Vec::new();
    for person in people {
        let absent = person.seeds.iter().any(|s| {
            matches!(
                answers.get(&s.seat()),
                Some(InBox::No { card: false }) | None
            )
        });
        let text = words::KP_13.replace("<name>", &person.name);
        if absent && person.role != Role::Owner && !said.contains(&text) {
            said.push(text);
        }
    }
    let mut html = String::from(HEAD);
    paragraphs(&mut html, &cover);
    html.push_str("</body></html>\n");
    Ok(Page {
        said,
        file: super::files::page_file_name(&model.read.set, "box"),
        cover,
        table: Vec::new(),
        squares: Vec::new(),
        html,
        names: typed_names(records, model),
        unchecked,
    })
}

/// The builder could not make the page, and the node is not the reason.
pub fn failed() -> NoPage {
    NoPage::Failed(pages::FAILED.to_owned())
}

/// How much of a square's line names the square in a refusal.
const SQUARE_NAME: usize = 20;
/// PK16's placeholder, printed by a debug build while there is no address.
const ADDRESS_PLACE: &str = "<address>";
/// KP-50 names every wallet: the run is on every wallet of the card.
const EVERY_WALLET: &str = pages::EVERY_WALLET;

/// `2026-12-21` as `21 December 2026`.
fn day_of(today: &str) -> String {
    chrono::NaiveDate::parse_from_str(today, "%Y-%m-%d")
        // not words: a chrono format.
        .map(|d| d.format("%-d %B %Y").to_string())
        .unwrap_or_else(|_| today.to_owned())
}

#[test]
fn refusal_with_no_diagnostic_reports_the_exit_code() {
    let outcome = api::Outcome {
        report: Default::default(),
        result: Ok((7, ())),
    };
    assert_eq!(refusal(&outcome).as_deref(), Some("exit code 7"));
}

/// A calendar date: the person's own line says it has come only after midnight UTC at or after it,
/// as Send does; a line about others as soon as Core takes it.
#[test]
fn a_date_has_come_on_the_page_when_send_says_so() {
    use mr_codec::paths::LockKind;
    // 18 May 2033, 03:33:20 UTC; the midnight after it is 2,000,073,600.
    for (lock, now, own, others) in [
        ((LockKind::Time, 2_000_000_000), 2_000_000_000, false, false),
        ((LockKind::Time, 2_000_000_000), 2_000_000_001, false, true),
        ((LockKind::Time, 2_000_000_000), 2_000_073_600, false, true),
        ((LockKind::Time, 2_000_000_000), 2_000_073_601, true, true),
        ((LockKind::Time, 2_000_073_600), 2_000_073_600, false, false),
        ((LockKind::Time, 2_000_073_600), 2_000_073_601, true, true),
        ((LockKind::Height, 900), 0, false, false),
        ((LockKind::Height, 800), 0, true, true),
    ] {
        let spend = Spend {
            seats: Default::default(),
            locks: vec![lock],
            sets: Vec::new(),
            groups: None,
            known: Vec::new(),
        };
        let tip = Tip {
            blocks: 800,
            mediantime: now,
        };
        let w = way(&spend, 0, &[vec![spend.clone()]], Some(tip));
        assert_eq!(
            (w.reached, w.raw_reached),
            (own, others),
            "{lock:?} at {now}"
        );
    }
}

#[cfg(test)]
mod several_keys {
    use super::*;
    fn brian(letters: &str) -> Person {
        Person {
            name: "Brian".into(),
            role: Role::Owner,
            seeds: letters
                .chars()
                .zip(0u8..)
                .map(|(letter, i)| people::Seed {
                    letter,
                    seats: vec![i],
                })
                .collect(),
        }
    }

    #[test]
    fn skp_kit_page_lines() {
        let p = brian("BC");
        let guidance = |notes| plate_lines(&p, Some(notes), &BTreeSet::new());
        let first = pages::ORIGINAL_BACKUPS;
        let here = "This kit holds SEED B and SEED C. Whoever finds it whole finds both.";
        let bare = plate_lines(&p, None, &BTreeSet::new());
        assert_eq!(bare.kit.as_deref(), Some(here));
        assert!(bare.originals.is_empty());
        let drawn = guidance("kit Brian (creator):\n  ms1 plates: seed B, seed C\n");
        assert_eq!(drawn.kit.as_deref(), Some(here));
        assert_eq!(
            drawn.originals,
            [
                first,
                "Keep seed plates B and C in different places, so that nobody who finds one finds them all."
            ]
        );
        let roles = guidance(
            "kit Brian (co-signer):\n  ms1 plates: seed B\nkit Brian (heir):\n  ms1 plates: seed C\n",
        );
        assert!(roles.kit.is_none());
        assert!(roles.originals.is_empty());
        let mixed = guidance(
            "kit Brian (creator):\n  ms1 plates: seed C\n  root plates: root 1 (kept apart from the card and from these notes)\n",
        );
        assert_eq!(mixed.kit.as_deref(), Some(here));
        assert_eq!(
            mixed.originals,
            [
                first,
                "Keep root 1's plate and seed plate C in different places, so that nobody who finds one finds them all."
            ]
        );
        let grown = guidance("kit Brian (creator):\n  ms1 plates: none\n  root plates: root 1\n");
        assert!(grown.kit.is_none());
        assert_eq!(grown.originals, [first]);
        let one = plate_lines(&brian("B"), None, &BTreeSet::new());
        assert!(one.kit.is_none() && one.originals.is_empty());
    }

    #[test]
    fn skp_kit_paper_each_role_and_only_its_copies() {
        let p = brian("ABCDEFGHIJKLMNOP");
        let lines = plate_lines(
            &p,
            Some(
                "kit Brian (co-signer):\n  ms1 plates: seed A, seed B, seed C, seed D, seed E, seed F, seed G, seed H\nkit Brian (heir):\n  ms1 plates: seed I, seed J, seed K, seed L, seed M, seed N, seed O, seed P\n",
            ),
            &(1..14).collect(),
        );
        assert_eq!(lines.originals.len(), 3);
        assert_eq!(lines.originals[0], pages::ORIGINAL_BACKUPS);
        assert!(lines.originals[1].starts_with("Keep seed plates A, B"));
        assert!(lines.originals[2].starts_with("Keep seed plates I, J"));
        assert_eq!(
            lines.kit.as_deref(),
            Some(
                "This kit holds SEED A, SEED O and SEED P. Whoever finds it whole finds all of them."
            )
        );
        let mut html = HEAD.to_owned();
        let figure = plate_guidance(&mut html, lines.kit.as_slice());
        assert!(figure.contains("break-inside:avoid"));
        assert!(!html.contains("Keep seed plates"));
    }

    #[test]
    fn skp_no_guidance_leaves_the_page_as_it_was() {
        let mut html = String::new();
        assert_eq!(plate_guidance(&mut html, &[]), "<figure>");
        assert!(html.is_empty());
        let figure = plate_guidance(&mut html, &["one".into(), "two".into()]);
        assert_eq!(html, "<p>one</p>\n<p>two</p>\n");
        assert!(figure.contains("break-inside:avoid"));
    }
}
