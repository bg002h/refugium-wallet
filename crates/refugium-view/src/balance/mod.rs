//! Balance and Receive this round (plan lane D23, D23-6; UI spec §12.2): a
//! pure model over the session's [`Node`] and the round's
//! [`RestoreModel`]. "What Balance shows" (its conditions, then items 1 to
//! 8, the first that applies), the Balance read and the Receive read (each a
//! job, run only when the holder opens the screen or presses Refresh:
//! ruling S1), whole satoshis ([`amount`]) and Receive's items 1 to 4. It
//! reads no clock and has no timer: the read line's time and the
//! elapsed-time display's clock value are given to it.

pub mod amount;
pub mod choice;
pub mod plain;
pub(crate) mod read;
pub(crate) mod receive;
pub mod texts;
pub mod title;

use std::fmt;
use std::time::Duration;

use refugium_node::core::Core;
use refugium_node::job::JobKind;
use refugium_node::node::{Clock, Node};
use refugium_node::reply::Reply;

pub use amount::{UNIT, sats, sbtc};
pub use read::{MemberRow, ReadCall, ReadDone, epoch_calls, first_epoch, run_read};
pub use receive::{
    AddressApi, FirstEpoch, LAST_INDEX, MEMBER_00_PREFIX, RealAddressApi, ReceiveCall, ReceiveDone,
    ReceiveStart, receive_descriptor, receive_gate, receive_limit, receive_warnings, run_receive,
};
pub use texts::*;

use crate::create::Gate;
use crate::mr_panel::{CallState, Shown};
use crate::restore::{Amounts, RestoreModel, WatchStamp};

/// This computer's local time, hours and minutes, when a read ended (the
/// screen gives it; the model reads no clock).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClockTime {
    /// 0 to 23.
    pub hour: u8,
    /// 0 to 59.
    pub minute: u8,
}

impl fmt::Display for ClockTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hour, self.minute)
    }
}

/// The amounts Balance shows from its latest read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sums {
    /// Confirmed: the counted outputs with 1 confirmation or more.
    pub confirmed: u64,
    /// Unconfirmed: the counted outputs with 0 confirmations.
    pub unconfirmed: u64,
    /// The members with funds, in the export's order.
    pub members: Vec<MemberRow>,
    /// The members with nothing, in the export's order.
    pub empty: Vec<MemberRow>,
    /// The rows with funds: one per refuge and epoch (D24-E38), in the export's
    /// order of its first member.
    pub rows: Vec<TitleRow>,
    /// The rows with nothing, in the same order (folded).
    pub empty_rows: Vec<TitleRow>,
    /// "Show epochs with no funds (<n>)", when there are any.
    pub fold: Option<String>,
    /// T-DB-08, one line per member with funds that the grid places in no cell, in the export's order.
    pub unplaced: Vec<String>,
    /// The `getbalances` check line, when the difference is not 0.
    pub core_line: Option<String>,
    /// "Read from Bitcoin Core at <hh:mm>, block <blocks>. …".
    pub read_line: String,
}

/// One Balance row (D24-E38): a refuge and epoch with its title line, the labels
/// of its members and the sums of its members.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleRow {
    /// The title line as shown; empty for a member whose label names no
    /// refuge and epoch (its label is then the row's only line).
    pub title: String,
    /// The title line as spoken.
    pub spoken: String,
    /// The labels of its members with funds, in order; an empty row's first
    /// member's label.
    pub labels: Vec<String>,
    /// [W3e] Its labels in plain words, each distinct line once; empty when
    /// one of them is not a form the rule reads (its labels then show).
    pub plain: Vec<String>,
    /// Its members' outputs with 1 confirmation or more, in satoshis.
    pub confirmed: u64,
    /// Its members' outputs with 0 confirmations, in satoshis.
    pub unconfirmed: u64,
    /// The wallet (k, e) of this row: its refuge's shape number and its epoch;
    /// `None` for a row whose label names no refuge and epoch.
    pub key: Option<(usize, u64)>,
    /// The refuge's name as written (`<R>`, SP-2), empty when `key` is `None`.
    pub refuge: String,
}

impl TitleRow {
    /// [`Self::confirmed`] with 8 decimals and "sBTC".
    pub fn confirmed_text(&self) -> String {
        sbtc(self.confirmed)
    }

    /// [`Self::unconfirmed`] with 8 decimals and "sBTC".
    pub fn unconfirmed_text(&self) -> String {
        sbtc(self.unconfirmed)
    }
}

/// The rows of `members` (D24-E38): members of one refuge and epoch share a
/// row; a member whose label names no refuge and epoch has a row of its own.
fn title_rows(
    members: &[MemberRow],
    refuges: &[String],
    roles_known: bool,
) -> (Vec<TitleRow>, Vec<TitleRow>) {
    struct Group<'a> {
        key: Option<(usize, u64)>,
        refuge: String,
        title: String,
        spoken: String,
        members: Vec<&'a MemberRow>,
    }
    let mut groups: Vec<Group<'_>> = Vec::new();
    for m in members {
        let titled = title::title_of(refuges, &m.label);
        let key = titled
            .as_ref()
            .and_then(|_| Some((title::shape_of(&m.label)?, title::member_of(&m.label)?.0)));
        match groups.iter_mut().find(|g| key.is_some() && g.key == key) {
            Some(g) => g.members.push(m),
            None => {
                let (title, spoken) = titled.unwrap_or_default();
                let refuge = key
                    .and_then(|(k, _)| refuges.get(k).cloned())
                    .unwrap_or_default();
                groups.push(Group {
                    key,
                    refuge,
                    title,
                    spoken,
                    members: vec![m],
                });
            }
        }
    }
    let funded = |m: &&&MemberRow| m.confirmed > 0 || m.unconfirmed > 0;
    groups
        .into_iter()
        .map(|g| {
            let mut labels: Vec<String> = g
                .members
                .iter()
                .filter(funded)
                .map(|m| m.label.clone())
                .collect();
            if labels.is_empty() {
                labels = g
                    .members
                    .first()
                    .map(|m| m.label.clone())
                    .into_iter()
                    .collect();
            }
            let plain = plain_lines(&labels, roles_known);
            TitleRow {
                title: g.title,
                spoken: g.spoken,
                labels,
                plain,
                confirmed: g.members.iter().map(|m| m.confirmed).sum(),
                unconfirmed: g.members.iter().map(|m| m.unconfirmed).sum(),
                key: g.key,
                refuge: g.refuge,
            }
        })
        .partition(|r| r.confirmed > 0 || r.unconfirmed > 0)
}

/// [W3e] `labels` in plain words, each distinct line once; empty when one
/// label is not a form [`plain::plain_conditions`] reads.
pub fn plain_lines(labels: &[String], roles_known: bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for l in labels {
        match plain::plain_conditions(l, roles_known) {
            Some(p) if !out.contains(&p) => out.push(p),
            Some(_) => {}
            None => return Vec::new(),
        }
    }
    out
}

/// What Balance shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalanceView {
    /// The item of "What Balance shows" in place of every amount (1 to 8),
    /// or `None` when it shows amounts.
    pub item: Option<u8>,
    /// That item's text, in order.
    pub lines: Vec<String>,
    /// The first line (the rescan text, item 3) is shown in amber.
    pub amber: bool,
    /// The elapsed-time display's two lines, under the text (items 3, 4).
    pub elapsed: Vec<String>,
    /// The amounts, when it shows them.
    pub sums: Option<Sums>,
    /// Recheck balance.
    pub refresh: Gate,
    /// The dashboard's total line (T-DB-02, or T-DB-03 with no read with amounts).
    pub total_line: String,
    /// The dashboard panel's button (T-EN-02) when no kept results exist.
    pub enter_button: Option<String>,
}

/// Receive's state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReceiveState {
    /// Balance shows no amounts: its text in place of the address.
    BalanceText,
    /// No Receive read since Balance began showing these amounts.
    Waiting,
    /// Item 4: equal addresses.
    AddressReady,
    /// Item 2: no index 0 to 999 unused.
    NoUnusedAddress,
    /// Item 4: different addresses, or no value with code 0.
    AddressesDisagree,
    /// Item 4: §4.1.1's refusal or usage state.
    Refused(CallState),
    /// PMD-7b: no member (0, 0) receive descriptor.
    NoMember00,
    /// The read ended by row R10 or R14: that row's text.
    ReadFailed,
    /// mr refused to identify the deposit epoch.
    DepositRefused,
    /// Receive requires fresh consent before any address lookup.
    NeedsTick,
}

/// What Receive shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiveView {
    /// The state.
    pub state: ReceiveState,
    /// Its text, in place of the address.
    pub lines: Vec<String>,
    /// The first line is shown in amber (Balance's rescan text).
    pub amber: bool,
    /// The elapsed-time display's lines, under Balance's text.
    pub elapsed: Vec<String>,
    /// The address, in full (Address ready only).
    pub address: Option<String>,
    /// The address's index.
    pub index: Option<u32>,
    /// `api::address`'s panel and §4.1.1's lead lines.
    pub shown: Option<Shown>,
    /// Address ready's amber block: mr's trailer line, the no-signer line,
    /// and after a Check that ended in an amber state the lines of mr's that
    /// step 5 repeated (`restore::Step5::lines`).
    pub amber_block: Vec<String>,
    /// "Shown until a payment to it arrives. …" (Address ready).
    pub until: Option<&'static str>,
    /// Refresh.
    pub refresh: Gate,
    /// The wallet (k, e) the read handed out for; `None` while no read shows.
    pub wallet: Option<(usize, u64)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Read {
    /// The sums shown, and the read they came from (Send's From, MD24-10).
    Counted(Sums, Box<read::Counted>),
    Scanning(u32),
    Failed(String),
}

#[derive(Clone, Debug)]
struct ReadAt {
    stamp: WatchStamp,
    read: Read,
}

#[derive(Clone, Debug)]
enum Recv {
    Outcome(receive::Outcome),
    Failed(String),
}

#[derive(Clone, Debug)]
struct RecvAt {
    stamp: WatchStamp,
    recv: Recv,
    /// The wallet (k, e) the read handed out for.
    wallet: (usize, u64),
    /// `<W>`: "<R>, <E>".
    name: String,
}

/// Balance and Receive, this session (nothing is stored).
#[derive(Debug, Default)]
pub struct BalanceModel {
    read: Option<ReadAt>,
    /// How many reads ended with a result this session (a Build records
    /// the count it started at).
    reads: u64,
    recv: Option<RecvAt>,
    receive_ack: Option<(usize, u64, crate::epoch::Kind)>,
    /// The wallet a Recheck balance press runs its Receive read for after the Balance read
    /// (SP-7); set while the two jobs are one press.
    chain: Option<(usize, u64)>,
}

/// `<W>` (SP-2): "<R>, <E>"; `<E>` alone when the refuge has no name.
pub(crate) fn wallet_name(refuge: &str, e: u64) -> String {
    let e = crate::dashboard::format::epoch_title(e);
    if refuge.is_empty() {
        e
    } else {
        format!("{refuge}, {e}")
    }
}

/// The grid's wallet (k, e, s) of a member's receive label: `None` when the label names no `member (e, s)` or no
/// final `shape k`, so the grid has no cell for it (its funds show as T-DB-08).
pub(crate) fn grid_place(label: &str) -> Option<(usize, u64, usize)> {
    let (e, s) = title::member_of(label)?;
    Some((title::shape_of(label)?, e, s))
}

fn sums_of(c: &read::Counted, at: ClockTime) -> Sums {
    let confirmed = c.members.iter().map(|m| m.confirmed).sum();
    let unconfirmed = c.members.iter().map(|m| m.unconfirmed).sum();
    let (members, empty): (Vec<MemberRow>, Vec<MemberRow>) = c
        .members
        .iter()
        .cloned()
        .partition(|m| m.confirmed > 0 || m.unconfirmed > 0);
    let (rows, empty_rows) = title_rows(&c.members, &c.refuges, c.roles_known);
    Sums {
        confirmed,
        unconfirmed,
        fold: (!empty_rows.is_empty()).then(|| fold_label(empty_rows.len())),
        members,
        empty,
        rows,
        empty_rows,
        unplaced: c
            .members
            .iter()
            .filter(|m| m.confirmed > 0 || m.unconfirmed > 0)
            .filter(|m| grid_place(&m.label).is_none())
            .map(|m| unplaced_line(&sbtc(m.confirmed.saturating_add(m.unconfirmed)), &m.label))
            .collect(),
        core_line: (c.difference != 0).then(|| core_line(&amount::signed(c.difference))),
        read_line: read_line(at, c.blocks),
    }
}

/// The text a reply that ended a read shows in place of its result (rows
/// R10 and R14); `None` for a reply of rows R1 to R4, R12 and R13, which
/// make the node Node not reachable (item 1).
fn reply_text(reply: &Reply) -> Option<String> {
    match reply {
        Reply::JobError { .. } | Reply::TipCheckFailed { .. } => reply.text(),
        _ => None,
    }
}

impl BalanceModel {
    /// Balance and Receive with no read.
    pub fn new() -> Self {
        BalanceModel::default()
    }

    fn read_now(&self, stamp: Option<WatchStamp>) -> Option<&Read> {
        self.read
            .as_ref()
            .filter(|r| Some(r.stamp) == stamp)
            .map(|r| &r.read)
    }

    /// What Balance shows: amounts only while the node is Synced, the kept
    /// results exist, the latest run ended at Watching, and Balance's latest
    /// read was made after that run reached Watching, passed checks 5 to 7,
    /// found `scanning` false and ended with no error; otherwise the first
    /// of items 1 to 8 that applies. `now` is the monotonic clock value the
    /// elapsed-time display is drawn at.
    pub fn balance(&self, restore: &RestoreModel, node: &Node, now: Duration) -> BalanceView {
        let mut v = self.shown(restore, node, now);
        v.refresh = self.refresh_gate(restore, node);
        v
    }

    /// [`Self::balance`] with no Refresh gate.
    fn shown(&self, restore: &RestoreModel, node: &Node, now: Duration) -> BalanceView {
        let mut v = BalanceView {
            item: None,
            lines: Vec::new(),
            amber: false,
            elapsed: Vec::new(),
            sums: None,
            refresh: Gate::on(),
            total_line: String::new(),
            enter_button: None,
        };
        let (item, lines) = match restore.amounts(node) {
            Amounts::NodeText(t) => (1, vec![t]),
            Amounts::CheckAgain => (2, vec![CHECK_AGAIN_TEXT.to_owned()]),
            Amounts::Rescanning => {
                v.amber = true;
                v.elapsed = restore.step6(node, now).elapsed;
                (3, vec![crate::restore::RESCAN_TEXT.to_owned()])
            }
            Amounts::RunInProgress => {
                v.elapsed = restore.step6(node, now).elapsed;
                (
                    4,
                    vec![
                        node.job_line().unwrap_or(JobKind::Run.line()).to_owned(),
                        AMOUNTS_SHOW_TEXT.to_owned(),
                    ],
                )
            }
            Amounts::RunEnded(_) => {
                let mut l = restore.latest_run_lines(node);
                l.push(OPEN_STEP6_TEXT.to_owned());
                (5, l)
            }
            Amounts::Watching => match self.read_now(restore.watch_stamp(node)) {
                Some(Read::Counted(s, _)) => {
                    v.total_line = total_line(s.confirmed, s.unconfirmed);
                    v.sums = Some(s.clone());
                    return v;
                }
                Some(Read::Scanning(p)) => (6, vec![read_scanning_text(*p)]),
                Some(Read::Failed(t)) => (7, vec![t.clone()]),
                None => (8, vec![PRESS_RECHECK_TEXT.to_owned()]),
            },
        };
        v.item = Some(item);
        v.lines = lines;
        v.total_line = TOTAL_NOT_READ_TEXT.to_owned();
        // No kept results (item 2): the panel adds T-EN-02 (SP-6).
        v.enter_button = (item == 2).then(|| ENTER_RESTORE_LABEL.to_owned());
        v
    }

    /// Balance's Refresh (and whether opening Balance reads): while a job
    /// runs, disabled with its line; enabled while the node is Synced, the
    /// kept results exist and the latest run ended at Watching; otherwise
    /// disabled with the text Balance shows (MD24-5).
    pub fn refresh_gate(&self, restore: &RestoreModel, node: &Node) -> Gate {
        if let Some(line) = node.job_line() {
            // The Receive read a Recheck balance press chains to its Balance read is that
            // press's second job: the button stays dimmed with no other text (SP-7).
            if self.chain.is_some() && node.running() == Some(JobKind::ReceiveRead) {
                return Gate::off(JobKind::BalanceRead.line());
            }
            return Gate::off(line);
        }
        if restore.watch_stamp(node).is_some() {
            return Gate::on();
        }
        let v = self.shown(restore, node, Duration::ZERO);
        Gate::off(v.lines.join("\n"))
    }

    /// Start a Balance read (opening Balance, or its Refresh).
    pub fn begin_read(
        &mut self,
        restore: &RestoreModel,
        node: &mut Node,
    ) -> Result<ReadCall, Gate> {
        let gate = self.refresh_gate(restore, node);
        if !gate.enabled {
            return Err(gate);
        }
        let (Some(stamp), Some(kept)) = (restore.watch_stamp(node), restore.kept(node)) else {
            return Err(gate);
        };
        let card = restore
            .kept_inputs(node)
            .map(|(i, _)| i.card.clone())
            .unwrap_or_default();
        let ticket = node
            .begin_job(JobKind::BalanceRead)
            .map_err(|_| self.refresh_gate(restore, node))?;
        Ok(ReadCall {
            ticket,
            wallet: kept.wallet,
            descriptors: kept.descriptors,
            refuges: kept.refuges,
            roles_known: kept.roles_known,
            card,
            stamp,
            payments_out: false,
        })
    }

    /// A Balance read ended at local time `at`: the node takes its end (row
    /// N6), and Balance its result.
    pub fn finish_read(&mut self, node: &mut Node, done: ReadDone, at: ClockTime) {
        let ReadDone {
            ticket,
            end,
            outcome,
            stamp,
        } = done;
        let reply = end.reply.clone();
        node.finish_job(ticket, end);
        let read = match (outcome, reply) {
            (_, Some(r)) => match reply_text(&r) {
                Some(t) => Read::Failed(t),
                None => {
                    // Rows R1 to R4, R12, R13: no result (item 1, then 2).
                    self.read = None;
                    return;
                }
            },
            (read::Outcome::Counted(c), None) => Read::Counted(sums_of(&c, at), c),
            (read::Outcome::Scanning(p), None) => Read::Scanning(p),
            (read::Outcome::Unreadable(m), None) => Read::Failed(read::unreadable_text(m)),
            (read::Outcome::Ended, None) => return,
        };
        if self.read.as_ref().is_none_or(|old| old.stamp != stamp) {
            self.forget_receive();
        }
        if let Read::Counted(_, c) = &read {
            Self::retain_ack(&mut self.receive_ack, &c.epochs);
            self.drop_tick_result();
        }
        self.reads += 1;
        self.read = Some(ReadAt { stamp, read });
    }

    /// How many reads ended with a result this session.
    pub(crate) fn reads(&self) -> u64 {
        self.reads
    }

    /// Open Balance, or press its Refresh, and run the read on this thread.
    pub fn read(
        &mut self,
        restore: &RestoreModel,
        node: &mut Node,
        core: &mut dyn Core,
        clock: &dyn Clock,
        at: ClockTime,
        api: &dyn AddressApi,
    ) -> Result<(), Gate> {
        let call = self.begin_read(restore, node)?;
        let done = run_read(call, core, clock, api);
        self.finish_read(node, done, at);
        Ok(())
    }

    /// Balance's latest read, while Balance shows its amounts: each member's
    /// row and its count of outputs with 1 confirmation or more, in the
    /// export's order (§12.3 From: "from Balance's latest read").
    pub(crate) fn latest_counted(
        &self,
        restore: &RestoreModel,
        node: &Node,
    ) -> Option<&read::Counted> {
        if restore.amounts(node) != Amounts::Watching {
            return None;
        }
        match self.read_now(restore.watch_stamp(node)) {
            Some(Read::Counted(_, c)) => Some(c.as_ref()),
            _ => None,
        }
    }

    /// d(k), o(k) and the tip of the latest Recheck balance read, while it shows amounts (SP-7):
    /// every screen uses them until the next read. A Build does not replace them; a Continue does
    /// for refuge k ([`Self::replace_epochs`]), and so does a Receive read whose d(k) at its own tip
    /// is not the held one (Brian 2026-11-28).
    pub fn epoch_values(
        &self,
        restore: &RestoreModel,
        node: &Node,
    ) -> Option<&crate::epoch::EpochValues> {
        self.latest_counted(restore, node).map(|c| &c.epochs)
    }

    /// Whether the latest read found a payment out with 0 confirmations; `None` when it did not
    /// ask ([`ReadCall::ask_payments_out`]) or could not read the answer.
    pub fn unconfirmed_out(&self, restore: &RestoreModel, node: &Node) -> Option<bool> {
        self.latest_counted(restore, node)
            .and_then(|c| c.unconfirmed_out)
    }

    /// The money of the latest read that [`Self::grid_read`] does not hold, as lines: Balance's
    /// own, and one for newly mined coins.
    pub fn not_placed(&self, restore: &RestoreModel, node: &Node) -> Vec<String> {
        let mut out: Vec<String> = self
            .balance(restore, node, Duration::ZERO)
            .sums
            .map(|s| s.unplaced.into_iter().chain(s.core_line).collect())
            .unwrap_or_default();
        if let Some(mined) = self
            .latest_counted(restore, node)
            .and_then(|c| c.immature)
            .filter(|&v| v > 0)
        {
            out.push(refugium_words::kits_care::KP_86_MINED.replace("<amount>", &sbtc(mined)));
        }
        out
    }

    /// The latest read with amounts as the grid takes it (design/SPEC_grid.md GR-21 item 11):
    /// every receive member with its label and counted outputs, `<R>` by shape, and the tip,
    /// d(k) and o(k) of the read; `None` without a read with amounts.
    pub fn grid_read(
        &self,
        restore: &RestoreModel,
        node: &Node,
    ) -> Option<crate::dashboard::grid::GridRead> {
        use crate::dashboard::grid::{GridCoin, GridWallet};
        let c = self.latest_counted(restore, node)?;
        let kept = restore.kept(node)?;
        let (labels, _) = read::members(&kept.descriptors);
        let mut wallets: Vec<GridWallet> = vec![];
        for (i, label) in labels.iter().enumerate() {
            if labels[..i].contains(label) {
                continue;
            }
            let Some((k, e, s)) = grid_place(label) else {
                continue;
            };
            let coins = c.coins.get(i).map(Vec::as_slice).unwrap_or_default();
            let outs = c
                .coin_outpoints
                .get(i)
                .map(Vec::as_slice)
                .unwrap_or_default();
            wallets.push(GridWallet {
                descriptor: kept
                    .descriptors
                    .iter()
                    .find(|w| !w.change && w.label == *label)
                    .map(|w| w.descriptor.clone())
                    .unwrap_or_default(),
                k,
                e,
                s,
                label: label.clone(),
                coins: coins
                    .iter()
                    .enumerate()
                    .map(|(j, coin)| {
                        let (txid, vout) = outs.get(j).cloned().flatten().unwrap_or_default();
                        GridCoin {
                            before: coin.before,
                            sats: coin.sats,
                            confirmations: coin.confirmations,
                            txid,
                            vout: u32::try_from(vout).unwrap_or(u32::MAX),
                            time: coin.block_time,
                        }
                    })
                    .collect(),
            });
        }
        // A funded member with no place, or with the label of an earlier one, was passed over
        // above.
        let complete = c.difference == 0
            && c.immature == Some(0)
            && c.members.iter().enumerate().all(|(i, m)| {
                (m.confirmed == 0 && m.unconfirmed == 0)
                    || (grid_place(&m.label).is_some()
                        && !c.members[..i].iter().any(|o| o.label == m.label))
            });
        Some(crate::dashboard::grid::GridRead {
            complete,
            roles_known: kept.roles_known,
            refuges: c.refuges.clone(),
            wallets,
            epochs: c.epochs.clone(),
            set_id: kept.set_id.clone(),
        })
    }

    /// Replace refuge k's held d and o, and the tip, by the values a Continue read (SP-11), or a
    /// Receive read whose d(k) moved (Brian 2026-11-28): every screen uses them until the next
    /// Recheck balance. Does nothing without a read with amounts.
    pub(crate) fn replace_epochs(
        &mut self,
        restore: &RestoreModel,
        node: &Node,
        k: usize,
        d: FirstEpoch,
        o: FirstEpoch,
        tip: refugium_node::node::Tip,
    ) {
        if restore.amounts(node) != Amounts::Watching {
            return;
        }
        let stamp = restore.watch_stamp(node);
        let Some(r) = self.read.as_mut().filter(|r| Some(r.stamp) == stamp) else {
            return;
        };
        if let Read::Counted(_, c) = &mut r.read {
            // A coin stays in its block: its confirmations count from the new tip, so that no
            // opening height or date moves with it.
            let before = c.epochs.blocks;
            for coin in c.coins.iter_mut().flatten() {
                if coin.confirmations > 0 {
                    coin.confirmations = (coin.confirmations + tip.blocks)
                        .saturating_sub(before)
                        .max(1);
                }
            }
            c.blocks = tip.blocks;
            c.epochs.blocks = tip.blocks;
            c.epochs.mediantime = tip.mediantime;
            if let Some(x) = c.epochs.d.get_mut(k) {
                *x = d;
            }
            if let Some(x) = c.epochs.o.get_mut(k) {
                *x = o;
            }
            Self::retain_ack(&mut self.receive_ack, &c.epochs);
        }
    }

    /// What wallet (k, e) of refuge `refuge` shows (SP-8 items 1, 2, 4, 5), from the latest read
    /// with amounts; `None` without one or without that wallet's receive descriptor.
    pub fn wallet_screen(
        &self,
        restore: &RestoreModel,
        node: &Node,
        k: usize,
        e: u64,
        refuge: &str,
    ) -> Option<crate::wallet::WalletScreen> {
        let c = self.latest_counted(restore, node)?;
        let kept = restore.kept(node)?;
        let desc = crate::wallet::wallet_descriptor(&kept.descriptors, k, e)?;
        let (labels, _) = read::members(&kept.descriptors);
        let member = labels.iter().position(|l| *l == desc.label)?;
        let coins = c.coins.get(member)?;
        let v = &c.epochs;
        let d = v.d.get(k)?;
        // Move forward has a target: d(k) is an epoch and the kept export lists wallet (k, t).
        let move_target = move_target_listed(
            &kept.descriptors,
            k,
            e,
            d,
            v.limit.get(k).copied().flatten(),
        );
        let mut screen = crate::wallet::wallet_screen(&crate::wallet::WalletInput {
            descriptor: &desc.descriptor,
            refuge,
            e,
            label: &desc.label,
            roles_known: kept.roles_known,
            coins,
            blocks: v.blocks,
            mediantime: v.mediantime,
            kind: v.kind(k, e),
            d,
            move_target,
            date_passed: v.date_passed(k, e),
        });
        if !screen.deposits.is_empty()
            && crate::wallet::locked::Locked::read(&desc.descriptor, &desc.label).is_some()
            && !choice::choosable(&kept.descriptors, v, k).contains(&e)
        {
            screen.deposits.clear();
        }
        // The picture's state is the grid's own cell for the wallet (ring, tag, blocks left).
        let cell = self
            .grid_read(restore, node)
            .and_then(|g| crate::dashboard::grid::Grid::build(&g).cell(k, e).cloned());
        // The picture follows the cell's first coins, a hidden variant's included (GR-17.2).
        let own_first = cell
            .as_ref()
            .is_some_and(|c| c.first.is_some_and(|f| f.slot == 0));
        screen.visual = cell.map(|c| {
            use crate::dashboard::grid::{Tag, lead_blocks};
            use crate::epoch::Kind;
            let ring = c.ring();
            // A date inside the lead can open the coins (a calendar date not reached, or a
            // calendar floor): the wait picture says Move soon, with no arc and no blocks left,
            // as the screen's own T-WS-22 note asks (architect rw169 Q1).
            // The rule is the grid's own (`Cell::soon_date`), so the page and the dashboard agree.
            let date_soon = c.soon_date.is_some();
            let tag = c.tag;
            // No arc when a date opens the coins inside the lead, or once the heirs can spend
            // them (GR-6 "no arc once due"; architect rw169 Q1, s2 M-2).
            let drawn = !date_soon && tag != Some(Tag::OpenToHeir);
            let arc = ring.and_then(|r| r.arc).filter(|_| drawn);
            // Canvas Q12: the ring's centre is months, from the oldest coins' blocks left and the
            // wallet's wait; drawn only with an arc.
            let (ring_n, ring_of) = c
                .first
                .filter(|f| f.l > 0 && arc.is_some())
                .zip(c.reading.as_ref().and_then(|r| r.wait_blocks))
                .map(|(f, wait)| {
                    crate::action::picture::ring_centre(u64::try_from(f.l).unwrap_or(0), wait)
                })
                .unwrap_or_default();
            crate::wallet::Visual {
                ring_n,
                ring_of,
                is_wait: ring.is_some(),
                arc,
                amber: tag.is_some_and(crate::dashboard::grid::Tag::warns),
                tag,
                plenty: c.locked_hover.is_none()
                    && tag == Some(Tag::Funded)
                    && !c.reading.as_ref().is_some_and(|r| r.others_open_now())
                    && match c.first {
                        Some(f) => f.l >= lead_blocks(),
                        None => c.kind != Some(Kind::Open),
                    },
                left: c
                    .first
                    .filter(|f| f.l > 0 && arc.is_some())
                    .map(|f| crate::dashboard::format::int(f.l))
                    .unwrap_or_default(),
            }
        });
        // A lane is captioned the ring's only when the ring draws an arc for this wallet's own
        // first coins (architect rw169 Q2).
        if !(own_first && screen.visual.as_ref().is_some_and(|v| v.arc.is_some())) {
            for l in &mut screen.lanes {
                l.oldest = false;
            }
            screen.lanes_caption.clear();
        }
        Some(screen)
    }

    /// The actions card of wallet (k, e) of refuge `refuge` (SP-8 item 6): all four off with the
    /// panel's text (SP-6) while no read with amounts exists; empty when the wallet has no
    /// receive descriptor in the kept export.
    pub fn wallet_actions(
        &self,
        restore: &RestoreModel,
        node: &Node,
        k: usize,
        e: u64,
        refuge: &str,
    ) -> crate::wallet::Actions {
        let none = FirstEpoch::None;
        let Some(c) = self.latest_counted(restore, node) else {
            let panel = self.shown(restore, node, Duration::ZERO).lines.join("\n");
            return crate::wallet::actions(&crate::wallet::ActionsInput {
                locked_send: None,
                never_opens: false,
                refuge,
                e,
                no_read: Some(&panel),
                reading: None,
                descriptor: "",
                confirmed_coins: false,
                independent_path_open: false,
                d: &none,
                suggested: None,
                receive_listed: false,
                receive_kind: None,
                receive_ack: false,
                needs_tick_read: false,
                kind: None,
                target_listed: false,
                target_pending: false,
                no_any_time_text: crate::send::texts::NO_ANYTIME_TEXT,
            });
        };
        let Some(kept) = restore.kept(node) else {
            return crate::wallet::Actions::default();
        };
        let Some(desc) = crate::wallet::wallet_descriptor(&kept.descriptors, k, e) else {
            return crate::wallet::Actions::default();
        };
        let (labels, _) = read::members(&kept.descriptors);
        let coins = labels
            .iter()
            .position(|l| *l == desc.label)
            .and_then(|m| c.coins.get(m))
            .map(|c| c.as_slice())
            .unwrap_or_default();
        let v = &c.epochs;
        let Some(d) = v.d.get(k) else {
            return crate::wallet::Actions::default();
        };
        let limit = v.limit.get(k).copied().flatten();
        let target_listed = move_target_listed(&kept.descriptors, k, e, d, limit);
        let target_pending = move_target_pending(&kept.descriptors, k, e, d, limit);
        let reading = crate::wallet::read_label(&desc.label);
        let listed = choice::choosable(&kept.descriptors, v, k);
        let receive_kind = v.o.get(k).and_then(|o| choice::receive_kind(e, d, o));
        crate::wallet::actions(&crate::wallet::ActionsInput {
            locked_send: crate::wallet::locked::Locked::read(&desc.descriptor, &desc.label).map(
                |l| {
                    let tip = crate::dashboard::format::Tip {
                        height: v.blocks as i64,
                        time: v.mediantime as i64,
                    };
                    let at = coins
                        .iter()
                        .max_by_key(|c| c.confirmations)
                        .map(|c| crate::wallet::locked::CoinAt::at(tip, c.confirmations, c.before))
                        .unwrap_or(crate::wallet::locked::CoinAt::New);
                    if l.opens(at, tip) == crate::wallet::locked::Opens::Now {
                        Ok(())
                    } else {
                        Err(l.note(at, tip).body)
                    }
                },
            ),
            never_opens: crate::wallet::locked::never_opens(desc, v.blocks, v.mediantime),
            suggested: choice::suggested(&listed, d),
            receive_listed: listed.contains(&e),
            receive_kind,
            receive_ack: receive_kind.is_some_and(|kind| self.receive_ack == Some((k, e, kind))),
            needs_tick_read: self.recv.as_ref().is_some_and(|r| {
                r.wallet == (k, e)
                    && Some(r.stamp) == restore.watch_stamp(node)
                    && matches!(&r.recv, Recv::Outcome(receive::Outcome::NeedsTick { .. }))
            }),
            refuge,
            e,
            no_read: None,
            reading: reading.as_ref(),
            independent_path_open: reading
                .as_ref()
                .is_some_and(|r| r.independent_path_open(v.blocks, v.mediantime)),
            descriptor: &desc.descriptor,
            confirmed_coins: coins.iter().any(|c| c.confirmations >= 1),
            d,
            kind: v.kind(k, e),
            target_listed,
            target_pending,
            no_any_time_text: crate::send::texts::NO_ANYTIME_TEXT,
        })
    }

    /// mr's failure line d(k) was refused with in the latest read (the text of mr's panel under
    /// the actions card), if it was refused.
    pub fn wallet_refusal(&self, restore: &RestoreModel, node: &Node, k: usize) -> Option<String> {
        match self.epoch_values(restore, node)?.d.get(k)? {
            FirstEpoch::Refused(line) => Some(line.clone()),
            _ => None,
        }
    }

    /// What the dashboard header's Receive does (SP-9).
    ///
    /// Keep the first occurrence of each refuge, funded rows before empty rows.
    pub fn receive_entry(
        &self,
        restore: &RestoreModel,
        node: &Node,
        expanded: &[usize],
    ) -> crate::wallet::ReceiveEntry {
        use crate::wallet::{ReceiveEntry, picker};
        let shown = self.shown(restore, node, Duration::ZERO);
        let (Some(c), Some(sums), Some(kept)) = (
            self.latest_counted(restore, node),
            &shown.sums,
            restore.kept(node),
        ) else {
            return ReceiveEntry::Off(shown.lines.join("\n"));
        };
        let mut seen = std::collections::BTreeSet::new();
        let names: Vec<_> = sums
            .rows
            .iter()
            .chain(&sums.empty_rows)
            .filter_map(|r| {
                let (k, _) = r.key?;
                seen.insert(k).then_some((k, r.refuge.as_str()))
            })
            .collect();
        picker::entry(
            &names,
            &kept.descriptors,
            &c.epochs,
            kept.roles_known,
            expanded,
        )
    }

    /// Open Balance: a read when Refresh is enabled; otherwise no call.
    pub fn open(
        &mut self,
        restore: &RestoreModel,
        node: &mut Node,
        core: &mut dyn Core,
        clock: &dyn Clock,
        at: ClockTime,
        api: &dyn AddressApi,
    ) -> Result<(), Gate> {
        self.read(restore, node, core, clock, at, api)
    }

    // ---- Receive ----------------------------------------------------------------------

    /// Receive's Refresh (and whether opening Receive reads): while a job
    /// runs, disabled with its line; enabled only while Balance shows
    /// amounts; otherwise disabled with Balance's text.
    pub fn receive_gate(&self, restore: &RestoreModel, node: &Node) -> Gate {
        if let Some(line) = node.job_line() {
            return Gate::off(line);
        }
        let v = self.shown(restore, node, Duration::ZERO);
        if v.item.is_none() {
            Gate::on()
        } else {
            Gate::off(v.lines.join("\n"))
        }
    }

    /// Start a Recheck read for the default wallet (0, 0). For a selected wallet use `begin_receive_wallet`.
    pub fn begin_receive(
        &mut self,
        restore: &RestoreModel,
        node: &mut Node,
    ) -> Result<ReceiveCall, Gate> {
        self.begin_receive_wallet(restore, node, 0, 0, ReceiveStart::Recheck)
    }

    /// Start a Receive read for wallet (k, e) (SP-9), started by `start` (its button's name is
    /// what row R14's text says to press).
    pub fn begin_receive_wallet(
        &mut self,
        restore: &RestoreModel,
        node: &mut Node,
        k: usize,
        e: u64,
        start: ReceiveStart,
    ) -> Result<ReceiveCall, Gate> {
        let gate = self.receive_gate(restore, node);
        if !gate.enabled {
            return Err(gate);
        }
        let (Some(stamp), Some(kept), Some((inputs, _))) = (
            restore.watch_stamp(node),
            restore.kept(node),
            restore.kept_inputs(node),
        ) else {
            return Err(gate);
        };
        let inputs = inputs.clone();
        let r = crate::wallet::wallet_descriptor(&kept.descriptors, k, e).cloned();
        let refuge = kept.refuges.get(k).cloned().unwrap_or_default();
        let name = wallet_name(&refuge, e);
        let button = match start {
            ReceiveStart::Recheck => RECHECK_LABEL,
            ReceiveStart::ShowNext => SHOW_NEXT_LABEL,
        };
        let epochs = self.epoch_values(restore, node);
        let held = epochs.and_then(|v| v.d.get(k).cloned());
        let held_o = epochs.and_then(|v| v.o.get(k).cloned());
        let ack = self
            .receive_ack
            .and_then(|(a, b, kind)| ((a, b) == (k, e) && epochs.is_some()).then_some(kind));
        let ticket = node
            .begin_job_as(JobKind::ReceiveRead, button)
            .map_err(|_| self.receive_gate(restore, node))?;
        Ok(ReceiveCall {
            ticket,
            wallet: kept.wallet,
            r,
            inputs,
            stamp,
            target: (k, e),
            name,
            refuge,
            held,
            held_o,
            ack,
            pinned: false,
        })
    }

    /// A Receive read ended: the node takes its end (row N6 and the session
    /// tip), Balance the d(k), o(k) and tip it read when its d(k) moved (as a Continue's, SP-7;
    /// Brian 2026-11-28), and Receive its result.
    pub fn finish_receive(&mut self, restore: &RestoreModel, node: &mut Node, done: ReceiveDone) {
        let ReceiveDone {
            ticket,
            end,
            outcome,
            stamp,
            target,
            name,
            values,
        } = done;
        let reply = end.reply.clone();
        node.finish_job(ticket, end);
        if let Some((d, o, tip)) = values
            && restore.watch_stamp(node) == Some(stamp)
        {
            self.replace_epochs(restore, node, target.0, d, o, tip);
        }
        // The second job of a Recheck balance press (SP-7) ends the press.
        self.chain = None;
        let recv = match (outcome, reply) {
            (_, Some(r)) => match reply_text(&r) {
                Some(t) => Recv::Failed(t),
                None => {
                    self.recv = None;
                    return;
                }
            },
            (receive::Outcome::Unreadable(m), None) => Recv::Failed(read::unreadable_text(m)),
            (receive::Outcome::Ended, None) => return,
            (o, None) => Recv::Outcome(o),
        };
        if let Recv::Outcome(receive::Outcome::NeedsTick {
            name: for_wallet,
            kind,
        }) = &recv
        {
            debug_assert_eq!(for_wallet, &name);
            debug_assert!(choice::needs_tick(*kind));
            self.receive_ack = None;
        }
        self.recv = Some(RecvAt {
            stamp,
            recv,
            wallet: target,
            name,
        });
    }

    /// [`Self::begin_receive_wallet`] and the read, on this thread (which the caller gives
    /// `STACK_BYTES` of stack).
    #[allow(clippy::too_many_arguments)]
    pub fn receive_read_wallet(
        &mut self,
        restore: &RestoreModel,
        node: &mut Node,
        core: &mut dyn Core,
        clock: &dyn Clock,
        api: &dyn AddressApi,
        k: usize,
        e: u64,
        start: ReceiveStart,
    ) -> Result<(), Gate> {
        let call = self.begin_receive_wallet(restore, node, k, e, start)?;
        let done = run_receive(call, core, clock, api);
        self.finish_receive(restore, node, done);
        Ok(())
    }

    fn drop_tick_result(&mut self) {
        if self
            .recv
            .as_ref()
            .is_some_and(|r| matches!(r.recv, Recv::Outcome(receive::Outcome::NeedsTick { .. })))
        {
            self.recv = None;
        }
    }

    fn retain_ack(
        ack: &mut Option<(usize, u64, crate::epoch::Kind)>,
        v: &crate::epoch::EpochValues,
    ) {
        if let Some((k, e, kind)) = *ack
            && v.d
                .get(k)
                .zip(v.o.get(k))
                .and_then(|(d, o)| choice::receive_kind(e, d, o))
                != Some(kind)
        {
            *ack = None;
        }
    }

    /// Record or withdraw consent without discarding an address already checked.
    pub fn set_receive_ack(&mut self, at: Option<(usize, u64, crate::epoch::Kind)>) {
        self.drop_tick_result();
        self.receive_ack = at.filter(|(_, _, kind)| choice::needs_tick(*kind));
    }

    /// Consent is scoped to the current visit and classification.
    pub fn receive_ack(&self) -> Option<(usize, u64, crate::epoch::Kind)> {
        self.receive_ack
    }

    /// The holder left the screen the address shows on: it goes (SP-9).
    pub fn forget_receive(&mut self) {
        self.receive_ack = None;
        self.recv = None;
        self.chain = None;
    }

    /// The wallet screen shown now (`None` on any other screen): a Receive result of another
    /// wallet, or of no wallet screen, goes (SP-9: until the holder leaves the screen).
    pub fn keep_receive_for(&mut self, shown: Option<(usize, u64)>) {
        if self
            .receive_ack
            .is_some_and(|(k, e, _)| Some((k, e)) != shown)
        {
            self.receive_ack = None;
        }
        if self.recv.as_ref().is_some_and(|r| Some(r.wallet) != shown) {
            self.recv = None;
        }
    }

    /// The wallet whose address shows now, which a Recheck balance press runs the Receive read
    /// for after its Balance read (SP-7).
    pub fn chain_wallet(&self, restore: &RestoreModel, node: &Node) -> Option<(usize, u64)> {
        let v = self.receive(restore, node, Duration::ZERO);
        v.address.as_ref().and(v.wallet)
    }

    /// Remember the wallet a Recheck balance press chains its Receive read to (`None` drops it).
    pub fn set_chain(&mut self, wallet: Option<(usize, u64)>) {
        self.chain = wallet;
    }

    /// Recheck balance chains to Receive only while the refreshed wallet still accepts deposits.
    /// Keep the chain until the Receive read ends so that Recheck balance stays dimmed (SP-7).
    pub fn chain_follow_up(&mut self, restore: &RestoreModel, node: &Node) -> Option<(usize, u64)> {
        let (k, e) = self.chain?;
        // The same control as the wallet's Receive button. The title only formats off reasons.
        if self
            .wallet_actions(restore, node, k, e, "")
            .controls
            .first()
            .is_some_and(|control| control.enabled)
        {
            Some((k, e))
        } else {
            // A later read must not bring back an address we could no longer recheck.
            self.forget_receive();
            None
        }
    }

    /// Open Receive, or press its Refresh, and run the read on this thread
    /// (which the caller gives `STACK_BYTES` of stack).
    pub fn receive_read(
        &mut self,
        restore: &RestoreModel,
        node: &mut Node,
        core: &mut dyn Core,
        clock: &dyn Clock,
        api: &dyn AddressApi,
    ) -> Result<(), Gate> {
        let call = self.begin_receive(restore, node)?;
        let done = run_receive(call, core, clock, api);
        self.finish_receive(restore, node, done);
        Ok(())
    }

    /// Open Receive: a read when its Refresh is enabled; otherwise no call.
    pub fn open_receive(
        &mut self,
        restore: &RestoreModel,
        node: &mut Node,
        core: &mut dyn Core,
        clock: &dyn Clock,
        api: &dyn AddressApi,
    ) -> Result<(), Gate> {
        self.receive_read(restore, node, core, clock, api)
    }

    /// What Receive shows: an address only while Balance shows amounts (and
    /// only one read since Balance's latest run reached Watching), Balance's
    /// text in its place otherwise.
    pub fn receive(&self, restore: &RestoreModel, node: &Node, now: Duration) -> ReceiveView {
        let b = self.balance(restore, node, now);
        let mut v = ReceiveView {
            state: ReceiveState::Waiting,
            lines: Vec::new(),
            amber: false,
            elapsed: Vec::new(),
            address: None,
            index: None,
            shown: None,
            amber_block: Vec::new(),
            until: None,
            refresh: self.receive_gate(restore, node),
            wallet: None,
        };
        if b.item.is_some() {
            v.state = ReceiveState::BalanceText;
            v.lines = b.lines;
            v.amber = b.amber;
            v.elapsed = b.elapsed;
            return v;
        }
        let stamp = restore.watch_stamp(node);
        let Some(at) = self.recv.as_ref().filter(|r| Some(r.stamp) == stamp) else {
            return v;
        };
        v.wallet = Some(at.wallet);
        match &at.recv {
            Recv::Failed(t) => {
                v.state = ReceiveState::ReadFailed;
                v.lines = vec![t.clone()];
            }
            Recv::Outcome(o) => match o {
                receive::Outcome::NeverOpens => {
                    v.state = ReceiveState::DepositRefused;
                    v.lines = vec![crate::wallet::texts::LW_11.into()];
                }
                receive::Outcome::NoMember => {
                    v.state = ReceiveState::NoMember00;
                    v.lines = vec![no_member_for(&at.name)];
                }
                receive::Outcome::NoUnused => {
                    v.state = ReceiveState::NoUnusedAddress;
                    v.lines = vec![no_unused_for(&at.name)];
                }
                receive::Outcome::Ready {
                    address,
                    index,
                    shown,
                } => {
                    v.state = ReceiveState::AddressReady;
                    v.address = Some(address.clone());
                    v.index = Some(*index);
                    v.shown = Some(shown.clone());
                    v.amber_block = vec![
                        SIGNER_TRAILER.to_owned(),
                        NO_SIGNER_TEXT
                            .replace("signet", refugium_node::node::Network::session().chain()),
                    ];
                    if let Some((_, lines)) = restore.kept_inputs(node) {
                        v.amber_block.extend_from_slice(lines);
                    }
                    v.until = Some(SHOWN_UNTIL_TEXT);
                }
                receive::Outcome::Disagree { index, shown } => {
                    v.state = ReceiveState::AddressesDisagree;
                    v.lines = vec![disagree_for(&at.name, *index)];
                    v.index = Some(*index);
                    v.shown = Some(shown.clone());
                }
                receive::Outcome::Refused { shown } => {
                    v.state = ReceiveState::Refused(shown.state());
                    v.shown = Some(shown.clone());
                }
                receive::Outcome::NeedsTick { .. } => v.state = ReceiveState::NeedsTick,
                receive::Outcome::DepositRefused { refuge, line } => {
                    v.state = ReceiveState::DepositRefused;
                    v.lines = vec![crate::wallet::texts::d_unknown(refuge)];
                    if !line.is_empty() {
                        v.lines.push(line.clone());
                    }
                }
                receive::Outcome::Ended | receive::Outcome::Unreadable(_) => {}
            },
        }
        v
    }
}

/// Move forward has a target (SP-8 item 2): d(k) is an epoch, t Move forward's target from `e`
/// (SP-11) is within what mr hands out (`limit`, `None` for no limit; W-E6) and the kept export lists
/// wallet (k, t).
fn move_target_listed(
    descs: &[mr_codec::api::WatchDescriptor],
    k: usize,
    e: u64,
    d: &FirstEpoch,
    limit: Option<u64>,
) -> bool {
    listed_move(e, d, limit, |t| {
        crate::wallet::wallet_descriptor(descs, k, t).is_some()
    })
}

/// The grid and balance read different representations of the kept export.
pub(crate) fn listed_move(
    e: u64,
    d: &FirstEpoch,
    limit: Option<u64>,
    listed: impl FnOnce(u64) -> bool,
) -> bool {
    crate::action::target_epoch(crate::action::ActionKind::Move, e, d)
        .is_some_and(|t| limit.is_none_or(|l| t <= l) && listed(t))
}

/// mr hands t out (within `limit`) but the kept export does not list wallet (k, t) (W-A2-3).
fn move_target_pending(
    descs: &[mr_codec::api::WatchDescriptor],
    k: usize,
    e: u64,
    d: &FirstEpoch,
    limit: Option<u64>,
) -> bool {
    crate::action::target_epoch(crate::action::ActionKind::Move, e, d).is_some_and(|t| {
        limit.is_some_and(|l| t <= l) && crate::wallet::wallet_descriptor(descs, k, t).is_none()
    })
}

#[cfg(test)]
mod title_rows_tests {
    use super::*;

    fn row(label: &str, confirmed: u64, unconfirmed: u64) -> MemberRow {
        MemberRow {
            label: label.to_owned(),
            confirmed,
            unconfirmed,
        }
    }

    #[test]
    fn rows_split_by_refuge_and_epoch_and_keep_untitled_members_apart() {
        let refuges = ["First".to_owned(), "Second".to_owned()];
        let l = |e: u8, s: u8, k: u8| {
            format!(
                "member ({e}, {s}) [card 7cd98b1f]: chain 0, change chain 1; shape {k} (id 99aa00bb)"
            )
        };
        let members = [
            row(&l(0, 0, 0), 100, 0),
            row(&l(0, 2, 0), 50, 10),
            row(&l(0, 4, 0), 0, 0),
            row(&l(1, 0, 0), 7, 0),
            row(&l(0, 0, 1), 9, 0),
            row(&l(0, 6, 1), 0, 5),
            row(&l(2, 0, 1), 0, 0),
            row("not a member label", 3, 0),
            row("another unnamed one", 4, 0),
        ];
        let (rows, empty) = title_rows(&members, &refuges, false);
        let got: Vec<(&str, u64, u64, usize)> = rows
            .iter()
            .map(|r| (r.title.as_str(), r.confirmed, r.unconfirmed, r.labels.len()))
            .collect();
        assert_eq!(
            got,
            [
                ("FIRST · Origin", 150, 10, 2),
                ("FIRST · Epoch I", 7, 0, 1),
                ("SECOND · Origin", 9, 5, 2),
                ("", 3, 0, 1),
                ("", 4, 0, 1),
            ]
        );
        // A row with nothing is listed apart, with its first member's label.
        assert_eq!(empty.len(), 1);
        assert_eq!(
            (
                empty[0].title.as_str(),
                empty[0].labels.len(),
                empty[0].confirmed
            ),
            ("SECOND · Epoch II", 1, 0)
        );
        assert_eq!(rows[0].confirmed_text(), "0.00000150 sBTC");
        assert_eq!(rows[0].unconfirmed_text(), "0.00000010 sBTC");
    }
}
