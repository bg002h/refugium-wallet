//! The Restore draft (SPEC_gui_save_load_v0 SL-10, D-10): Restore's card
//! strings, card digest, plates, seat checks and the step shown, as records.

use std::time::Duration;

use refugium_node::node::Node;

use super::watch::Step6State;
use super::{Entry, RestoreModel};
use crate::field_guard::GuardedText;
use crate::saveload::format::{
    KIND_CARD_DIGEST, KIND_CARD_TEXT, KIND_KIT_NOTES, KIND_PLATE, KIND_SEAT_CHECK, KIND_STEP,
    KIND_WALLET_STATE, Record,
};

/// A text record's text, when it is UTF-8 and the seed rule keeps it.
fn guarded(data: &[u8]) -> Option<GuardedText> {
    let mut g = GuardedText::default();
    let text = std::str::from_utf8(data).ok()?;
    (!g.edit(text)).then_some(g)
}

/// The inputs `records` hold: card, digest, plates, seat checks; `None` when a
/// text is not UTF-8 or the seed rule refuses it, or the card or digest record
/// is missing.
fn inputs_of(records: &[Record]) -> Option<(GuardedText, GuardedText, Vec<Entry>, Vec<Entry>)> {
    let first = |kind: u16| records.iter().find(|r| r.kind == kind);
    if crate::saveload::format::record_chain(records)?
        != refugium_node::node::Network::session().chain()
    {
        return None;
    }
    let card = guarded(&first(KIND_CARD_TEXT)?.data)?;
    let digest = guarded(&first(KIND_CARD_DIGEST)?.data)?;
    let entries = |kind: u16| -> Option<Vec<Entry>> {
        records
            .iter()
            .filter(|r| r.kind == kind)
            .map(|r| guarded(&r.data).map(|text| Entry { text }))
            .collect()
    };
    Some((
        card,
        digest,
        entries(KIND_PLATE)?,
        entries(KIND_SEAT_CHECK)?,
    ))
}

/// The wallet state `records` hold: `Some(None)` when they hold none; `None` when a record is there
/// that this version cannot read. The caller then refuses the item (T14): a state read as "none"
/// would be written over by the next save.
#[allow(clippy::option_option)]
fn wallet_state_of(records: &[Record]) -> Option<Option<super::state::WalletState>> {
    match records.iter().find(|r| r.kind == KIND_WALLET_STATE) {
        None => Some(None),
        Some(r) => super::state::WalletState::from_record(&r.data).map(Some),
    }
}

impl RestoreModel {
    /// The draft's records: 0x0004 card text, 0x0005 card digest, one 0x0006 per
    /// plate, one 0x0007 per seat check, 0x0008 the step (D-10). The name record is
    /// the saver's.
    pub fn to_draft(&self) -> Vec<Record> {
        let text = |kind: u16, tier: u8, t: &GuardedText| Record {
            kind,
            tier,
            data: t.text().as_bytes().to_vec(),
        };
        // Create's finish holds its own inputs in these fields: the draft is the holder's (SP-4
        // item 3: they are never written).
        let (card, digest, plates, seat_checks) = self.holder_inputs();
        let mut records = vec![
            text(KIND_CARD_TEXT, 2, card),
            text(KIND_CARD_DIGEST, 2, digest),
        ];
        records.extend(plates.iter().map(|e| text(KIND_PLATE, 1, &e.text)));
        records.extend(
            seat_checks
                .iter()
                .map(|e| text(KIND_SEAT_CHECK, 1, &e.text)),
        );
        records.push(Record {
            kind: KIND_STEP,
            tier: 1,
            data: vec![self.parked.as_ref().map_or(self.current, |p| p.current)],
        });
        // MOH: the wallet's state (birth, scan start, the missing-payments line, seats).
        let state = match &self.parked {
            Some(p) => p.wallet_state.as_ref(),
            None => self.wallet_state.as_ref(),
        };
        if let Some(data) = state.map(super::state::WalletState::to_record) {
            records.push(Record {
                kind: KIND_WALLET_STATE,
                tier: 2,
                data,
            });
        }
        crate::saveload::format::tag_network(&mut records, 1);
        records
    }

    /// Replace the inputs; the results of steps 5 and 6 go (row E1).
    fn set_inputs(
        &mut self,
        (card, digest, plates, seat_checks): (GuardedText, GuardedText, Vec<Entry>, Vec<Entry>),
    ) {
        self.wallet = refugium_node::identity::Identity::new();
        // A new input replaces what Create's finish held (SP-4 item 3).
        self.saved_reference = None;
        self.parked = None;
        self.held_born = None;
        self.finish_note = None;
        self.card = card;
        self.kit_notes = None;
        self.roles_known = false;
        self.digest = digest;
        self.plates = plates;
        self.seat_checks = seat_checks;
        self.birth_line = None;
        self.birth_card = None;
        self.raise_generation();
        self.results = None;
        self.interrupted = None;
        self.wallet_state = None;
        self.birth_line = None;
        self.state_birth_line = None;
        self.earlier_birth_line = None;
        self.month = (0, String::new());
        // The signing-device panel and the address on it are the wallet's before.
        self.device = None;
        self.left = None;
    }

    /// The item Close ends: every input empty, step 1 (SL-10). The results of
    /// steps 5 and 6 go as for any change of input (row E1).
    pub fn clear(&mut self) {
        self.set_inputs((
            GuardedText::default(),
            GuardedText::default(),
            Vec::new(),
            Vec::new(),
        ));
        self.current = 1;
        // Work never saved ends here, and what was read for it.
        self.local_wallet().clear_unsaved();
    }

    /// Why a saved Restore draft's or setup's card is one this release does
    /// not read (`SPEC_versioning_v0_1.md` R57): the codec's sentence (T1, T2
    /// or T3), to which Open adds R57's ending. `None` for any
    /// other card, which loads and is checked as it always was. Asked before
    /// the item is loaded, so no card is made again or decoded first.
    #[must_use]
    pub(crate) fn unread_card(records: &[Record]) -> Option<String> {
        let inputs = inputs_of(records)?;
        let mut scratch = RestoreModel::new();
        scratch.set_inputs(inputs);
        let card = scratch.card_values();
        let network = super::session_network();
        // mr's calls need its stack.
        let refused = std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn(move || mr_codec::chunked::decode_strings(&card, network).err())
            .ok()?
            .join()
            .ok()??;
        mr_codec::error::version_text(&refused)
            .map(|s| refugium_words::saveload::unread_saved_card(&s))
    }

    /// Load a Restore draft's `records` (D-10); `false` (T14) leaves the model
    /// unchanged.
    #[must_use]
    pub fn from_draft(&mut self, records: &[Record]) -> bool {
        let step = match records
            .iter()
            .find(|r| r.kind == KIND_STEP)
            .map(|r| &r.data[..])
        {
            Some(&[n]) if (1..=6).contains(&n) => n,
            _ => return false,
        };
        let (Some(inputs), Some(wallet_state)) = (inputs_of(records), wallet_state_of(records))
        else {
            return false;
        };
        self.set_inputs(inputs);
        self.current = step;
        // MOH: a reopened restored wallet keeps its state; code 1 is the state's birth.
        self.wallet_state = wallet_state;
        self.birth_line = self.wallet_state.as_ref().and_then(|w| w.code1());
        self.state_birth_line = self.birth_line.clone();
        self.keep_code_1_with_its_card();
        self.catch_up_done = false;
        true
    }

    /// Load a finished setup's `records` into steps 2 to 4 and open step 5, or
    /// step 3 when it holds no plate (SL-10); `false` (T14) leaves the model
    /// unchanged. The step record is not read; the kit notes and the Create draft
    /// decide the title line's refuge parts (D24-E38).
    #[must_use]
    pub fn from_setup(&mut self, records: &[Record]) -> bool {
        let (Some(inputs), Some(wallet_state)) = (inputs_of(records), wallet_state_of(records))
        else {
            return false;
        };
        let step = if inputs.2.is_empty() { 3 } else { 5 };
        self.set_inputs(inputs);
        self.current = step;
        self.kit_notes = records
            .iter()
            .find(|r| r.kind == KIND_KIT_NOTES)
            .and_then(|r| String::from_utf8(r.data.clone()).ok());
        self.saved_reference = Some(std::sync::Arc::new(super::SavedPublicReference {
            notes: self.kit_notes.clone().unwrap_or_default(),
            inputs: super::HeldInputs {
                card: self.card_values(),
                digest: self.digest_value().unwrap_or_default(),
                plates: self.plates().iter().map(|v| v.text().to_owned()).collect(),
                seat_checks: self
                    .seat_checks()
                    .iter()
                    .map(|v| v.text().to_owned())
                    .collect(),
                born: None,
            },
        }));
        // A Shape has no preset entry, so no card is known to hold heirs alone (SH-1a).
        self.roles_known = false;
        // MOH: a finished setup carries the wallet state (rw#327 C1), as `from_draft` reads it.
        self.wallet_state = wallet_state;
        self.birth_line = self.wallet_state.as_ref().and_then(|w| w.code1());
        self.state_birth_line = self.birth_line.clone();
        self.keep_code_1_with_its_card();
        self.catch_up_done = false;
        true
    }

    /// Whether Restore has input (SL-10): any card, digest, plate or seat-check
    /// text.
    pub fn has_input(&self) -> bool {
        let (card, digest, plates, seat_checks) = self.holder_inputs();
        !card.text().is_empty()
            || !digest.text().is_empty()
            || plates.iter().any(|e| !e.text.text().is_empty())
            || seat_checks.iter().any(|e| !e.text.text().is_empty())
    }

    /// The holder's own inputs: the fields, or what waits while Create's finish holds them.
    fn holder_inputs(&self) -> (&GuardedText, &GuardedText, &[Entry], &[Entry]) {
        match &self.parked {
            Some(p) => (&p.card, &p.digest, &p.plates, &p.seat_checks),
            None => (&self.card, &self.digest, &self.plates, &self.seat_checks),
        }
    }

    /// Check's set id, when step 6 shows Watching at clock value `now` (SL-10's
    /// finishing).
    pub fn watching_set_id(&self, node: &Node, now: Duration) -> Option<String> {
        // Create's finish writes no finished setup of Restore's (SP-4 item 3).
        if self.parked.is_some() {
            return None;
        }
        if self.step6(node, now).state != Step6State::Watching {
            return None;
        }
        self.step5(node).set_id
    }
}
