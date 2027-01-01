//! Refresh the wait and Move forward (SP-11), step 1 "What changes": the lead, the unconfirmed
//! line, the acknowledgement block (refresh only), Fee rate, the box "Signing and sending",
//! Cancel and Continue. Continue's press (the Build job) is [`crate::action`]'s next step.

pub mod block;
mod job;
pub mod picture;

pub use job::{ActionCall, ActionDone, run_continue};
use job::{MoveCoin, MoveInCall};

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
pub const MOVE_TITLE: &str = refugium_words::variants::MOVE_FORWARD;
/// T-AC-10: the stepper, spoken, on step 1.
pub const STEPPER: &str = refugium_words::variants::STEP_1_OF_2_WHAT_CHANGES;
/// T-AC-45: the stepper, spoken, on step 2.
pub const STEPPER_2: &str = refugium_words::variants::STEP_2_OF_2_SAVE_FOR;
/// T-AC-13: the box heading.
pub const BOX_HEADING: &str = refugium_words::variants::BOX_HEADING;
/// T-AC-14.
pub const BOX_LINE_1: &str = refugium_words::variants::BOX_LINE_1;
/// T-AC-16.
pub const BOX_LINE_3: &str = refugium_words::variants::BOX_LINE_3;
/// Canvas Q11 (board D5): the line before T-AC-16.
pub const BOX_LINE_MOVES: &str = refugium_words::variants::BOX_LINE_MOVES;
/// Canvas Q11 (board D6): step 2's lead.
pub const STEP2_LEAD: &str = refugium_words::variants::STEP2_LEAD;
/// T-AC-21: the field label.
pub const SENTENCE_LABEL: &str = refugium_words::variants::TO_REFRESH_ANYWAY_TYPE_THIS_SENTENCE;
/// T-AC-25: beside Continue while off, open.
pub const REASON_SENTENCE: &str = refugium_words::variants::CONTINUE_TURNS_ON_WHEN_THE_SENTENCE;
/// T-AC-29: beside Continue while off, inside the lead.
pub const REASON_TICK: &str = refugium_words::variants::CONTINUE_TURNS_ON_WHEN_THE_BOX;
/// The step's buttons.
pub const CANCEL_LABEL: &str = refugium_words::variants::CANCEL_2;
/// Continue.
pub const CONTINUE_LABEL: &str = refugium_words::variants::CONTINUE;

/// Which action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionKind {
    /// Refresh the wait: the coins go to a new address of wallet (k, e) itself.
    Refresh,
    /// Move forward: wallet (k, d(k)) when e is below d(k), else (k, e + 1).
    Move,
    /// Move them into this wallet (S-8): the coins of variant `slot` go to wallet (k, e)'s own
    /// receive chain.
    MoveIn {
        /// The variant's slot s (1 or more).
        slot: u64,
    },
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
        ActionKind::MoveIn { .. } => Some(e),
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
    /// The Before / Same wallet or New wallet / After picture; none when the wallet has no wait
    /// to draw.
    pub picture: Option<picture::PictureView>,
    /// The Details table (the network fee is an estimate).
    pub details: Vec<picture::DetailRow>,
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
    /// Step 2, "Save for signing", while a PSBT is held.
    pub step2: Option<Step2View>,
    /// The move-in's "Show details" fold under the box's second line (T-VM-46, T-VM-47).
    pub fold: Option<FoldView>,
    /// T-VM-32, amber under Details: the fee estimate is as much as the coins.
    pub fee_note: Option<String>,
}

/// The move-in's policy fold of step 1 (VM-6 item 7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoldView {
    /// How many of the box's lines come before the fold.
    pub after: usize,
    /// Whether the fold is open (closed on every open of step 1).
    pub open: bool,
    /// T-VM-46 and T-VM-47: each row's label and value.
    pub rows: Vec<(String, String)>,
}

/// T-AC-33.
pub const CHANGED_TEXT: &str = refugium_words::variants::CHANGED_TEXT;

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

/// What the sentence and the tick of step 1 are about: the values Continue compares
/// ([`ActionModel::consent_basis`]).
#[derive(Debug, PartialEq, Eq)]
pub struct ConsentBasis(Basis);

#[derive(Debug, PartialEq, Eq)]
enum Basis {
    /// Nothing to be about: no read with amounts, or no such wallet.
    None,
    /// Refresh and Move forward: the wallet's kind, an open path without a wait, the target.
    Wallet(Option<Kind>, bool, Option<u64>),
    /// The move-in: the block step 1 asks for, and the confirmed coins it moves.
    MoveIn(crate::variants::AckKind, Vec<(String, u64)>),
}

/// The confirmed coins the move-in takes, in order.
fn move_set(f: &crate::variants::MoveFacts) -> Vec<(String, u64)> {
    let mut set: Vec<(String, u64)> = f
        .v_coins
        .iter()
        .zip(f.v_outpoints.iter())
        .filter(|(c, _)| c.confirmations >= 1)
        .filter_map(|(_, o)| o.clone())
        .collect();
    set.sort();
    set
}

/// The block step 1 of a move-in into wallet epoch `e` asks for.
fn move_in_ack(e: u64, f: &crate::variants::MoveFacts) -> crate::variants::AckKind {
    use crate::variants as vm;
    vm::ack_kind(&vm::AckInput {
        kind: vm::move_in_kind(e, &f.d, &f.o),
        m_label: &f.m_label,
        v_label: &f.v_label,
        blocks: f.blocks,
        mediantime: f.mediantime,
        coins: &f.v_coins,
    })
}

/// Step 1, this session.
#[derive(Debug)]
pub struct ActionModel {
    kind: ActionKind,
    wallet: (usize, u64),
    /// How many times an action was opened ([`Self::open`]): a Continue that ends after a
    /// reopening is not this action's result.
    opened: u64,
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
    /// Step 2: the PSBT the latest Continue built.
    step2: Option<Step2>,
    /// The move-in's fold is open.
    fold_open: bool,
    /// The move-in's move set as the latest Continue found it, when it differed from the read's,
    /// and the tip its confirmations count from.
    held: Option<(u64, Vec<MoveCoin>)>,
}

/// What step 2 holds.
#[derive(Debug)]
struct Step2 {
    built: crate::send::build::Built,
    /// mr's panel of the hand-out.
    panel: crate::mr_panel::Shown,
    /// `<W>`: the target wallet's name.
    name: String,
    /// The source wallet's label parts that end ` any time`.
    any_time: Vec<String>,
    saved: Option<std::path::PathBuf>,
}

/// Where Esc and the back button go from step 2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Back {
    /// Before a save: step 1, its fields and acknowledgement kept, the PSBT dropped.
    Step1,
    /// After a save: wallet (k, e).
    Wallet,
}

/// T-AC-31's lead; the epoch title follows.
pub const BACK_AFTER_SAVE: &str = refugium_words::variants::BACK_TO;
/// T-AC-32.
pub const BACK_TO_STEP1: &str = refugium_words::variants::BACK_TO_STEP1;
/// T-AC-30: the mark on the one output; the target wallet's name goes in the brackets.
pub fn output_mark(name: &str) -> String {
    format!("({name})")
}

/// Step 2, "Save for signing".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step2View {
    /// Wallet providing the inputs.
    pub source: String,
    /// Destination shown in the transaction review.
    pub destination: String,
    /// Formatted sum of the built transaction's inputs.
    pub inputs_total: String,
    /// Formatted sum of the built transaction's outputs.
    pub output_total: String,
    /// Formatted fee for the built transaction.
    pub network_fee: String,
    /// Canvas Q11 (board D6): the lead under the title.
    pub lead: &'static str,
    /// The line under the buttons, before and after a save.
    pub footer: &'static str,
    /// Cancel: leaves the action (Esc does the same).
    pub cancel_label: &'static str,
    /// The Review's lines: the output marked T-AC-30, the fee, the inputs, the fee warning when
    /// it applies, then "Not signed".
    pub lines: Vec<String>,
    /// mr's panel of the hand-out.
    pub panel: crate::mr_panel::Shown,
    /// "Save unsigned PSBT…".
    pub save_label: &'static str,
    /// After a save: "Saved to <path>." and T-SD-07.
    pub saved: Vec<String>,
    /// T-AC-32 before a save, T-AC-31 after.
    pub back: String,
}

impl Default for ActionModel {
    fn default() -> Self {
        ActionModel {
            kind: ActionKind::Refresh,
            wallet: (0, 0),
            opened: 0,
            fee: GuardedText::default(),
            sentence: String::new(),
            ticked: false,
            changed: false,
            left: false,
            result: Vec::new(),
            shown: None,
            step2: None,
            fold_open: false,
            held: None,
        }
    }
}

impl ActionModel {
    /// No action open.
    pub fn new() -> Self {
        ActionModel::default()
    }

    /// Open `kind` on wallet (k, e): every field empty, the tick box unticked and the fold closed.
    pub fn open(&mut self, kind: ActionKind, k: usize, e: u64) {
        *self = ActionModel {
            kind,
            wallet: (k, e),
            opened: self.opened + 1,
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

    /// What the sentence and the tick are about now. Take it before a read lands and give it to
    /// [`Self::read_landed`] after.
    pub fn consent_basis(
        &self,
        balance: &BalanceModel,
        restore: &RestoreModel,
        node: &Node,
    ) -> ConsentBasis {
        let (k, e) = self.wallet;
        let basis = match self.kind {
            ActionKind::MoveIn { slot } => {
                crate::variants::move_facts(balance, restore, node, k, e, slot).map(|mut f| {
                    self.apply_held(&mut f);
                    Basis::MoveIn(move_in_ack(e, &f), move_set(&f))
                })
            }
            _ => facts(balance, restore, node, k, e).map(|f| {
                let open = crate::wallet::read_label(&f.label)
                    .is_some_and(|r| r.independent_path_open(f.blocks, f.mediantime));
                let target = target_epoch(self.kind, e, &f.d);
                Basis::Wallet(f.kind, open, target)
            }),
        };
        ConsentBasis(basis.unwrap_or(Basis::None))
    }

    /// A read landed while step 1 is open: it shows the new values, so a sentence and a tick
    /// given for others are asked for again, as after a Continue that found them changed (VM-7).
    pub fn read_landed(
        &mut self,
        before: &ConsentBasis,
        balance: &BalanceModel,
        restore: &RestoreModel,
        node: &Node,
    ) {
        // The new read is later than the set the latest Continue found.
        self.held = None;
        if *before != self.consent_basis(balance, restore, node)
            && (self.ticked || !self.sentence.is_empty())
        {
            self.changed = true;
            self.sentence.clear();
            self.ticked = false;
        }
    }

    /// Open or close the move-in's "Show details" fold.
    pub fn set_fold(&mut self, open: bool) {
        self.fold_open = open;
    }

    /// Press Continue: the job's values and the lock; refused with Continue's gate while it is off.
    pub fn begin_continue(
        &mut self,
        balance: &BalanceModel,
        restore: &RestoreModel,
        node: &mut Node,
    ) -> Result<ActionCall, Gate> {
        if let ActionKind::MoveIn { slot } = self.kind {
            return self.begin_continue_move_in(balance, restore, node, slot);
        }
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
        let (Some(stamp), Some(kept), Some((inputs, _)), Some(fee), Some(f)) = (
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
            opened: self.opened,
            stamp,
            held_kind: f.kind,
            held_immediate: crate::wallet::read_label(&f.label)
                .is_some_and(|r| r.independent_path_open(f.blocks, f.mediantime)),
            held_target,
            from,
            refuge,
            fee,
            move_in: None,
        })
    }

    /// The move-in's Continue (VM-7): the values step 1 was drawn for are the job's to compare.
    fn begin_continue_move_in(
        &mut self,
        balance: &BalanceModel,
        restore: &RestoreModel,
        node: &mut Node,
        slot: u64,
    ) -> Result<ActionCall, Gate> {
        use crate::variants as vm;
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
        let (Some(stamp), Some(kept), Some((inputs, _)), Some(fee), Some(mut f)) = (
            restore.watch_stamp(node),
            restore.kept(node),
            restore.kept_inputs(node),
            self.fee_value(),
            vm::move_facts(balance, restore, node, k, e, slot),
        ) else {
            return Err(off);
        };
        self.apply_held(&mut f);
        let kind = vm::move_in_kind(e, &f.d, &f.o);
        let held_ack = move_in_ack(e, &f);
        let held_set = move_set(&f);
        let coins: Vec<(u64, u64)> = f
            .v_coins
            .iter()
            .filter(|c| c.confirmations >= 1)
            .map(|c| (c.sats, (f.blocks + 1).saturating_sub(c.confirmations)))
            .collect();
        let refuge = balance
            .latest_counted(restore, node)
            .and_then(|c| c.refuges.get(k).cloned())
            .unwrap_or_default();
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
            opened: self.opened,
            stamp,
            held_kind: kind,
            held_immediate: false,
            held_target: Some(e),
            from: f.from.clone(),
            refuge,
            fee,
            move_in: Some(MoveInCall {
                held_ack,
                held_set,
                v_label: f.v_label.clone(),
                m_label: f.m_label.clone(),
                coins,
            }),
        })
    }

    /// The move set the latest Continue found replaces the read's confirmed coins of the variant.
    fn apply_held(&self, f: &mut crate::variants::MoveFacts) {
        let Some((at, h)) = &self.held else {
            return;
        };
        // A coin stays in its block, as in `BalanceModel::replace_epochs`.
        let later = f.blocks.saturating_sub(*at);
        let (mut coins, mut outpoints): (Vec<Coin>, Vec<Option<(String, u64)>>) =
            (Vec::new(), Vec::new());
        for (c, o) in f.v_coins.iter().zip(f.v_outpoints.iter()) {
            if c.confirmations == 0 {
                coins.push(*c);
                outpoints.push(o.clone());
            }
        }
        for m in h {
            coins.push(Coin {
                before: None,
                sats: m.sats,
                confirmations: m.confirmations + later,
                block_time: None,
                change: false,
                from_me: None,
            });
            outpoints.push(Some(m.outpoint.clone()));
        }
        f.v_coins = coins;
        f.v_outpoints = outpoints;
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
            opened,
            stamp,
        } = done;
        let reply = end.reply.clone();
        // Before the node takes the end: a node that is not reachable any more moves the stamp.
        let same = restore.watch_stamp(node) == Some(stamp);
        node.finish_job(ticket, end);
        if !same {
            // Another wallet was opened while this Continue ran.
            return;
        }
        if let Some((d, o, tip)) = values {
            balance.replace_epochs(restore, node, at.0, d, o, tip);
        }
        if opened != self.opened {
            // Another action was opened while this Continue ran: its outcome belongs to the
            // action that started it, and step 1 of this one stays as the holder left it.
            return;
        }
        self.step2 = None;
        match (outcome, reply) {
            (_, Some(Reply::NotReachable { .. })) => self.left = true,
            (_, Some(r)) => self.result = r.text().into_iter().collect(),
            (job::Outcome::Built(built, panel, name), None) => {
                // The move-in is signed by the variant's any-time paths, the others by the
                // source wallet's (canvas Q19: role words where the plain rule reads the label).
                let any_time = match self.kind {
                    ActionKind::MoveIn { slot } => crate::variants::move_facts(
                        balance, restore, node, at.0, at.1, slot,
                    )
                    .map(|f| {
                        let known = restore.kept(node).is_some_and(|k| k.roles_known);
                        crate::send::any_time_words(&f.v_label, known)
                    }),
                    _ => restore.kept(node).and_then(|kept| {
                        wallet_descriptor(&kept.descriptors, at.0, at.1)
                            .map(|d| crate::send::any_time_words(&d.label, kept.roles_known))
                    }),
                }
                .unwrap_or_default();
                self.step2 = Some(Step2 {
                    built: *built,
                    panel,
                    name,
                    any_time,
                    saved: None,
                });
            }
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
            (job::Outcome::SetChanged(coins), None) => {
                let at = balance
                    .latest_counted(restore, node)
                    .map_or(0, |c| c.epochs.blocks);
                self.held = Some((at, coins));
                self.changed = true;
                self.sentence.clear();
                self.ticked = false;
            }
            (job::Outcome::EmptySet, None) => {
                let slot = match self.kind {
                    ActionKind::MoveIn { slot } => slot,
                    _ => 0,
                };
                self.result = vec![crate::variants::empty_set_text(slot)];
            }
            (job::Outcome::NoWeight(msg), None) => {
                self.result = vec![crate::send::texts::no_weight(&msg)];
            }
            (job::Outcome::Mismatch, None) => {
                self.result = vec![crate::variants::PSBT_CHECK_FAILED.to_owned()];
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

    /// Whether step 2 shows (a PSBT is held).
    pub fn at_step2(&self) -> bool {
        self.step2.is_some()
    }

    /// The PSBT held, while step 2 shows.
    pub fn psbt(&self) -> Option<&[u8]> {
        self.step2.as_ref().map(|s| s.built.psbt.as_slice())
    }

    /// The save dialog's starting path: `unsigned.psbt` in `home` (PMD-4).
    pub fn save_dialog_path(&self, home: &std::path::Path) -> std::path::PathBuf {
        home.join(crate::send::SAVE_DEFAULT_NAME)
    }

    /// "Save" in the save dialog (and, with `replace`, the replace question's "Replace"): the
    /// PSBT's bytes, the BIP 174 binary form.
    pub fn save(&mut self, path: &std::path::Path, replace: bool) -> crate::create::SaveResult {
        use crate::create::SaveResult;
        let Some(s) = self.step2.as_mut() else {
            return SaveResult::NothingToSave;
        };
        if !replace && path.exists() {
            return SaveResult::AskReplace;
        }
        match crate::saveload::file::write_private(path, &s.built.psbt) {
            Ok(()) => {
                s.saved = Some(path.to_path_buf());
                SaveResult::Saved
            }
            Err(e) => SaveResult::Failed(crate::create::save_failed(
                &path.display().to_string(),
                &e.to_string(),
            )),
        }
    }

    /// Esc, or the back button, at step 2: the PSBT is dropped either way. Before a save step 1
    /// shows again with its fields and acknowledgement kept; after a save the caller opens wallet
    /// (k, e).
    pub fn back(&mut self) -> Back {
        let saved = self.step2.as_ref().is_some_and(|s| s.saved.is_some());
        self.step2 = None;
        self.result.clear();
        self.shown = None;
        if saved { Back::Wallet } else { Back::Step1 }
    }

    fn step2_view(&self, s: &Step2) -> Step2View {
        let paid: u64 = s.built.outputs.iter().map(|o| o.sats).sum();
        let fee_warning = (u128::from(s.built.fee) * 10 > u128::from(paid))
            .then_some(crate::send::FEE_WARNING_TEXT);
        let mut lines: Vec<String> =
            vec![crate::send::inputs_line(s.built.inputs, s.built.inputs_sum)];
        lines.extend(
            s.built
                .outputs
                .iter()
                .map(|o| format!("{}: {} {}", o.address, sbtc(o.sats), output_mark(&s.name))),
        );
        lines.push(crate::send::fee_line(
            s.built.fee,
            crate::send::built_rate(&s.built, s.any_time.len()),
        ));
        if let Some(w) = fee_warning {
            lines.push(w.to_owned());
        }
        lines.push(crate::send::not_signed(&s.any_time));
        let (saved, back) = match &s.saved {
            Some(p) => (
                vec![
                    crate::send::saved_to(&p.display().to_string()),
                    crate::send::SAME_COINS_TEXT.to_owned(),
                ],
                format!(
                    "{BACK_AFTER_SAVE}{}",
                    crate::dashboard::format::epoch_title(self.wallet.1)
                ),
            ),
            None => (Vec::new(), BACK_TO_STEP1.to_owned()),
        };
        let epoch = crate::dashboard::format::epoch_title(self.wallet.1);
        let source = match self.kind {
            ActionKind::MoveIn { slot } => refugium_words::variants::variant_2(&epoch, slot),
            _ => epoch,
        };
        Step2View {
            source,
            destination: s.name.clone(),
            inputs_total: sbtc(s.built.inputs_sum),
            output_total: sbtc(paid),
            network_fee: sbtc(s.built.fee),
            lead: STEP2_LEAD,
            footer: BOX_LINE_MOVES,
            cancel_label: CANCEL_LABEL,
            lines,
            panel: s.panel.clone(),
            save_label: crate::send::SAVE_LABEL,
            saved,
            back,
        }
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
        if let ActionKind::MoveIn { slot } = self.kind {
            return self.view_move_in(balance, restore, node, slot);
        }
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
            refugium_words::variants::epoch_in_mr(crate::dashboard::format::epoch_title(n), n)
        };
        let lead = match (self.kind, target) {
            (ActionKind::Refresh, _) => {
                let title = crate::dashboard::format::epoch_title(e);
                let reading = crate::wallet::read_label(&f.label);
                // Board R5 and D5 (G3-N19): the lead names the wait, `...so every coin starts its wait again:
                // 52,560 blocks (328 to 402 days)`, with `, or until <E>'s date if that comes first` when a
                // calendar date or the epoch's date can open the coins before the wait does (not a later floor).
                let mut l = match reading.as_ref().and_then(|r| r.wait_words.as_deref()) {
                    Some(wait) => {
                        let r = reading.as_ref();
                        let earlier = r.is_some_and(|r| {
                            let c = crate::wallet::label::classes(r);
                            matches!(
                                c.dates,
                                crate::wallet::label::Dates::Calendar(_)
                                    | crate::wallet::label::Dates::Both(..)
                            ) && !matches!(r.floor, crate::wallet::label::Floor::Calendar(_))
                        });
                        let tail = if earlier {
                            refugium_words::variants::or_until_s_date_if_that(&title)
                        } else {
                            String::new()
                        };
                        refugium_words::variants::all_of_confirmed_coins_in_this(
                            sbtc(confirmed),
                            &title,
                            wait,
                            &tail,
                        )
                    }
                    None => refugium_words::variants::all_of_confirmed_coins_in_this_2(
                        sbtc(confirmed),
                        &title,
                    ),
                };
                // H3 (boards win): a variant's coins are not part of the refresh.
                for slot in crate::variants::variant_slots_with_coins(balance, restore, node, k, e)
                {
                    l.push_str(&refugium_words::variants::s_coins_are_not_part_of(
                        crate::variants::vshort(slot),
                    ));
                }
                l
            }
            (ActionKind::Move, Some(t)) => {
                let mut l = refugium_words::variants::all_of_confirmed_coins_in_this_3(
                    sbtc(confirmed),
                    gloss(t),
                );
                if let Some(r) = crate::wallet::read_label(&f.label) {
                    let open_path = r.independent_path_open(f.blocks, f.mediantime);
                    let spendable: u64 = f
                        .coins
                        .iter()
                        .filter(|c| c.confirmations > 0)
                        .filter(|c| {
                            let mined = f.blocks.saturating_add(1).saturating_sub(c.confirmations);
                            open_path
                                || r.opening_at_tip(mined, f.mediantime)
                                    .is_some_and(|h| h <= f.blocks)
                        })
                        .map(|c| c.sats)
                        .sum();
                    if confirmed > 0 && spendable == confirmed {
                        l.push_str(refugium_words::variants::YOUR_HEIRS_CAN_SPEND_THESE_COINS_2);
                    } else if confirmed > 0 && r.seconds_wait && f.kind == Some(Kind::Open) {
                        l.push_str(refugium_words::variants::SECONDS_WAIT_UNCERTAIN);
                    } else if spendable > 0 {
                        l.push_str(&refugium_words::variants::your_heirs_can_already_spend_of(
                            sbtc(spendable),
                        ));
                    }
                }
                l
            }
            (ActionKind::Move, None) => String::new(),
            (ActionKind::MoveIn { .. }, _) => String::new(),
        };
        let block = match self.kind {
            ActionKind::Refresh => block_text(f.kind, e, &f.label, &f.d, f.blocks, f.mediantime),
            ActionKind::Move => None,
            ActionKind::MoveIn { .. } => None,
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
        let roles_known = restore.kept(node).is_some_and(|k| k.roles_known);
        let paths = crate::send::any_time_words(&f.label, roles_known).join(" or ");
        let (picture, details) =
            self.picture_and_details(balance, restore, node, &f, target, confirmed, unconfirmed);
        Some(ActionView {
            title: match self.kind {
                ActionKind::Refresh => REFRESH_TITLE,
                ActionKind::Move => MOVE_TITLE,
                ActionKind::MoveIn { .. } => crate::variants::BUTTON_LABEL,
            },
            stepper: STEPPER,
            lead,
            unconfirmed: (unconfirmed > 0).then(|| {
                refugium_words::variants::not_confirmed_yet_stays_here_once(sbtc(unconfirmed))
            }),
            picture,
            details,
            block: block_view,
            fee: FieldView {
                text: self.fee.text().to_owned(),
                refusal: fee_refusal,
                value: self.fee_value(),
            },
            box_heading: BOX_HEADING,
            box_lines: vec![
                BOX_LINE_1.to_owned(),
                refugium_words::variants::it_can_be_signed_only_by(&paths),
                BOX_LINE_MOVES.to_owned(),
                BOX_LINE_3.to_owned(),
            ],
            cont,
            target: target.map(|t| (k, t)),
            changed: self.changed.then_some(CHANGED_TEXT),
            result: self.result.clone(),
            shown: self.shown.clone(),
            step2: self.step2.as_ref().map(|s| self.step2_view(s)),
            fold: None,
            fee_note: None,
        })
    }

    /// Step 1 of the move-in of variant `slot` (VM-6).
    fn view_move_in(
        &self,
        balance: &BalanceModel,
        restore: &RestoreModel,
        node: &Node,
        slot: u64,
    ) -> Option<ActionView> {
        use crate::variants as vm;
        let (k, e) = self.wallet;
        let mut f = vm::move_facts(balance, restore, node, k, e, slot)?;
        self.apply_held(&mut f);
        let all = vm::tally(&f.v_coins);
        let mt = vm::tally(&f.m_coins);
        let vr = crate::wallet::read_label(&f.v_label);
        let mr = crate::wallet::read_label(&f.m_label);
        let kind = vm::move_in_kind(e, &f.d, &f.o);
        let ai = vm::AckInput {
            kind,
            m_label: &f.m_label,
            v_label: &f.v_label,
            blocks: f.blocks,
            mediantime: f.mediantime,
            coins: &f.v_coins,
        };
        let hs = vm::heights(&ai);
        let ack = vm::ack_kind(&ai);
        let lead = vm::lead_text(&vm::LeadIn {
            kind,
            e,
            slot,
            vconf: all.confirmed,
            v_reading: vr.as_ref(),
            m_reading: mr.as_ref(),
            heights: &hs,
            ack: &ack,
            blocks: f.blocks,
            mediantime: f.mediantime,
        });
        let mblock = vm::move_block(&vm::BlockIn {
            ack: &ack,
            e,
            slot,
            m_reading: mr.as_ref(),
            heights: &hs,
            blocks: f.blocks,
            mediantime: f.mediantime,
        });
        let sentence = if ack == vm::AckKind::Open {
            SENTENCE
        } else {
            vm::TIMING_SENTENCE
        };
        let matches = crate::send::fallback::matches_sentence(&self.sentence, sentence);
        let block_view = mblock.as_ref().map(|b| BlockView {
            heading: Some(b.heading.clone()),
            lines: b.body.clone(),
            move_button: None,
            sentence: b.sentence.then(|| SentenceView {
                label: vm::SENTENCE_LABEL,
                sentence,
                text: self.sentence.clone(),
                hint: if matches { HINT_MATCH } else { HINT_NO_MATCH },
            }),
            tick: b.tick.clone().map(|label| TickView {
                label,
                ticked: self.ticked,
            }),
        });
        // A required acknowledgement cannot be collected without its block.
        let missing_block =
            mblock.is_none() && !matches!(ack, vm::AckKind::None | vm::AckKind::Same);
        let sentence_ok = mblock.as_ref().is_none_or(|b| !b.sentence || matches);
        let tick_ok = mblock
            .as_ref()
            .is_none_or(|b| b.tick.is_none() || self.ticked);
        let deposits = f.v_coins.iter().filter(|c| c.confirmations >= 1).count();
        let fee = self.fee_value().and_then(|rate| {
            let vsize = crate::send::rate::estimate_vsize(deposits, &f.v_descriptor)?;
            crate::send::rate::estimate_fee(rate, vsize)
        });
        let pf = picture::Facts {
            kind: self.kind,
            e,
            t: e,
            refuge: "",
            src_label: &f.v_label,
            tgt_label: Some(&f.m_label),
            src_kind: None,
            blocks: f.blocks,
            mediantime: f.mediantime,
            confirmed: all.confirmed,
            deposits,
            unconfirmed: all.unconfirmed,
            oldest: all.oldest,
            target_existing: mt.all,
            fee,
        };
        let mut picture = picture::picture(&pf);
        let mut details = picture::details(&pf);
        let known = restore.kept(node).is_some_and(|k| k.roles_known);
        picture::name_the_wait(&pf, known, picture.as_mut(), &mut details);
        if hs.opening == vm::Opening::K4
            && let Some(p) = picture.as_mut()
        {
            p.after = picture::calendar_tile(e, false);
            p.after_caption = mr
                .as_ref()
                .filter(|r| matches!(r.floor, crate::wallet::label::Floor::Calendar(_)))
                .map_or_else(
                    || vm::CANNOT_TELL_AFTER.to_owned(),
                    |r| r.spending_conditions(),
                );
        }
        // T-VM-30 and T-VM-31, only when all four conditions hold.
        if !f.other_variant_coins
            && all.unconfirmed == 0
            && mr.as_ref().is_some_and(|r| r.wait_blocks.is_some())
            && let vm::Opening::K1 { h } = hs.opening
        {
            let hm = vm::open_of(mr.as_ref(), f.blocks, mt.oldest);
            let first = hm.map_or(h, |m| m.min(h));
            if first > f.blocks {
                details.push(picture::DetailRow {
                    label: format!(
                        "After this, the {} cell",
                        crate::dashboard::format::epoch_title(e)
                    ),
                    value: refugium_words::variants::follows_the_main_wallet_left_no(
                        vm::wait_words(first - f.blocks),
                    ),
                });
            }
        }
        let fee_note = fee
            .filter(|v| *v >= all.confirmed)
            .map(|v| refugium_words::variants::the_network_fee_at_this_rate(sbtc(v)));
        let fee_refusal = match self.fee.refusal() {
            Some(r) => Some(r.to_owned()),
            None => (!self.fee.text().is_empty() && self.fee_value().is_none())
                .then(|| FEE_REFUSED_TEXT.to_owned()),
        };
        let cont = if let Some(line) = node.job_line() {
            Gate::off(line)
        } else if crate::wallet::locked::Locked::read(&f.m_descriptor, &f.m_label).is_some() {
            Gate::off(refugium_words::wallet::LW_57)
        } else if let Some(reason) = vm::source_refusal(&f.v_descriptor, &f.v_label) {
            Gate::off(reason)
        } else if !sentence_ok {
            Gate::off(REASON_SENTENCE)
        } else if !tick_ok {
            Gate::off(REASON_TICK)
        } else if fee_note.is_some() {
            Gate::off(vm::REASON_FEE)
        } else if let Some(r) = fee_refusal.clone() {
            Gate::off(r)
        } else if missing_block
            || self.fee_value().is_none()
            || kind.is_none()
            || all.confirmed == 0
        {
            Gate {
                enabled: false,
                reason: None,
            }
        } else {
            Gate::on()
        };
        let roles_known = restore.kept(node).is_some_and(|k| k.roles_known);
        let paths = crate::send::any_time_words(&f.v_label, roles_known).join(" or ");
        let short = vm::vshort(slot);
        let fold = FoldView {
            after: 2,
            open: self.fold_open,
            rows: vec![
                (
                    refugium_words::variants::receive_descriptor_of(&short),
                    f.v_descriptor.clone(),
                ),
                (
                    refugium_words::variants::label_of_2(&short),
                    f.v_label.clone(),
                ),
            ],
        };
        Some(ActionView {
            title: vm::BUTTON_LABEL,
            stepper: STEPPER,
            lead,
            unconfirmed: (all.unconfirmed > 0).then(|| vm::unconfirmed_line(all.unconfirmed, slot)),
            picture,
            details,
            block: block_view,
            fee: FieldView {
                text: self.fee.text().to_owned(),
                refusal: fee_refusal,
                value: self.fee_value(),
            },
            box_heading: BOX_HEADING,
            box_lines: vec![
                vm::box_line_1(&short),
                vm::box_line_2(&short),
                refugium_words::variants::it_can_be_signed_only_by_2(&paths),
                vm::BOX_LINE_NOTHING_MOVES.to_owned(),
                BOX_LINE_3.to_owned(),
            ],
            cont,
            target: Some((k, e)),
            changed: self.changed.then_some(CHANGED_TEXT),
            result: self.result.clone(),
            shown: self.shown.clone(),
            step2: self.step2.as_ref().map(|s| self.step2_view(s)),
            fold: Some(fold),
            fee_note,
        })
    }

    /// The picture and the Details table of step 1; the fee is the estimate of the typed rate
    /// over the estimated size of the sweep of the confirmed coins.
    #[allow(clippy::too_many_arguments)]
    fn picture_and_details(
        &self,
        balance: &BalanceModel,
        restore: &RestoreModel,
        node: &Node,
        f: &Facts,
        target: Option<u64>,
        confirmed: u64,
        unconfirmed: u64,
    ) -> (Option<picture::PictureView>, Vec<picture::DetailRow>) {
        let (k, e) = self.wallet;
        let Some(t) = target else {
            return (None, Vec::new());
        };
        let kept = restore.kept(node);
        let desc = kept
            .as_ref()
            .and_then(|kp| wallet_descriptor(&kp.descriptors, k, e));
        let tgt_label = kept
            .as_ref()
            .and_then(|kp| wallet_descriptor(&kp.descriptors, k, t))
            .map(|d| d.label.clone());
        let deposits = f.coins.iter().filter(|c| c.confirmations >= 1).count();
        let fee = self.fee_value().and_then(|rate| {
            let vsize = crate::send::rate::estimate_vsize(deposits, &desc?.descriptor)?;
            crate::send::rate::estimate_fee(rate, vsize)
        });
        let refuge = balance
            .latest_counted(restore, node)
            .and_then(|c| c.refuges.get(k).cloned())
            .unwrap_or_default();
        let target_existing = if self.kind == ActionKind::Move {
            facts(balance, restore, node, k, t)
                .map_or(0, |tf| tf.coins.iter().map(|c| c.sats).sum())
        } else {
            0
        };
        let pf = picture::Facts {
            kind: self.kind,
            e,
            t,
            refuge: &refuge,
            src_label: &f.label,
            tgt_label: tgt_label.as_deref(),
            src_kind: f.kind,
            blocks: f.blocks,
            mediantime: f.mediantime,
            confirmed,
            deposits,
            unconfirmed,
            oldest: f
                .coins
                .iter()
                .filter(|c| c.confirmations >= 1)
                .map(|c| c.confirmations)
                .max(),
            target_existing,
            fee,
        };
        let (mut picture, mut details) = (picture::picture(&pf), picture::details(&pf));
        let known = restore.kept(node).is_some_and(|k| k.roles_known);
        picture::name_the_wait(&pf, known, picture.as_mut(), &mut details);
        (picture, details)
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
