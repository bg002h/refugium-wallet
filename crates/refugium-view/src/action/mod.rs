//! Refresh the wait and Move forward (SP-11), step 1 "What changes": the lead, the unconfirmed
//! line, the acknowledgement block (refresh only), Fee rate, the box "Signing and sending",
//! Cancel and Continue. Continue's press (the Build job) is [`crate::action`]'s next step.

pub mod block;
mod job;

pub use job::{ActionCall, ActionDone, run_continue};

use refugium_node::core::Core;
use refugium_node::node::{Clock, Node};

use crate::balance::{BalanceModel, FirstEpoch, sbtc};
use crate::create::Gate;
use crate::epoch::Kind;
use crate::field_guard::GuardedText;
use crate::restore::RestoreModel;
use crate::send::fallback::{Ack, HINT_MATCH, HINT_NO_MATCH, SENTENCE, sentence_matches};
use crate::send::{
    FEE_MAX, FEE_MIN, FEE_REFUSED_TEXT, FieldView, SentenceView, TickView, parse_fee,
};
use crate::wallet::{Coin, wallet_descriptor};
use block::{BlockText, block_text};

/// T-AC-01.
pub const REFRESH_TITLE: &str = "Refresh the wait";
/// T-AC-02.
pub const MOVE_TITLE: &str = "Move forward";
/// T-AC-10: the stepper.
pub const STEPPER: &str = "What changes · Save for signing";
/// T-AC-13: the box heading.
pub const BOX_HEADING: &str = "Signing and sending";
/// T-AC-14.
pub const BOX_LINE_1: &str = "When you continue, Refugium saves this transaction as an unsigned PSBT file. Sign it on your signer and send it with your own tools: Refugium Wallet cannot sign or broadcast in this version.";
/// T-AC-16.
pub const BOX_LINE_3: &str = "Nothing changes until the transaction is signed and sent.";
/// T-AC-21: the field label.
pub const SENTENCE_LABEL: &str = "To refresh anyway, type this sentence:";
/// T-AC-25: beside Continue while off, open.
pub const REASON_SENTENCE: &str = "Continue turns on when the sentence matches.";
/// T-AC-29: beside Continue while off, inside the lead.
pub const REASON_TICK: &str = "Continue turns on when the box is ticked.";
/// The step's buttons.
pub const CANCEL_LABEL: &str = "Cancel";
/// Continue.
pub const CONTINUE_LABEL: &str = "Continue";

/// Which action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionKind {
    /// Refresh the wait: the coins go to a new address of wallet (k, e) itself.
    Refresh,
    /// Move forward: wallet (k, d(k)) when e is below d(k), else (k, e + 1).
    Move,
}

/// The target epoch of `kind` from wallet epoch `e` and d(k) (SP-11 "The target"); `None` for a
/// Move forward when d(k) is not an epoch.
pub fn target_epoch(kind: ActionKind, e: u64, d: &FirstEpoch) -> Option<u64> {
    match kind {
        ActionKind::Refresh => Some(e),
        ActionKind::Move => match d {
            FirstEpoch::Epoch(x) if e < *x => Some(*x),
            FirstEpoch::Epoch(_) => Some(e + 1),
            _ => None,
        },
    }
}

/// The acknowledgement block as step 1 shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockView {
    /// The amber heading.
    pub heading: Option<String>,
    /// The body, then T-AC-19.
    pub lines: Vec<String>,
    /// T-AC-20: opens Move forward's step 1 for this wallet.
    pub move_button: Option<String>,
    /// The typed sentence (an open epoch).
    pub sentence: Option<SentenceView>,
    /// The tick box (inside the lead).
    pub tick: Option<TickView>,
}

/// What step 1 shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionView {
    /// T-AC-01 or T-AC-02: the title and the crumb's fourth part.
    pub title: &'static str,
    /// T-AC-10.
    pub stepper: &'static str,
    /// T-AC-11 or T-AC-12.
    pub lead: String,
    /// T-AC-09, with unconfirmed coins.
    pub unconfirmed: Option<String>,
    /// The acknowledgement block (refresh only).
    pub block: Option<BlockView>,
    /// Fee rate.
    pub fee: FieldView,
    /// T-AC-13.
    pub box_heading: &'static str,
    /// T-AC-14, T-AC-15, T-AC-16.
    pub box_lines: Vec<String>,
    /// Continue.
    pub cont: Gate,
    /// The target wallet (k, t); `None` when the action is off or nothing is read.
    pub target: Option<(usize, u64)>,
    /// T-AC-33, under the buttons: the chain moved since step 1 was opened.
    pub changed: Option<&'static str>,
    /// The latest Continue's state text under the buttons (a refusal, an error).
    pub result: Vec<String>,
    /// mr's panel of a refused or disagreeing hand-out.
    pub shown: Option<crate::mr_panel::Shown>,
}

/// T-AC-33.
pub const CHANGED_TEXT: &str =
    "The chain moved since you opened this screen. Check what changes and confirm again.";

/// What a wallet's step 1 is drawn from, taken from the latest read.
struct Facts {
    label: String,
    coins: Vec<Coin>,
    blocks: u64,
    mediantime: u64,
    d: FirstEpoch,
    kind: Option<Kind>,
}

fn facts(
    balance: &BalanceModel,
    restore: &RestoreModel,
    node: &Node,
    k: usize,
    e: u64,
) -> Option<Facts> {
    let c = balance.latest_counted(restore, node)?;
    let kept = restore.kept(node)?;
    let desc = wallet_descriptor(&kept.descriptors, k, e)?;
    let (labels, _) = crate::balance::read::members(&kept.descriptors);
    let member = labels.iter().position(|l| *l == desc.label)?;
    Some(Facts {
        label: desc.label.clone(),
        coins: c.coins.get(member)?.clone(),
        blocks: c.epochs.blocks,
        mediantime: c.epochs.mediantime,
        d: c.epochs.d.get(k)?.clone(),
        kind: c.epochs.kind(k, e),
    })
}

/// Step 1, this session.
#[derive(Debug)]
pub struct ActionModel {
    kind: ActionKind,
    wallet: (usize, u64),
    fee: GuardedText,
    sentence: String,
    ticked: bool,
    /// T-AC-33 shows: the latest Continue found the kind or target changed.
    changed: bool,
    /// The latest Continue left step 1 (the action is off now, or the node is not reachable).
    left: bool,
    /// The latest Continue's state text.
    result: Vec<String>,
    /// mr's panel of a refused or disagreeing hand-out.
    shown: Option<crate::mr_panel::Shown>,
    /// The PSBT the latest Continue built, for step 2.
    pub(crate) built: Option<crate::send::build::Built>,
}

impl Default for ActionModel {
    fn default() -> Self {
        ActionModel {
            kind: ActionKind::Refresh,
            wallet: (0, 0),
            fee: GuardedText::default(),
            sentence: String::new(),
            ticked: false,
            changed: false,
            left: false,
            result: Vec::new(),
            shown: None,
            built: None,
        }
    }
}

impl ActionModel {
    /// No action open.
    pub fn new() -> Self {
        ActionModel::default()
    }

    /// Open `kind` on wallet (k, e): every field empty and the tick box unticked.
    pub fn open(&mut self, kind: ActionKind, k: usize, e: u64) {
        *self = ActionModel {
            kind,
            wallet: (k, e),
            ..ActionModel::default()
        };
    }

    /// The action open.
    pub fn kind(&self) -> ActionKind {
        self.kind
    }

    /// The wallet (k, e) it was opened on.
    pub fn wallet(&self) -> (usize, u64) {
        self.wallet
    }

    /// Type into Fee rate; returns whether the field refused the edit.
    pub fn edit_fee(&mut self, raw: &str) -> bool {
        self.fee.edit(raw)
    }

    /// Type into the sentence field (an open epoch).
    pub fn edit_sentence(&mut self, raw: &str) {
        self.sentence = raw.to_owned();
    }

    /// Tick or untick the box (inside the lead).
    pub fn set_tick(&mut self, on: bool) {
        self.ticked = on;
    }

    /// Press Continue: the job's values and the lock; refused with Continue's gate while it is off.
    pub fn begin_continue(
        &mut self,
        balance: &BalanceModel,
        restore: &RestoreModel,
        node: &mut Node,
    ) -> Result<ActionCall, Gate> {
        let off = Gate {
            enabled: false,
            reason: None,
        };
        let Some(v) = self.view(balance, restore, node) else {
            return Err(off);
        };
        if !v.cont.enabled {
            return Err(v.cont);
        }
        let (k, e) = self.wallet;
        let (Some(_), Some(kept), Some((inputs, _)), Some(fee), Some(f)) = (
            restore.watch_stamp(node),
            restore.kept(node),
            restore.kept_inputs(node),
            self.fee_value(),
            facts(balance, restore, node, k, e),
        ) else {
            return Err(off);
        };
        let Some(desc) = wallet_descriptor(&kept.descriptors, k, e) else {
            return Err(off);
        };
        let (labels, of) = crate::balance::read::members(&kept.descriptors);
        let Some(mi) = labels.iter().position(|l| *l == desc.label) else {
            return Err(off);
        };
        let from: Vec<String> = kept
            .descriptors
            .iter()
            .filter(|w| of.get(&w.descriptor) == Some(&mi))
            .map(|w| w.descriptor.clone())
            .collect();
        let refuge = balance
            .latest_counted(restore, node)
            .and_then(|c| c.refuges.get(k).cloned())
            .unwrap_or_default();
        let held_target = target_epoch(self.kind, e, &f.d);
        let inputs = inputs.clone();
        let ticket = node
            .begin_job_as(refugium_node::job::JobKind::Build, CONTINUE_LABEL)
            .map_err(|_| {
                self.view(balance, restore, node)
                    .map_or(off.clone(), |v| v.cont)
            })?;
        self.changed = false;
        self.result.clear();
        self.shown = None;
        Ok(ActionCall {
            ticket,
            wallet: kept.wallet,
            descriptors: kept.descriptors.clone(),
            inputs,
            kind: self.kind,
            at: (k, e),
            held_kind: f.kind,
            held_target,
            from,
            refuge,
            fee,
        })
    }

    /// A Continue ended: the node takes its end, Balance the values it read, and step 1 its
    /// state.
    pub fn finish_continue(
        &mut self,
        balance: &mut BalanceModel,
        restore: &RestoreModel,
        node: &mut Node,
        done: ActionDone,
    ) {
        use refugium_node::reply::Reply;
        let ActionDone {
            ticket,
            end,
            outcome,
            values,
            at,
        } = done;
        let reply = end.reply.clone();
        node.finish_job(ticket, end);
        if let Some((d, o, tip)) = values {
            balance.replace_epochs(restore, node, at.0, d, o, tip);
        }
        self.built = None;
        match (outcome, reply) {
            (_, Some(Reply::NotReachable { .. })) => self.left = true,
            (_, Some(r)) => self.result = r.text().into_iter().collect(),
            (job::Outcome::Built(b), None) => self.built = Some(b),
            (job::Outcome::Changed, None) => {
                self.changed = true;
                self.sentence.clear();
                self.ticked = false;
            }
            (job::Outcome::Off, None) => self.left = true,
            (job::Outcome::NoMember { name }, None) => {
                self.result = vec![crate::balance::texts::no_member_for(&name)];
            }
            (job::Outcome::NoUnused { name }, None) => {
                self.result = vec![crate::balance::texts::no_unused_for(&name)];
            }
            (job::Outcome::Disagree { index, shown, name }, None) => {
                self.result = vec![crate::balance::texts::disagree_for(&name, index)];
                self.shown = Some(shown);
            }
            (job::Outcome::Refused { shown }, None) => self.shown = Some(shown),
            (job::Outcome::Unreadable(m), None) => {
                self.result = vec![crate::balance::read::unreadable_text(m)];
            }
            (job::Outcome::Ended, None) => {}
        }
    }

    /// Press Continue and run the job on this thread (which has `STACK_BYTES` of stack).
    pub fn continue_run(
        &mut self,
        balance: &mut BalanceModel,
        restore: &RestoreModel,
        node: &mut Node,
        core: &mut dyn Core,
        clock: &dyn Clock,
        api: &dyn crate::balance::AddressApi,
    ) -> Result<(), Gate> {
        let call = self.begin_continue(balance, restore, node)?;
        let done = run_continue(call, core, clock, api);
        self.finish_continue(balance, restore, node, done);
        Ok(())
    }

    /// Whether Continue found the action off and left step 1: wallet (k, e) shows, drawn for the
    /// new read (SP-11, ruling R3).
    pub fn left(&self) -> bool {
        self.left
    }

    fn fee_value(&self) -> Option<u64> {
        parse_fee(self.fee.text()).filter(|v| (FEE_MIN..=FEE_MAX).contains(v))
    }

    /// Step 1 as the latest read lets it be drawn; `None` without a read with amounts or without
    /// the wallet.
    pub fn view(
        &self,
        balance: &BalanceModel,
        restore: &RestoreModel,
        node: &Node,
    ) -> Option<ActionView> {
        let (k, e) = self.wallet;
        let f = facts(balance, restore, node, k, e)?;
        let confirmed: u64 = f
            .coins
            .iter()
            .filter(|c| c.confirmations >= 1)
            .map(|c| c.sats)
            .sum();
        let unconfirmed: u64 = f
            .coins
            .iter()
            .filter(|c| c.confirmations == 0)
            .map(|c| c.sats)
            .sum();
        let target = target_epoch(self.kind, e, &f.d);
        let gloss = |n: u64| {
            format!(
                "{} (epoch {n} in mr)",
                crate::dashboard::format::epoch_title(n)
            )
        };
        let lead = match (self.kind, target) {
            (ActionKind::Refresh, _) => format!(
                "All {} of confirmed coins in this wallet go to a new address of {}, so each coin's wait starts again.",
                sbtc(confirmed),
                crate::dashboard::format::epoch_title(e)
            ),
            (ActionKind::Move, Some(t)) => format!(
                "All {} of confirmed coins in this wallet go to a new address of {}.",
                sbtc(confirmed),
                gloss(t)
            ),
            (ActionKind::Move, None) => String::new(),
        };
        let block = match self.kind {
            ActionKind::Refresh => block_text(f.kind, e, &f.label, &f.d, f.blocks, f.mediantime),
            ActionKind::Move => None,
        };
        let block_view = block.as_ref().map(|b| self.block_view(b));
        let satisfied = block.as_ref().is_none_or(|b| match &b.ack {
            Ack::Nothing => true,
            Ack::Sentence => sentence_matches(&self.sentence),
            Ack::Tick(_) => self.ticked,
        });
        let fee_refusal = match self.fee.refusal() {
            Some(r) => Some(r.to_owned()),
            None => (!self.fee.text().is_empty() && self.fee_value().is_none())
                .then(|| FEE_REFUSED_TEXT.to_owned()),
        };
        let cont = if let Some(line) = node.job_line() {
            Gate::off(line)
        } else if !satisfied {
            Gate::off(match block.as_ref().map(|b| &b.ack) {
                Some(Ack::Tick(_)) => REASON_TICK,
                _ => REASON_SENTENCE,
            })
        } else if let Some(r) = fee_refusal.clone() {
            Gate::off(r)
        } else if self.fee_value().is_none() || target.is_none() || confirmed == 0 {
            Gate {
                enabled: false,
                reason: None,
            }
        } else {
            Gate::on()
        };
        let paths = crate::send::any_time_parts(&f.label).join(" or ");
        Some(ActionView {
            title: match self.kind {
                ActionKind::Refresh => REFRESH_TITLE,
                ActionKind::Move => MOVE_TITLE,
            },
            stepper: STEPPER,
            lead,
            unconfirmed: (unconfirmed > 0).then(|| {
                format!(
                    "{} not confirmed yet stays here. Once it confirms, do this again for it.",
                    sbtc(unconfirmed)
                )
            }),
            block: block_view,
            fee: FieldView {
                text: self.fee.text().to_owned(),
                refusal: fee_refusal,
                value: self.fee_value(),
            },
            box_heading: BOX_HEADING,
            box_lines: vec![
                BOX_LINE_1.to_owned(),
                format!("It can be signed only by a path that spends at any time: {paths}."),
                BOX_LINE_3.to_owned(),
            ],
            cont,
            target: target.map(|t| (k, t)),
            changed: self.changed.then_some(CHANGED_TEXT),
            result: self.result.clone(),
            shown: self.shown.clone(),
        })
    }

    fn block_view(&self, b: &BlockText) -> BlockView {
        let mut lines: Vec<String> = Vec::new();
        lines.extend(b.body.clone());
        lines.extend(b.move_hint.clone());
        let (sentence, tick) = match &b.ack {
            Ack::Nothing => (None, None),
            Ack::Sentence => (
                Some(SentenceView {
                    label: SENTENCE_LABEL,
                    sentence: SENTENCE,
                    text: self.sentence.clone(),
                    hint: if sentence_matches(&self.sentence) {
                        HINT_MATCH
                    } else {
                        HINT_NO_MATCH
                    },
                }),
                None,
            ),
            Ack::Tick(label) => (
                None,
                Some(TickView {
                    label: label.clone(),
                    ticked: self.ticked,
                }),
            ),
        };
        BlockView {
            heading: b.heading.clone(),
            lines,
            move_button: b.move_button.clone(),
            sentence,
            tick,
        }
    }
}
