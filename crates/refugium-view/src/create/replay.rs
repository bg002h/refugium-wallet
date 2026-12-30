//! The Mint replay (design/SPEC_gui_save_load_v0.md §SL-11 "Continuing a minted setup"): what a finished setup
//! keeps of its Mint, and the call that makes the Minted card again from it. The record
//! holds the tip the Mint's call used, the clock its request was built with and the
//! consents the card was minted under; the call is `api::create` at them, with no Core
//! call, and its card is accepted only when it equals the card the file holds.

use refugium_node::node::Tip;

use super::run::{self, Called, CreateApi, Inputs};
use super::{Consent, CreateModel, Entry};
use crate::saveload::format::{KIND_MINT_REPLAY, KIND_MINT_REPLAY_SET_END};

/// The Mint replay record's length: the tip's blocks and median time, the clock (each a u64
/// LE), then one byte of consents.
pub const REPLAY_LEN: usize = 25;

/// The bits of the consents byte that mean a consent, in the order of [`Consent::EVERY`]:
/// bit 0 `same_seed` to bit 4 `hot_cold_seed` in a [`KIND_MINT_REPLAY`] record, and to bit 5
/// `accept_set_end` in a [`KIND_MINT_REPLAY_SET_END`] record.
const CONSENT_BITS: u8 = 0b1_1111;
const SET_END_CONSENT_BITS: u8 = 0b11_1111;

/// What a finished setup keeps of the Mint that made its card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MintReplay {
    /// The tip the Mint's call used.
    pub tip: Tip,
    /// The clock the Mint's request was built with (Unix seconds).
    pub now: u64,
    /// The consents the card was minted under: `same_seed`, `reorder_slot`, `lockup_slot`,
    /// `lockup_no_window`, `hot_cold_seed`, `accept_set_end`.
    pub consents: [bool; 6],
}

impl MintReplay {
    /// The record's kind: a replay with `accept_set_end` is a form of its own, which a
    /// reader that does not know it never reads in part.
    pub fn kind(&self) -> u16 {
        if self.consents[5] {
            KIND_MINT_REPLAY_SET_END
        } else {
            KIND_MINT_REPLAY
        }
    }

    /// The record's 25 bytes.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(REPLAY_LEN);
        v.extend_from_slice(&self.tip.blocks.to_le_bytes());
        v.extend_from_slice(&self.tip.mediantime.to_le_bytes());
        v.extend_from_slice(&self.now.to_le_bytes());
        let mut byte = 0u8;
        for (i, on) in self.consents.iter().enumerate() {
            if *on {
                byte |= 1 << i;
            }
        }
        v.push(byte);
        v
    }

    /// The record of `kind` that `bytes` hold; `None` for another kind or length, or with
    /// a bit set that the kind has no consent for.
    pub fn from_bytes(kind: u16, bytes: &[u8]) -> Option<MintReplay> {
        let bits = match kind {
            KIND_MINT_REPLAY => CONSENT_BITS,
            KIND_MINT_REPLAY_SET_END => SET_END_CONSENT_BITS,
            _ => return None,
        };
        if bytes.len() != REPLAY_LEN || bytes[REPLAY_LEN - 1] & !bits != 0 {
            return None;
        }
        let u64_at = |at: usize| -> Option<u64> {
            Some(u64::from_le_bytes(bytes.get(at..at + 8)?.try_into().ok()?))
        };
        let byte = bytes[REPLAY_LEN - 1];
        let mut consents = [false; 6];
        for (i, on) in consents.iter_mut().enumerate() {
            *on = byte & (1 << i) != 0;
        }
        Some(MintReplay {
            tip: Tip {
                blocks: u64_at(0)?,
                mediantime: u64_at(8)?,
            },
            now: u64_at(16)?,
            consents,
        })
    }
}

/// The replay call, started: the inputs of the Mint, at its tip. Plain data, for a worker thread.
#[derive(Debug)]
pub struct ReplayCall {
    pub(crate) inputs: Inputs,
    pub(crate) tip: Tip,
    /// W2-11: the item had root 1's label plate added: its run's inputs and tip.
    pub(crate) label: Option<(Inputs, Tip)>,
}

/// The replay call, ended, for [`CreateModel::replayed`].
#[derive(Debug)]
pub struct ReplayDone {
    /// `None` when the call was not made (the Mint's own refusals before the call).
    pub(crate) result: Option<Called>,
    pub(crate) consents: [bool; 6],
    /// The set-end box's words, when the card was made with that consent.
    pub(crate) set_end: Option<String>,
    pub(crate) creator_letters: Option<(Option<char>, Option<char>)>,
    /// W2-11: the label plate's run, when the item had it added (`None` too when it was
    /// not made).
    pub(crate) label: Option<Called>,
}

/// Run the replay call (on a `STACK_BYTES` thread): `api::create` at the stored tip, the
/// request the Mint built, and no Core call.
pub fn run_replay(c: ReplayCall, api: &dyn CreateApi) -> ReplayDone {
    let ReplayCall { inputs, tip, label } = c;
    let consents = inputs.consents;
    let creator_letters = inputs.creator_letters;
    let result = run::mint_at_tip(&inputs, tip, api).ok();
    // The box's words are those of `mr`'s refusal, not of its lines for the made card.
    let set_end = consents[Consent::AcceptSetEnd.index()]
        .then(|| run::set_end_asked(&inputs, tip, api))
        .flatten();
    let label = label.and_then(|(i, t)| run::label_call(&i, t, api).ok());
    ReplayDone {
        result,
        consents,
        set_end,
        creator_letters,
        label,
    }
}

impl CreateModel {
    /// The Mint replay record of the Minted card; `None` while no card is Minted.
    pub fn mint_replay(&self) -> Option<MintReplay> {
        let m = self.minted.as_ref()?;
        Some(MintReplay {
            tip: m.view.tip,
            now: m.now,
            consents: m.consents,
        })
    }

    /// The step after Check and mint.
    pub fn after_mint_step(&self) -> u8 {
        6
    }

    /// The replay call of the Mint `replay` records, made from `draft` (the Create draft the
    /// Mint's save wrote); `None` when the draft does not load. The model that makes it
    /// reads `replay.now` as its clock, and has the consents ticked.
    pub fn replay_call(draft: &[u8], replay: &MintReplay) -> Option<ReplayCall> {
        let mut m = CreateModel::new();
        m.set_now(replay.now);
        if !m.from_draft(draft) {
            return None;
        }
        m.consents = replay.consents;
        m.fill_keys_from_read();
        let label = if m.sitting.label {
            m.label_inputs()
        } else {
            None
        };
        Some(ReplayCall {
            inputs: m.inputs(),
            tip: replay.tip,
            label,
        })
    }

    /// This model with the Mint's card Minted again, or `None` (nothing changed): the call
    /// gave a card whose strings (one per line) and digest equal `card_text` and `digest`,
    /// and its step after Check and mint opens. The model reads `replay.now` as its clock
    /// for the draft and the result; the next redraw sets the live clock again.
    pub fn replayed(
        &self,
        draft: &[u8],
        replay: &MintReplay,
        done: ReplayDone,
        card_text: &str,
        digest: &str,
        kit_notes: &str,
    ) -> Option<CreateModel> {
        let mut m = self.clone();
        m.set_now(replay.now);
        if !m.from_draft(draft) {
            return None;
        }
        m.consents = replay.consents;
        m.fill_keys_from_read();
        let called = done.result?;
        let card = called.card.as_ref().filter(|_| called.code == 0)?;
        if card.strings.join("\n") != card_text || card.digest != digest {
            return None;
        }
        // W2-11: whether the item had its label plate added (the Mint's result resets it).
        let label = m.sitting.label;
        let hot = m.sitting.hot.clone();
        m.set_end = done.set_end;
        m.hot_cold = replay.consents[Consent::HotColdSeed.index()]
            .then(|| m.hot_cold_label(replay.tip))
            .flatten();
        m.take_result(called, done.consents, done.creator_letters, replay.now);
        if hot.backup_binding.is_some() && m.sitting.hot.backup_binding == hot.backup_binding {
            m.sitting.hot.backups = hot.backups;
            m.sitting.hot.closing = hot.closing;
            m.sitting.hot.watch = hot.watch;
            m.sitting.hot.account = hot.account;
        }
        if label {
            // W2-11: the label plate was added; its run again, or the offer again.
            if let Some(l) = done.label {
                let _ = m.take_label(l);
            }
        }
        if m.save_text().as_deref() != Some(kit_notes) {
            return None;
        }
        let step = m.after_mint_step();
        if m.minted.is_none() || !m.open_step(step) {
            return None;
        }
        if m.entry == Entry::BuildMyOwn && m.offline_return_path().is_none() {
            m.publish_prepared_closing();
        }
        Some(m)
    }
}

#[cfg(test)]
#[path = "taproot_tests.rs"]
mod taproot_tests;
