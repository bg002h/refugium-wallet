//! Send this round (plan lane D23, D23-7; UI spec §12.3): one unsigned PSBT
//! from one member, saved to a file. A pure model over Balance's latest
//! read ([`BalanceModel`]), the round's Restore ([`RestoreModel`]) and the
//! session's [`Node`]: Send is enabled only while Balance shows amounts;
//! From lists the members of Balance's latest read (Send itself reads
//! nothing until Build, MD24-10); Build is a job, the only time Send calls
//! Bitcoin Core (ruling S1). It reads no clock and has no timer.
//!
//! Which events drop a PSBT not yet saved, besides a field change and row
//! E18, is D23-7 STOP 1 (ratified, Brian 2026-10-21 ratification batch): a
//! Build's result is shown only while
//! the latest run's Watching it was built under stands (rows E1, E8, E18,
//! E25 and a new run drop it), and a later Build's own result replaces it.
//! STOP 1 (b) (a good Balance Refresh shows a hidden Review again) has one
//! exception (Brian 2026-11-11, architect xr-send-stale-review-s1): while a
//! Balance read that ended after the Build does not list, with 1 or more
//! confirmations, every output the PSBT spends, the Review, "Save unsigned
//! PSBT…" and the PSBT are not shown or held out and the coins-gone line is
//! shown; nothing is dropped, so a later good Refresh that lists them all
//! again shows them again.

mod amounts;
pub(crate) mod build;
pub mod fallback;
pub(crate) mod rate;
pub mod texts;

use std::path::{Path, PathBuf};
use std::time::Duration;

use refugium_node::core::Core;
use refugium_node::job::JobKind;
use refugium_node::node::{Clock, Node};
use refugium_node::reply::Reply;

pub use amounts::{FEE_MAX, FEE_MIN, amount_string, fee_string, parse_amount, parse_fee};
pub use build::{BuildCall, BuildDone, ReviewOutput, run_build};
pub use texts::*;

use crate::balance::read::members;
use crate::balance::title::{shape_of, title_of};
use crate::balance::{AddressApi, BalanceModel};
use crate::create::{Gate, SaveResult, save_failed};
use crate::field_guard::GuardedText;
use crate::mr_panel::Shown;
use crate::restore::{RestoreModel, WatchStamp};

/// One member From lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FromItem {
    /// The label of its receive `WatchDescriptor`, verbatim.
    pub label: String,
    /// Its title line as shown (D24-E38); empty when its label names no refuge
    /// and epoch, and the label is then its only line.
    pub title: String,
    /// Its title line as spoken.
    pub spoken: String,
    /// [W3e] Its label in plain words; `None` when the rule does not read it.
    pub plain: Option<String>,
    /// Its confirmed sum from Balance's latest read, in satoshis.
    pub confirmed: u64,
    /// Whether it may be chosen.
    pub selectable: bool,
    /// Why it is greyed.
    pub reason: Option<&'static str>,
}

impl FromItem {
    /// [`Self::confirmed`] with 8 decimals and "sBTC".
    pub fn confirmed_text(&self) -> String {
        crate::balance::sbtc(self.confirmed)
    }
}

/// SP-10's fixed From card (D1): the wallet Send was opened from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FromCard {
    /// T-SD-03: "<W>, Main wallet: <CONFIRMED>".
    pub line: String,
    /// The member's label in plain words; `None`: the label shows unfolded.
    pub plain: Option<String>,
    /// The member's label, verbatim.
    pub label: String,
    /// T-SD-04.
    pub note: &'static str,
    /// T-SD-05: one line per hidden variant member holding counted coins.
    pub stays: Vec<String>,
}

/// A text field as Send shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FieldView {
    /// What it holds.
    pub text: String,
    /// Its refusal text (the seed rule's, or the field's own).
    pub refusal: Option<String>,
    /// The accepted value: Amount in satoshis, Fee rate in thousandths of a
    /// sat/vB (unused for Pay to).
    pub value: Option<u64>,
}

/// The Review block (§12.3 "Review").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Review {
    /// Each output, in the PSBT's order, the change marked.
    pub outputs: Vec<ReviewOutput>,
    /// The result's `fee`, in satoshis.
    pub fee: u64,
    /// The inputs' count.
    pub inputs: usize,
    /// The inputs' sum, in satoshis.
    pub inputs_sum: u64,
    /// The fee warning, when the fee is more than a tenth of the amount paid.
    pub fee_warning: Option<&'static str>,
    /// "Not signed. …".
    pub not_signed: String,
    /// The block's lines, in order (D23-7 STOP 2's forms, board R1 f2): the inputs, the outputs,
    /// the fee, the warning, the "Not signed" text.
    pub lines: Vec<String>,
}

/// The change fallback's amber block, between Fee rate and Build (SP-10, D3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FallbackView {
    /// T-SD-09.
    pub heading: String,
    /// T-SD-10, then the case's body text.
    pub lines: Vec<String>,
    /// The typed sentence (an open epoch), else `None`.
    pub sentence: Option<SentenceView>,
    /// The tick box (inside the lead), else `None`.
    pub tick: Option<TickView>,
}

/// The typed sentence's field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SentenceView {
    /// T-SD-13.
    pub label: &'static str,
    /// T-AC-22, shown once.
    pub sentence: &'static str,
    /// What the field holds.
    pub text: String,
    /// T-AC-23 until it matches, T-AC-24 once it matches.
    pub hint: &'static str,
}

/// The tick box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TickView {
    /// T-AC-28, T-AC-38 or T-AC-42.
    pub label: String,
    /// Ticked.
    pub ticked: bool,
}

/// What Send shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendView {
    /// The change fallback's block, shown after a Build found no deposit epoch.
    pub fallback: Option<FallbackView>,
    /// Send: enabled only while Balance shows amounts; otherwise disabled
    /// with Balance's text.
    pub gate: Gate,
    /// Balance's text, while Send is disabled.
    pub lines: Vec<String>,
    /// Its first line in amber (Balance's rescan text).
    pub amber: bool,
    /// The elapsed-time display's lines under Balance's text.
    pub elapsed: Vec<String>,
    /// From's members, in the export's order.
    pub from: Vec<FromItem>,
    /// "No member has confirmed funds yet." when none is listed.
    pub from_none: Option<&'static str>,
    /// The chosen member's place in [`Self::from`].
    pub chosen: Option<usize>,
    /// SP-10's fixed From card, while Send was opened from a wallet ([`SendModel::open_wallet`]).
    pub from_card: Option<FromCard>,
    /// Pay to.
    pub pay_to: FieldView,
    /// Amount.
    pub amount: FieldView,
    /// "Send everything from this member".
    pub everything: bool,
    /// Fee rate.
    pub fee: FieldView,
    /// The own-address warning.
    pub ismine: Option<&'static str>,
    /// The fields are read-only (a Build runs).
    pub read_only: bool,
    /// "Building…" while a Build runs.
    pub building: Option<&'static str>,
    /// "Build PSBT".
    pub build: Gate,
    /// The latest Build's text in place of its result (rows R9, R10, R14;
    /// the change step's states).
    pub result: Vec<String>,
    /// The change step's `api::address` panel and §4.1.1's lead lines.
    pub shown: Option<Shown>,
    /// The Review block.
    pub review: Option<Review>,
    /// "Save unsigned PSBT…", shown only with its Review.
    pub save_label: Option<&'static str>,
    /// After Save: "Saved to <path>." and the same-coins line.
    pub saved: Vec<String>,
    /// The line under the buttons (canvas Q11, board R1): the form's, or the saved one after a
    /// save; none while Send is off.
    pub footer: Option<&'static str>,
}

#[derive(Clone, Debug)]
enum Shows {
    Built {
        built: build::Built,
        saved: Option<PathBuf>,
        /// A later Build's row R10 or R14 text (or an unreadable result's),
        /// shown beside the kept Review until the next Build starts (D23-7
        /// STOP 1 (c), ratified, Brian 2026-10-21 ratification batch).
        failed: Vec<String>,
        /// Balance's read count when its Build started.
        read: u64,
    },
    Text(Vec<String>),
    Change {
        lines: Vec<String>,
        shown: Shown,
    },
}

#[derive(Clone, Debug)]
struct Latest {
    stamp: WatchStamp,
    shows: Shows,
    /// The From member's label parts that end ` any time`.
    any_time: Vec<String>,
}

/// Send, this session (nothing is stored).
#[derive(Debug, Default)]
pub struct SendModel {
    from: Option<String>,
    /// The From row's roles_known, as its plain line uses it (canvas Q19).
    roles_known: bool,
    /// The wallet (k, e) Send was opened from ([`Self::open_wallet`]).
    wallet: Option<(usize, u64)>,
    pay_to: GuardedText,
    amount: GuardedText,
    everything: bool,
    fee: GuardedText,
    /// `validateaddress` called Pay to invalid, until Pay to changes.
    pay_to_invalid: bool,
    /// Pay to's address type is not one this version knows, until Pay to changes.
    pay_to_unknown: bool,
    /// `getaddressinfo` called Pay to `ismine`, until Pay to changes.
    ismine: bool,
    /// Build's `listunspent` sum, below Amount (Amount's text with it).
    sum_short: Option<u64>,
    building: bool,
    /// How many times Send was opened ([`Self::open_wallet`], [`Self::open_without_wallet`]): a
    /// Build that ends after a reopening is not Send's result any more.
    opened: u64,
    result: Option<Latest>,
    /// The change fallback's block, once a Build found no deposit epoch (SP-10); dropped by a
    /// reopening of Send, a changed From, and a Build that reads d.
    fallback: Option<Fallback>,
}

/// The block drawn by a Build and what the holder has done with it.
#[derive(Debug)]
struct Fallback {
    kind: fallback::FallbackKind,
    text: fallback::FallbackText,
    /// The sentence field's text.
    sentence: String,
    ticked: bool,
}

impl Fallback {
    fn satisfied(&self) -> bool {
        match &self.text.ack {
            fallback::Ack::Nothing => true,
            fallback::Ack::Sentence => fallback::sentence_matches(&self.sentence),
            fallback::Ack::Tick(_) => self.ticked,
        }
    }
}

/// The label's parts that end ` any time` (parts are separated by `; `).
pub(crate) fn any_time_parts(label: &str) -> Vec<String> {
    label
        .split("; ")
        .filter(|p| p.ends_with(" any time"))
        .map(str::to_owned)
        .collect()
}

/// What the Review's "Not signed" line (and the confirm box) names for each any-time path of
/// `label` (canvas Q19): the role word of the plain rule, or mr's part as it is when the plain
/// rule cannot read the label.
pub(crate) fn any_time_words(label: &str, roles_known: bool) -> Vec<String> {
    let parts = any_time_parts(label);
    // mr writes `; row: <row>` into the label of every slot above 0 (a variant's): it is not a
    // path part, so it is left out here, as `read_label` leaves it out. The plain rule itself is
    // unchanged: a variant's Balance row keeps mr's label (`w3e_forms`).
    let paths: Vec<&str> = label
        .split("; ")
        .filter(|p| !p.starts_with("row: "))
        .collect();
    match crate::balance::plain::any_time_who(&paths.join("; "), roles_known) {
        Some(w) if w.len() == parts.len() => w,
        _ => parts,
    }
}

/// Whether `label` is wallet (k, e)'s member: `member (e, 0) ...`, shape k (SP-2).
fn is_wallet_member(label: &str, k: usize, e: u64) -> bool {
    crate::balance::title::member_of(label) == Some((e, 0)) && shape_of(label) == Some(k)
}

/// Pay to's text, spaces and line breaks removed at both ends (PMD-7s).
fn pay_to_trimmed(text: &str) -> &str {
    text.trim_matches([' ', '\n', '\r'])
}

/// The fee rate Review shows beside `built`'s fee (`None`: the line has no rate).
pub(crate) fn built_rate(built: &build::Built, any_time_parts: usize) -> Option<FeeRateShown> {
    rate::shown(
        built.fee,
        built.vsize,
        built.typed,
        any_time_parts,
        built.lock_height > 0,
    )
}

fn review_of(built: &build::Built, any_time: &[String]) -> Review {
    let paid: u64 = built
        .outputs
        .iter()
        .filter(|o| !o.change)
        .fold(0u64, |s, o| s.saturating_add(o.sats));
    let fee_warning = (u128::from(built.fee) * 10 > u128::from(paid)).then_some(FEE_WARNING_TEXT);
    let not_signed = if built.lock_height > 0 {
        not_signed_at(any_time, built.lock_height)
    } else {
        not_signed(any_time)
    };
    // Inputs first, then each output, then the fee (canvas Q10, board R1 f2).
    let mut lines: Vec<String> = vec![inputs_line(built.inputs, built.inputs_sum)];
    lines.extend(built.outputs.iter().map(|o| {
        let change = o
            .change
            .then(|| built.change_name.as_deref().unwrap_or_default());
        output_line(&o.address, o.sats, change)
    }));
    lines.push(fee_line(built.fee, built_rate(built, any_time.len())));
    if let Some(w) = fee_warning {
        lines.push(w.to_owned());
    }
    if let Some(block) = &built.relock {
        let change = built.outputs.iter().filter(|o| o.change).map(|o| o.sats);
        lines.push(heir_change_line(built.lock_height, change.sum(), block));
    }
    lines.push(not_signed.clone());
    Review {
        outputs: built.outputs.clone(),
        fee: built.fee,
        inputs: built.inputs,
        inputs_sum: built.inputs_sum,
        fee_warning,
        not_signed,
        lines,
    }
}

impl SendModel {
    /// Send with nothing chosen or typed.
    pub fn new() -> Self {
        SendModel::default()
    }

    /// The Send button (and the Send screen): enabled only while Balance
    /// shows amounts; otherwise disabled with Balance's text.
    pub fn gate(&self, balance: &BalanceModel, restore: &RestoreModel, node: &Node) -> Gate {
        let v = balance.balance(restore, node, Duration::ZERO);
        if v.item.is_none() {
            Gate::on()
        } else {
            Gate::off(v.lines.join("\n"))
        }
    }

    /// From's members, from Balance's latest read: each member with at
    /// least one output of 1 or more confirmations, selectable when its
    /// receive descriptor begins `wsh(` and its label has a part that ends
    /// ` any time`; otherwise greyed with the taproot text (a `tr(`
    /// descriptor, PMD-7g: first) or the any-time text.
    fn listed(&self, balance: &BalanceModel, restore: &RestoreModel, node: &Node) -> Vec<FromItem> {
        let (Some(counted), Some(kept)) =
            (balance.latest_counted(restore, node), restore.kept(node))
        else {
            return Vec::new();
        };
        let (_, of) = members(&kept.descriptors);
        let mut out = Vec::new();
        for (i, row) in counted.members.iter().enumerate() {
            if counted.confirmed_outputs.get(i).copied().unwrap_or(0) == 0 {
                continue;
            }
            let receive = kept
                .descriptors
                .iter()
                .find(|w| of.get(&w.descriptor) == Some(&i))
                .map_or("", |w| w.descriptor.as_str());
            let any_time = !any_time_parts(&row.label).is_empty();
            let (selectable, reason) = if receive.starts_with("tr(") {
                (false, Some(TAPROOT_TEXT))
            } else if !any_time {
                (false, Some(NO_ANYTIME_TEXT))
            } else {
                // A descriptor that begins neither `wsh(` nor `tr(` fails
                // From's first test with no text of its own (mr makes none).
                (receive.starts_with("wsh("), None)
            };
            let (title, spoken) = title_of(&counted.refuges, &row.label).unwrap_or_default();
            out.push(FromItem {
                label: row.label.clone(),
                title,
                spoken,
                plain: crate::balance::plain::plain_conditions(&row.label, counted.roles_known),
                confirmed: row.confirmed,
                selectable,
                reason,
            });
        }
        out
    }

    /// The chosen member, while it is listed and selectable.
    fn chosen<'a>(&self, items: &'a [FromItem]) -> Option<(usize, &'a FromItem)> {
        let label = self.from.as_deref()?;
        items
            .iter()
            .enumerate()
            .find(|(_, f)| f.label == label && f.selectable)
    }

    fn amount_value(&self, sum: Option<u64>) -> Option<u64> {
        let v = parse_amount(self.amount.text())?;
        (v > 0 && v <= sum?).then_some(v)
    }

    fn fee_value(&self) -> Option<u64> {
        parse_fee(self.fee.text()).filter(|v| (FEE_MIN..=FEE_MAX).contains(v))
    }

    /// The PSBT's coins are gone: the From member is not chosen (not
    /// listed), or a Balance read that ended after its Build (`read` is the
    /// count it started at) does not list, with 1 or more confirmations,
    /// every output it spends.
    fn coins_gone(
        &self,
        built: &build::Built,
        read: u64,
        balance: &BalanceModel,
        restore: &RestoreModel,
        node: &Node,
    ) -> bool {
        if self.chosen(&self.listed(balance, restore, node)).is_none() {
            return true;
        }
        if balance.reads() == read {
            return false;
        }
        balance.latest_counted(restore, node).is_some_and(|c| {
            built
                .spent
                .iter()
                .any(|p| !c.confirmed_outpoints.contains(p))
        })
    }

    fn shown_result(&self, restore: &RestoreModel, node: &Node) -> Option<&Latest> {
        let stamp = restore.watch_stamp(node);
        self.result.as_ref().filter(|r| Some(r.stamp) == stamp)
    }

    /// "Build PSBT": while a job runs, disabled with its line; while Send is
    /// disabled, with Balance's text; enabled when From is chosen, Pay to is
    /// not empty, and Amount (or "Send everything") and Fee rate are each
    /// accepted (Pay to is checked by Build only).
    pub fn build_gate(&self, balance: &BalanceModel, restore: &RestoreModel, node: &Node) -> Gate {
        if let Some(line) = node.job_line() {
            return Gate::off(line);
        }
        let send = self.gate(balance, restore, node);
        if !send.enabled {
            return send;
        }
        let items = self.listed(balance, restore, node);
        let sum = self.chosen(&items).map(|(_, f)| f.confirmed);
        let ready = sum.is_some()
            && !pay_to_trimmed(self.pay_to.text()).is_empty()
            && (self.everything || self.amount_value(sum).is_some())
            && self.fee_value().is_some();
        if ready {
            match &self.fallback {
                Some(f) if !self.everything && !f.satisfied() => Gate::off(match f.text.ack {
                    fallback::Ack::Tick(_) => fallback::REASON_TICK,
                    _ => fallback::REASON_SENTENCE,
                }),
                _ => Gate::on(),
            }
        } else {
            Gate {
                enabled: false,
                reason: None,
            }
        }
    }

    /// What Send shows; `now` is the monotonic clock value the elapsed-time
    /// display under Balance's text is drawn at.
    pub fn view(
        &self,
        balance: &BalanceModel,
        restore: &RestoreModel,
        node: &Node,
        now: Duration,
    ) -> SendView {
        let bv = balance.balance(restore, node, now);
        let enabled = bv.item.is_none();
        let from = if enabled {
            self.listed(balance, restore, node)
        } else {
            Vec::new()
        };
        let chosen = self.chosen(&from);
        let sum = chosen.map(|(_, f)| f.confirmed);
        let amount_value = self.amount_value(sum);
        let amount_refusal = if let Some(r) = self.amount.refusal() {
            Some(r.to_owned())
        } else if self.everything {
            None
        } else if let Some(s) = self.sum_short {
            Some(amount_refused(s))
        } else if let Some(s) = sum
            && !self.amount.text().is_empty()
            && amount_value.is_none()
        {
            Some(amount_refused(s))
        } else {
            None
        };
        let fee_value = self.fee_value();
        let fee_refusal = match self.fee.refusal() {
            Some(r) => Some(r.to_owned()),
            None => (!self.fee.text().is_empty() && fee_value.is_none())
                .then(|| FEE_REFUSED_TEXT.to_owned()),
        };
        let pay_refusal = match self.pay_to.refusal() {
            Some(r) => Some(r.to_owned()),
            None if self.pay_to_unknown => {
                Some(refugium_words::send::PAY_TO_UNKNOWN_TYPE.to_owned())
            }
            None => self.pay_to_invalid.then(|| {
                refugium_words::send::bitcoin_core_does_not_accept_this(
                    refugium_node::node::Network::session().chain(),
                )
            }),
        };
        let fallback = self
            .fallback
            .as_ref()
            .filter(|_| !self.everything)
            .map(|f| {
                let (sentence, tick) = match &f.text.ack {
                    fallback::Ack::Nothing => (None, None),
                    fallback::Ack::Sentence => (
                        Some(SentenceView {
                            label: fallback::SENTENCE_LABEL,
                            sentence: fallback::SENTENCE,
                            text: f.sentence.clone(),
                            hint: if fallback::sentence_matches(&f.sentence) {
                                fallback::HINT_MATCH
                            } else {
                                fallback::HINT_NO_MATCH
                            },
                        }),
                        None,
                    ),
                    fallback::Ack::Tick(label) => (
                        None,
                        Some(TickView {
                            label: label.clone(),
                            ticked: f.ticked,
                        }),
                    ),
                };
                FallbackView {
                    heading: f.text.heading.clone(),
                    lines: f.text.lines.clone(),
                    sentence,
                    tick,
                }
            });
        let mut v = SendView {
            fallback,
            gate: if enabled {
                Gate::on()
            } else {
                Gate::off(bv.lines.join("\n"))
            },
            lines: Vec::new(),
            amber: false,
            elapsed: Vec::new(),
            from_none: (enabled && from.is_empty()).then_some(FROM_NONE_TEXT),
            chosen: chosen.map(|(i, _)| i),
            from_card: if enabled {
                self.fixed_card(balance, restore, node)
            } else {
                None
            },
            from: from.clone(),
            pay_to: FieldView {
                text: self.pay_to.text().to_owned(),
                refusal: pay_refusal,
                value: None,
            },
            amount: FieldView {
                text: self.amount.text().to_owned(),
                refusal: amount_refusal,
                value: amount_value,
            },
            everything: self.everything,
            fee: FieldView {
                text: self.fee.text().to_owned(),
                refusal: fee_refusal,
                value: fee_value,
            },
            ismine: self.ismine.then_some(ISMINE_TEXT),
            read_only: self.building,
            building: self.building.then_some(BUILDING_TEXT),
            build: self.build_gate(balance, restore, node),
            result: Vec::new(),
            shown: None,
            review: None,
            save_label: None,
            saved: Vec::new(),
            footer: enabled.then_some(FORM_FOOTER),
        };
        if !enabled {
            v.lines = bv.lines;
            v.amber = bv.amber;
            v.elapsed = bv.elapsed;
            return v;
        }
        if let Some(r) = self.shown_result(restore, node) {
            match &r.shows {
                Shows::Built {
                    built,
                    read,
                    failed,
                    ..
                } if self.coins_gone(built, *read, balance, restore, node) => {
                    v.result = vec![COINS_GONE_TEXT.to_owned()];
                    v.result.extend(failed.iter().cloned());
                }
                Shows::Built {
                    built,
                    saved,
                    failed,
                    ..
                } => {
                    v.result = failed.clone();
                    v.review = Some(review_of(built, &r.any_time));
                    v.save_label = Some(SAVE_LABEL);
                    if let Some(p) = saved {
                        v.saved = vec![
                            saved_to(&p.display().to_string()),
                            SAME_COINS_TEXT.to_owned(),
                        ];
                        v.footer = Some(SAVED_FOOTER);
                    }
                }
                Shows::Text(lines) => v.result = lines.clone(),
                Shows::Change { lines, shown } => {
                    v.result = lines.clone();
                    v.shown = Some(shown.clone());
                }
            }
        }
        v
    }

    /// Any change to From, Pay to, Amount, "Send everything" or Fee rate
    /// removes the Review and the PSBT (a PSBT not yet saved is dropped),
    /// and the latest Build's text with them.
    fn changed(&mut self) {
        self.result = None;
    }

    /// Leaving Send by Back, Esc or the crumb (SP-5): what it built is dropped,
    /// as a field change drops it, and so is what was typed (Pay to, Amount, "everything",
    /// Fee rate and the fallback block's entries). Not while a Build runs.
    pub fn drop_result(&mut self) {
        if !self.building {
            self.changed();
            self.clear_typed();
        }
    }

    /// Forget what was typed and the fallback block (every fresh open of Send and `drop_result`).
    fn clear_typed(&mut self) {
        self.pay_to = GuardedText::default();
        self.amount = GuardedText::default();
        self.fee = GuardedText::default();
        self.everything = false;
        self.pay_to_invalid = false;
        self.pay_to_unknown = false;
        self.ismine = false;
        self.sum_short = None;
        self.fallback = None;
    }

    /// Send opened from wallet (k, e) (SP-10): From is that wallet's member (e, 0) of shape k.
    pub fn open_wallet(
        &mut self,
        balance: &BalanceModel,
        restore: &RestoreModel,
        node: &Node,
        k: usize,
        e: u64,
    ) {
        self.opened += 1;
        self.clear_typed();
        self.wallet = Some((k, e));
        self.fallback = None;
        self.from = None;
        self.sum_short = None;
        self.changed();
        if let Some(counted) = balance.latest_counted(restore, node)
            && let Some(row) = counted
                .members
                .iter()
                .find(|r| is_wallet_member(&r.label, k, e))
        {
            self.from = Some(row.label.clone());
            self.roles_known = counted.roles_known;
        }
    }

    /// Type into the fallback block's sentence field (an open epoch).
    pub fn edit_sentence(&mut self, raw: &str) {
        if let Some(f) = self.fallback.as_mut().filter(|_| !self.building) {
            f.sentence = raw.to_owned();
        }
    }

    /// Tick or untick the fallback block's box (inside the lead).
    pub fn set_tick(&mut self, on: bool) {
        if let Some(f) = self.fallback.as_mut().filter(|_| !self.building) {
            f.ticked = on;
        }
    }

    /// Send opened from the dashboard's own Send button (no wallet): From is the list.
    pub fn open_without_wallet(&mut self) {
        self.opened += 1;
        self.clear_typed();
        self.wallet = None;
        self.fallback = None;
    }

    /// SP-10's From card for the wallet Send was opened from: T-SD-03, its plain line and label,
    /// T-SD-04 and one T-SD-05 line per hidden variant member of refuge k in epoch e holding
    /// counted coins (confirmed or not).
    fn fixed_card(
        &self,
        balance: &BalanceModel,
        restore: &RestoreModel,
        node: &Node,
    ) -> Option<FromCard> {
        let (k, e) = self.wallet?;
        let counted = balance.latest_counted(restore, node)?;
        let row = counted
            .members
            .iter()
            .find(|r| is_wallet_member(&r.label, k, e))?;
        let refuge = counted.refuges.get(k).map_or("", String::as_str);
        let stays = counted
            .members
            .iter()
            .filter_map(|r| {
                let (me, s) = crate::balance::title::member_of(&r.label)?;
                let counted_sats = r.confirmed.saturating_add(r.unconfirmed);
                (me == e && s > 0 && shape_of(&r.label) == Some(k) && counted_sats > 0)
                    .then(|| stays_line(s, counted_sats))
            })
            .collect();
        Some(FromCard {
            line: from_line(&crate::balance::wallet_name(refuge, e), row.confirmed),
            plain: crate::balance::plain::plain_conditions(&row.label, counted.roles_known),
            label: row.label.clone(),
            note: FROM_NOTE,
            stays,
        })
    }

    /// Choose From's member at `i` (its place in [`SendView::from`]).
    /// Returns whether it is chosen; a greyed member is not.
    pub fn choose_from(
        &mut self,
        balance: &BalanceModel,
        restore: &RestoreModel,
        node: &Node,
        i: usize,
    ) -> bool {
        if self.building {
            return false;
        }
        let items = self.listed(balance, restore, node);
        let Some(item) = items.get(i).filter(|f| f.selectable) else {
            return false;
        };
        self.roles_known = balance
            .latest_counted(restore, node)
            .is_some_and(|c| c.roles_known);
        if self.from.as_deref() != Some(item.label.as_str()) {
            self.from = Some(item.label.clone());
            self.fallback = None;
            self.sum_short = None;
            self.changed();
        }
        true
    }

    /// The holder edited Pay to; returns whether the seed rule refused it.
    /// Pay to is not checked here (no call: ruling S1, MD24-10).
    pub fn edit_pay_to(&mut self, raw: &str) -> bool {
        if self.building {
            return false;
        }
        let before = self.pay_to.text().to_owned();
        let refused = self.pay_to.edit(raw);
        if self.pay_to.text() != before {
            self.pay_to_invalid = false;
            self.pay_to_unknown = false;
            self.ismine = false;
            self.changed();
        }
        refused
    }

    /// The holder edited Amount; returns whether the seed rule refused it.
    pub fn edit_amount(&mut self, raw: &str) -> bool {
        if self.building {
            return false;
        }
        let before = self.amount.text().to_owned();
        let refused = self.amount.edit(raw);
        if self.amount.text() != before {
            self.sum_short = None;
            self.changed();
        }
        refused
    }

    /// "Send everything from this member".
    pub fn set_everything(&mut self, on: bool) {
        if self.building || self.everything == on {
            return;
        }
        self.everything = on;
        self.sum_short = None;
        self.changed();
    }

    /// The holder edited Fee rate; returns whether the seed rule refused it.
    pub fn edit_fee(&mut self, raw: &str) -> bool {
        if self.building {
            return false;
        }
        let before = self.fee.text().to_owned();
        let refused = self.fee.edit(raw);
        if self.fee.text() != before {
            self.changed();
        }
        refused
    }

    /// Press "Build PSBT": the values it uses, and the job lock.
    pub fn begin_build(
        &mut self,
        balance: &BalanceModel,
        restore: &RestoreModel,
        node: &mut Node,
    ) -> std::result::Result<BuildCall, Gate> {
        let gate = self.build_gate(balance, restore, node);
        if !gate.enabled {
            return Err(gate);
        }
        let items = self.listed(balance, restore, node);
        let (Some(stamp), Some(kept), Some((inputs, _)), Some((_, item)), Some(fee)) = (
            restore.watch_stamp(node),
            restore.kept(node),
            restore.kept_inputs(node),
            self.chosen(&items),
            self.fee_value(),
        ) else {
            return Err(gate);
        };
        let amount = if self.everything {
            None
        } else {
            Some(
                self.amount_value(Some(item.confirmed))
                    .ok_or(gate.clone())?,
            )
        };
        let (labels, of) = members(&kept.descriptors);
        let Some(mi) = labels.iter().position(|l| *l == item.label) else {
            return Err(gate);
        };
        let from: Vec<String> = kept
            .descriptors
            .iter()
            .filter(|w| of.get(&w.descriptor) == Some(&mi))
            .map(|w| w.descriptor.clone())
            .collect();
        // Change goes to wallet (k, c) of the From member's own refuge k (SP-10): its shape is the
        // label's last part, `shape k (id ...)`, its epoch e the label's `member (e, s)`.
        let at = crate::balance::title::member_of(&item.label)
            .and_then(|(e, _)| Some((shape_of(&item.label)?, e)));
        let refuge = balance
            .latest_counted(restore, node)
            .and_then(|c| at.and_then(|(k, _)| c.refuges.get(k).cloned()))
            .unwrap_or_default();
        let ack = self
            .fallback
            .as_ref()
            .filter(|f| f.satisfied())
            .map(|f| f.kind);
        let inputs = inputs.clone();
        let pay_to = pay_to_trimmed(self.pay_to.text()).to_owned();
        let ticket = node
            .begin_job(JobKind::Build)
            .map_err(|_| self.build_gate(balance, restore, node))?;
        self.building = true;
        self.sum_short = None;
        if let Some(Latest {
            shows: Shows::Built { failed, .. },
            ..
        }) = &mut self.result
        {
            failed.clear();
        }
        Ok(BuildCall {
            ticket,
            wallet: kept.wallet,
            from,
            descriptors: kept.descriptors.clone(),
            at,
            refuge,
            label: item.label.clone(),
            ack,
            inputs,
            pay_to,
            amount,
            fee,
            stamp,
            read: balance.reads(),
            opened: self.opened,
        })
    }

    /// A Build that never ran (its thread could not start): the lock is
    /// given back and nothing else changes.
    pub fn abandon_build(&mut self, node: &mut Node, call: BuildCall) {
        call.abandon(node);
        self.building = false;
    }

    /// A Build ended: the node takes its end (row N6 and the session tip),
    /// and Send its result.
    pub fn finish_build(&mut self, node: &mut Node, done: BuildDone) {
        let BuildDone {
            ticket,
            end,
            outcome,
            ismine,
            d_none,
            stamp,
            read,
            opened,
        } = done;
        let reply = end.reply.clone();
        node.finish_job(ticket, end);
        self.building = false;
        if opened != self.opened {
            // Send was reopened (another wallet, or none) while this Build ran: its result,
            // fallback block and Pay to checks belong to the Send that started it.
            return;
        }
        if d_none == Some(false) {
            // d(k) is an epoch now: the block goes and the Change rule applies.
            self.fallback = None;
        }
        if let Some(m) = ismine {
            self.ismine = m;
        }
        let any_time = self
            .from
            .as_deref()
            .map(|l| any_time_words(l, self.roles_known))
            .unwrap_or_default();
        let shows = match (outcome, reply) {
            (_, Some(Reply::NotReachable { .. })) => {
                // Row E18: a PSBT not yet saved is dropped.
                self.result = None;
                return;
            }
            (_, Some(r @ (Reply::JobError { .. } | Reply::TipCheckFailed { .. }))) => {
                let lines: Vec<String> = r.text().into_iter().collect();
                if self.keep_beside(stamp, &lines) {
                    return;
                }
                Shows::Text(lines)
            }
            (_, Some(r)) => Shows::Text(r.text().into_iter().collect()),
            (build::Outcome::Built(built), None) => Shows::Built {
                built: *built,
                saved: None,
                failed: Vec::new(),
                read,
            },
            (build::Outcome::PayToInvalid, None) => {
                self.pay_to_invalid = true;
                self.result = None;
                return;
            }
            (build::Outcome::PayToUnknownType, None) => {
                self.pay_to_unknown = true;
                self.result = None;
                return;
            }
            (build::Outcome::SumShort(s), None) => {
                self.sum_short = Some(s);
                self.result = None;
                return;
            }
            (build::Outcome::NoMember { name }, None) => {
                Shows::Text(vec![crate::balance::texts::no_member_for(&name)])
            }
            (build::Outcome::NoUnused { name }, None) => {
                Shows::Text(vec![crate::balance::texts::no_unused_for(&name)])
            }
            (build::Outcome::Disagree { index, shown, name }, None) => Shows::Change {
                lines: vec![crate::balance::texts::disagree_for(&name, index)],
                shown,
            },
            (build::Outcome::DepositRefused(line), None) => Shows::Text(vec![line]),
            (build::Outcome::Fallback { kind, mut text }, None) => {
                if let Some(label) = &self.from {
                    fallback::name_the_wait(&mut text, label, self.roles_known);
                }
                // Drawn unacknowledged; the Build stopped before any hand-out.
                self.fallback = Some(Fallback {
                    kind,
                    text,
                    sentence: String::new(),
                    ticked: false,
                });
                self.result = None;
                return;
            }
            (build::Outcome::Refused { shown }, None) => Shows::Change {
                lines: Vec::new(),
                shown,
            },
            (build::Outcome::Unreadable(m), None) => {
                let lines = vec![crate::balance::read::unreadable_text(m)];
                if self.keep_beside(stamp, &lines) {
                    return;
                }
                Shows::Text(lines)
            }
            (build::Outcome::Mismatch, None) => {
                Shows::Text(vec![crate::variants::PSBT_CHECK_FAILED.to_owned()])
            }
            (build::Outcome::Ended, None) => {
                self.result = None;
                return;
            }
        };
        self.result = Some(Latest {
            stamp,
            shows,
            any_time,
        });
    }

    /// A Build pressed again ended by row R10 or R14 (§12.1 rows E24, E34)
    /// or by a result it cannot use: a Review built under the same Watching
    /// stays, with `lines` beside it, as ruling MR-2 keeps a Minted card
    /// (D23-7 STOP 1 (c), ratified, Brian 2026-10-21 ratification batch).
    /// Returns whether it was kept.
    fn keep_beside(&mut self, stamp: WatchStamp, lines: &[String]) -> bool {
        match &mut self.result {
            Some(Latest {
                stamp: kept,
                shows: Shows::Built { failed, .. },
                ..
            }) if *kept == stamp => {
                *failed = lines.to_vec();
                true
            }
            _ => false,
        }
    }

    /// Press "Build PSBT" and run the Build on this thread (which the
    /// caller gives `STACK_BYTES` of stack).
    pub fn build(
        &mut self,
        balance: &BalanceModel,
        restore: &RestoreModel,
        node: &mut Node,
        core: &mut dyn Core,
        clock: &dyn Clock,
        api: &dyn AddressApi,
    ) -> std::result::Result<(), Gate> {
        let call = self.begin_build(balance, restore, node)?;
        let done = run_build(call, core, clock, api);
        self.finish_build(node, done);
        Ok(())
    }

    /// The PSBT held, while its Review is shown.
    pub fn psbt(
        &self,
        balance: &BalanceModel,
        restore: &RestoreModel,
        node: &Node,
    ) -> Option<&[u8]> {
        if !self.gate(balance, restore, node).enabled {
            return None;
        }
        match &self.shown_result(restore, node)?.shows {
            Shows::Built { built, read, .. }
                if !self.coins_gone(built, *read, balance, restore, node) =>
            {
                Some(&built.psbt)
            }
            _ => None,
        }
    }

    /// The save dialog's starting path: `unsigned.psbt` in `home` (PMD-4).
    pub fn save_dialog_path(&self, home: &Path) -> PathBuf {
        home.join(SAVE_DEFAULT_NAME)
    }

    /// "Save" in the save dialog (and, with `replace`, the replace
    /// question's "Replace"): the PSBT's bytes, the BIP 174 binary form.
    pub fn save(
        &mut self,
        balance: &BalanceModel,
        restore: &RestoreModel,
        node: &Node,
        path: &Path,
        replace: bool,
    ) -> SaveResult {
        let Some(bytes) = self.psbt(balance, restore, node).map(<[u8]>::to_vec) else {
            return SaveResult::NothingToSave;
        };
        if !replace && path.exists() {
            return SaveResult::AskReplace;
        }
        match crate::saveload::file::write_private(path, &bytes) {
            Ok(()) => {
                if let Some(Latest {
                    shows: Shows::Built { saved, .. },
                    ..
                }) = &mut self.result
                {
                    *saved = Some(path.to_path_buf());
                }
                SaveResult::Saved
            }
            Err(e) => SaveResult::Failed(save_failed(&path.display().to_string(), &e.to_string())),
        }
    }
}
