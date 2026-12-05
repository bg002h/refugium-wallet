//! Step 8, Register signers (C9-6): the wallet the signers register, its file, each seat's
//! answer, the live lock, e and the tip it is worked out at.

use std::sync::Arc;

use mr_codec::api::{GuardRequest, KeyRequest, MemberRequest, SeatCheckRequest, TipRequest};
use refugium_node::node::Tip;

use super::late::{Late, RangeState, SpotBlock, StepRecord, WholeState};
use super::menu;
use super::texts::*;
use super::{CreateModel, Entry, finish};
use crate::balance::{AddressApi, FirstEpoch};
use crate::wizard::texts::fill;

/// What a signer answered for a seat (C9-6 item 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Registration {
    /// The signer registered the wallet (T-CE-21).
    Registered,
    /// The signer refused it (T-CE-22).
    Refused,
}

impl Registration {
    fn word(self) -> &'static str {
        match self {
            Registration::Registered => "registered",
            Registration::Refused => "refused",
        }
    }
}

/// One seat's row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeatView {
    /// The seat's name as the glance card shows it.
    pub name: String,
    /// Who holds it ("Held by").
    pub held_by: String,
    /// "Registered" is chosen.
    pub registered: bool,
    /// "Refused" is chosen.
    pub refused: bool,
    /// T-CE-21.
    pub registered_label: &'static str,
    /// T-CE-22.
    pub refused_label: &'static str,
    /// T-CE-23, under the row of a refused seat.
    pub refused_text: Option<String>,
}

/// One refuge radio (Build my own with more than one refuge).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefugeChoice {
    /// The refuge's name as typed.
    pub name: String,
    /// It is the chosen one.
    pub chosen: bool,
    /// The radio can be changed.
    pub enabled: bool,
}

/// A tick box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TickView {
    /// The label.
    pub label: &'static str,
    /// Whether it is ticked.
    pub ticked: bool,
}

/// Step 8's page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisterView {
    /// T-CE-18 filled; empty while no epoch is known.
    pub wallet_line: String,
    /// The registration name on each signer.
    pub name: String,
    /// The file's default name, `<NAME>.json`.
    pub file_name: String,
    /// T-CE-19.
    pub file_label: &'static str,
    /// The button is enabled.
    pub file_enabled: bool,
    /// Why it is not.
    pub file_reason: Option<String>,
    /// T-CE-20 filled, after a save.
    pub saved_line: Option<String>,
    /// The refuge radios, when there are more than one.
    pub refuges: Vec<RefugeChoice>,
    /// One row per seat of the wallet.
    pub seats: Vec<SeatView>,
    /// T-CE-24, while a seat is not Registered.
    pub seats_line: Option<&'static str>,
    /// T-CE-51, once every seat is Registered.
    pub twice_note: Option<&'static str>,
    /// T-CE-47, on an item opened from a save.
    pub offline_tick: Option<TickView>,
    /// The tip fields and button show.
    pub tip_fields: bool,
    /// T-CE-45.
    pub tip_height_label: &'static str,
    /// T-CE-46.
    pub tip_time_label: &'static str,
    /// T-CE-48.
    pub tip_button: &'static str,
    /// The typed height.
    pub tip_height: String,
    /// The typed median time.
    pub tip_time: String,
    /// T-CE-49, when the typed tip is older than the kept one.
    pub tip_refused: Option<&'static str>,
    /// mr's answer when e could not be worked out (its line, or T-SD-10's text).
    pub answer: Option<String>,
    /// mr's answer to a typed tip, under the fields.
    pub typed_answer: Option<String>,
}

/// The registration file: its default name and bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistrationFile {
    /// `<NAME>.json`.
    pub file_name: String,
    /// The Coldcard file form (C9-6 item 3).
    pub bytes: Vec<u8>,
}

impl StepRecord {
    /// The index (0 to 3) of the first of steps 6 to 9 this record does not show done.
    fn done_flags(&self) -> [bool; 4] {
        // The written flags, each also needing the step before it and what the record shows.
        let step6 = self.done[0];
        let step7 = step6 && self.done[1];
        let step8 = step7
            && self.done[2]
            && self.e.is_some()
            && !self.seats.is_empty()
            && self
                .seats
                .iter()
                .all(|s| s.as_deref() == Some("registered"));
        [
            step6,
            step7,
            step8,
            step8 && self.done[3] && self.first_address,
        ]
    }

    /// The first of steps 6 to 9 not done, as an index 0 to 3 (3 also when all are done).
    pub fn first_undone(&self) -> usize {
        self.done_flags().iter().position(|d| !d).unwrap_or(3)
    }

    /// Step 9 is done (every step 6 to 9 is): C9-8 item 6 ends Receive's wait.
    pub fn step9_done(&self) -> bool {
        self.done_flags()[3]
    }
}

fn block_of(b: &SpotBlock) -> SpotBlock {
    let mut b = b.clone();
    b.state = b
        .misses
        .iter()
        .map(|m| match (b.matched, *m) {
            (true, _) => RangeState::Matched,
            (false, 0) => RangeState::Open,
            (false, 1) => RangeState::Differs,
            _ => RangeState::DiffersTwice,
        })
        .collect();
    b.whole = if b.matched {
        WholeState::Matched
    } else {
        WholeState::Open
    };
    b
}

impl CreateModel {
    /// Give step 8 an epoch seam (the default calls mr).
    pub fn set_epoch_api(&mut self, api: Arc<dyn AddressApi>) {
        self.epoch_api = EpochApi(api);
    }

    /// The first of steps 6 to 9: step 6 (preset) or step 7 (Build my own).
    pub fn first_late_step(&self) -> u8 {
        self.first_late()
    }

    /// Whether the setup is live (C9-6 item 6).
    pub fn is_live(&self) -> bool {
        self.minted.as_ref().is_some_and(|m| m.late.live)
    }

    /// T-CE-25 for page `step` when it is one of the read-only steps 1 to 5 (preset) or 1 to 6
    /// (Build my own) of a live setup.
    pub fn live_note(&self, step: u8) -> Option<&'static str> {
        (self.is_live() && step >= 1 && step < self.first_late()).then_some(LIVE_NOTE)
    }

    /// The step Continue opens for an item holding `record` (`None`: no record), C9-8 item 6:
    /// the first of steps 6 to 9 not done; bytes that do not parse show nothing done.
    pub fn continue_step(&self, record: Option<&[u8]>) -> u8 {
        let index = record
            .and_then(StepRecord::from_bytes)
            .map_or(0, |r| r.first_undone());
        // A record with no "seeds" key predates the engrave build: Continue opens step 6.
        let old = record
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(b).ok())
            .is_some_and(|v| v.get("seeds").is_none());
        let from_file = self.first_late()
            + if old {
                0
            } else {
                u8::try_from(index).unwrap_or(0)
            };
        if self.minted.is_none() {
            // The question's preview (no card yet): the file alone says where Continue opens,
            // the step before Engrave while its card check is not ticked (C9-3 item 7). A live
            // record, or one that does not parse (read as live), counts it as done.
            let checked = record.is_some_and(|b| {
                StepRecord::from_bytes(b).is_none_or(|r| r.card_checked || r.live)
            });
            return if checked {
                from_file
            } else {
                self.first_late() - 1
            };
        }
        // C9-3 item 7: with the card check not ticked, Continue opens the step before Engrave.
        if !self.step_done(self.first_late() - 1) {
            return self.first_late() - 1;
        }
        // E6-9: an old record's flags can say a step is done that the model shows not done
        // (step 6 needs Part 1 ticks the old record never had); never open a locked step.
        let first_not_done =
            (self.first_late()..=self.first_late() + 3).find(|n| !self.step_done(*n));
        first_not_done.map_or(from_file, |n| n.min(from_file))
    }

    /// Apply an opened item's step record to the Minted card (C9-20 item 6): no record is
    /// nothing done and not live; bytes that do not parse are live with nothing done.
    pub fn apply_step_record(&mut self, record: Option<&[u8]>) {
        let Some(m) = self.minted.as_mut() else {
            return;
        };
        let mut late = Late {
            opened: true,
            ..Late::default()
        };
        if let Some(bytes) = record {
            match StepRecord::from_bytes(bytes) {
                None => late.live = true,
                Some(r) => {
                    late.engraved = r.engraved.into_iter().collect();
                    late.closing = r.closing.into_iter().collect();
                    late.spot = r
                        .spot
                        .into_iter()
                        .map(|(kit, s, b)| ((kit, s), block_of(&b)))
                        .collect();
                    late.k = r.k;
                    late.e = r.e;
                    late.tip = r.tip;
                    late.seats = r.seats;
                    late.first_address = r.first_address;
                    late.live = r.live;
                    late.misengraved = r.misengraved.into_iter().collect();
                    late.seeds = r.seeds.into_iter().collect();
                    late.md1 = r.md1;
                    late.end = r.end;
                    late.card_checked = r.card_checked;
                }
            }
        }
        m.late = late;
        m.rows = std::cell::RefCell::new(None);
        m.inventory_id.take();
    }

    fn refuge_count(&self) -> usize {
        match self.entry {
            Entry::Preset => 1 + self.extra_presets.len(),
            Entry::BuildMyOwn => self.plane.ordered().len().max(1),
        }
    }

    pub(super) fn refuge_label(&self, k: usize) -> String {
        match self.entry {
            Entry::Preset if !self.extra_presets.is_empty() => {
                self.preset_names().nth(k).unwrap_or_default().to_owned()
            }
            Entry::Preset => String::new(),
            Entry::BuildMyOwn => self
                .plane
                .ordered()
                .get(k)
                .map(|r| self.plane.name(r.id))
                .unwrap_or_default(),
        }
    }

    /// The seats of refuge `k` (shape order), in seat order.
    fn refuge_seats(&self, k: usize) -> Vec<usize> {
        if self.entry == Entry::Preset {
            return if self.extra_presets.is_empty() {
                (0..self.seat_count()).collect()
            } else {
                self.layout().shape_seats(k)
            };
        }
        let st = menu::derive::seats(&self.people, &self.plane);
        let ordered = self.plane.ordered();
        let first: usize = ordered.iter().take(k).map(|r| r.paths.len()).sum();
        let count = ordered.get(k).map_or(0, |r| r.paths.len());
        let mut out: Vec<usize> = (first..first + count)
            .filter_map(|p| st.paths.get(p))
            .flatten()
            .copied()
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    fn seat_holder(&self, seat: usize) -> String {
        if self.entry == Entry::BuildMyOwn {
            let st = menu::derive::seats(&self.people, &self.plane);
            return st
                .seats
                .get(seat)
                .map(|sd| self.people.title(sd.person))
                .unwrap_or_default();
        }
        self.seat_letter(seat)
            .map(|l| self.holders(l))
            .unwrap_or_default()
    }

    /// The tip e is held at: the kept one, else the Mint's.
    fn kept_tip(&self) -> Option<Tip> {
        let m = self.minted.as_ref()?;
        match m.late.tip {
            Some((blocks, mediantime)) => Some(Tip { blocks, mediantime }),
            None => Some(m.view.tip),
        }
    }

    /// One epoch request for refuge `k` at `tip`, on a thread with mr's stack.
    fn ask_epoch(&self, k: usize, tip: Tip) -> FirstEpoch {
        let Some(src) = self.finish_source() else {
            return FirstEpoch::Refused(String::new());
        };
        let api = Arc::clone(&self.epoch_api.0);
        let run = move || {
            crate::balance::first_epoch(
                &src.card,
                k,
                180,
                crate::restore::session_network(),
                tip,
                &*api,
            )
        };
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn(run)
            .ok()
            .and_then(|h| h.join().ok())
            .unwrap_or_else(|| FirstEpoch::Refused("the epoch request did not finish".to_owned()))
    }

    fn none_text(&self, k: usize) -> String {
        let name = self.refuge_label(k);
        let name = if name.is_empty() {
            "this Refugium".to_owned()
        } else {
            name
        };
        crate::wallet::texts::none_receivable(&name)
    }

    /// Work e out for the chosen refuge at `tip` and keep it with that tip; the rows start empty.
    fn work_out_epoch(&mut self, tip: Tip) {
        let k = self.minted.as_ref().map_or(0, |m| m.late.k as usize);
        let answer = self.ask_epoch(k, tip);
        let none = self.none_text(k);
        let seats = self.refuge_seats(k).len();
        let Some(m) = self.minted.as_mut() else {
            return;
        };
        let l = &mut m.late;
        l.tip = Some((tip.blocks, tip.mediantime));
        l.seats = vec![None; seats];
        l.first_address = false;
        l.typed_answer = None;
        l.first = None;
        l.tip_refused = false;
        match answer {
            FirstEpoch::Epoch(e) => {
                l.e = Some(e);
                l.answer = None;
            }
            FirstEpoch::None => {
                l.e = None;
                l.answer = Some(none);
            }
            FirstEpoch::Refused(line) => {
                l.e = None;
                l.answer = Some(line);
            }
        }
    }

    /// Step 8 opens: e is worked out at the Mint's tip, once for the card (C9-6 item 8).
    pub(super) fn ensure_epoch(&mut self) {
        let Some(m) = self.minted.as_ref() else {
            return;
        };
        if m.late.e.is_some() {
            return;
        }
        let tip = self.kept_tip().unwrap_or(m.view.tip);
        self.work_out_epoch(tip);
    }

    /// Choose a refuge for registration in a multi-refuge set.
    pub fn choose_refuge(&mut self, k: usize) -> bool {
        if (self.entry == Entry::Preset && self.extra_presets.is_empty())
            || k >= self.refuge_count()
            || self.is_live()
        {
            return false;
        }
        let Some(tip) = self.kept_tip() else {
            return false;
        };
        let Some(m) = self.minted.as_mut() else {
            return false;
        };
        m.late.k = u32::try_from(k).unwrap_or(0);
        m.late.e = None;
        self.work_out_epoch(tip);
        true
    }

    /// Type the tip's height and median time (digits only).
    pub fn set_tip_text(&mut self, height: &str, time: &str) {
        let digits = |s: &str| s.chars().filter(char::is_ascii_digit).collect::<String>();
        if let Some(m) = self.minted.as_mut() {
            m.late.tip_text = (digits(height), digits(time));
            m.late.tip_refused = false;
        }
    }

    /// "Use this tip" (T-CE-48): e is worked out again at the typed tip when it is not older
    /// than the kept one.
    pub fn use_typed_tip(&mut self) {
        let Some(kept) = self.kept_tip() else {
            return;
        };
        let Some(m) = self.minted.as_ref() else {
            return;
        };
        let (h, t) = (&m.late.tip_text.0, &m.late.tip_text.1);
        let (Ok(blocks), Ok(mediantime)) = (h.parse::<u64>(), t.parse::<u64>()) else {
            return;
        };
        if blocks < kept.blocks || mediantime < kept.mediantime {
            if let Some(m) = self.minted.as_mut() {
                m.late.tip_refused = true;
            }
            return;
        }
        let k = m.late.k as usize;
        let tip = Tip { blocks, mediantime };
        let answer = self.ask_epoch(k, tip);
        let none = self.none_text(k);
        let seats = self.refuge_seats(k).len();
        let Some(m) = self.minted.as_mut() else {
            return;
        };
        let l = &mut m.late;
        l.tip_refused = false;
        l.typed_answer = None;
        match answer {
            FirstEpoch::Epoch(e) => {
                if l.e != Some(e) {
                    l.e = Some(e);
                    l.answer = None;
                    l.seats = vec![None; seats];
                    l.first_address = false;
                    l.first = None;
                }
                l.tip = Some((blocks, mediantime));
            }
            FirstEpoch::None => l.typed_answer = Some(none),
            FirstEpoch::Refused(line) => l.typed_answer = Some(line),
        }
    }

    /// A signer's answer for seat `seat` of the wallet (`None` clears the radio). The first
    /// "Registered" makes the setup live and it stays live (C9-6 item 6).
    pub fn set_seat_registration(&mut self, seat: usize, answer: Option<Registration>) {
        let Some(m) = self.minted.as_mut() else {
            return;
        };
        let l = &mut m.late;
        if l.e.is_none() || seat >= l.seats.len() {
            return;
        }
        l.seats[seat] = answer.map(|a| a.word().to_owned());
        if answer == Some(Registration::Registered) {
            l.live = true;
        }
    }

    /// The offline-copy tick (T-CE-47), not saved.
    pub fn set_offline_copy(&mut self, ticked: bool) {
        if let Some(m) = self.minted.as_mut() {
            m.late.offline_ticked = ticked;
        }
    }

    /// The registration file was saved at `path` (T-CE-20).
    pub fn registration_saved(&mut self, path: &str) {
        if let Some(m) = self.minted.as_mut() {
            m.late.saved_to = Some(path.to_owned());
        }
    }

    /// Whether every seat of the wallet is Registered: step 8 is done.
    pub(super) fn register_done(&self) -> bool {
        self.minted.as_ref().is_some_and(|m| {
            m.late.e.is_some()
                && !m.late.seats.is_empty()
                && m.late
                    .seats
                    .iter()
                    .all(|s| s.as_deref() == Some("registered"))
        })
    }

    /// Whether a seat is Refused (step 8 needs attention).
    pub(super) fn register_refused(&self) -> bool {
        self.minted
            .as_ref()
            .is_some_and(|m| m.late.seats.iter().any(|s| s.as_deref() == Some("refused")))
    }

    fn registration_name(&self) -> Option<String> {
        let m = self.minted.as_ref()?;
        let e = m.late.e?;
        let id: String = m.view.set_id.chars().take(8).collect();
        Some(format!("{id}-r{}e{e}s0", m.late.k))
    }

    /// Step 8's page; `None` while no card is Minted.
    pub fn register_view(&self) -> Option<RegisterView> {
        let m = self.minted.as_ref()?;
        let l = &m.late;
        let k = l.k as usize;
        let held_back = l.opened && !l.offline_ticked;
        let name = self.registration_name().unwrap_or_default();
        let wallet_line = match l.e {
            Some(e) => fill(
                REGISTER_WALLET,
                &[
                    (
                        "<WALLET>",
                        &crate::balance::wallet_name(&self.refuge_label(k), e),
                    ),
                    ("<NAME>", &name),
                ],
            ),
            None => String::new(),
        };
        let (file_enabled, file_reason) = if held_back {
            (false, Some(OFFLINE_COPY_REASON.to_owned()))
        } else if l.e.is_none() {
            (false, l.answer.clone())
        } else {
            (true, None)
        };
        let seat_ids = self.refuge_seats(k);
        let seats: Vec<SeatView> = seat_ids
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let state = l.seats.get(i).and_then(|x| x.as_deref());
                SeatView {
                    name: self.seat_name_of(*s),
                    held_by: self.seat_holder(*s),
                    registered: state == Some("registered"),
                    refused: state == Some("refused"),
                    registered_label: REGISTER_REGISTERED,
                    refused_label: REGISTER_REFUSED_RADIO,
                    refused_text: (state == Some("refused")).then(|| REGISTER_REFUSED.to_owned()),
                }
            })
            .collect();
        let refuges = if self.refuge_count() > 1 {
            (0..self.refuge_count())
                .map(|i| RefugeChoice {
                    name: self.refuge_label(i),
                    chosen: i == k,
                    enabled: !l.live,
                })
                .collect()
        } else {
            Vec::new()
        };
        let done = self.register_done();
        Some(RegisterView {
            wallet_line,
            file_name: format!("{name}.json"),
            name,
            file_label: REGISTER_SAVE_FILE,
            file_enabled,
            file_reason,
            saved_line: l
                .saved_to
                .as_deref()
                .map(|p| fill(REGISTER_SAVED, &[("<path>", p)])),
            refuges,
            seats,
            seats_line: (!done).then_some(REGISTER_SEATS_LINE),
            twice_note: done.then_some(SAVE_TWICE),
            offline_tick: l.opened.then_some(TickView {
                label: OFFLINE_COPY_TICK,
                ticked: l.offline_ticked,
            }),
            tip_fields: !held_back,
            tip_height_label: TIP_HEIGHT_FIELD,
            tip_time_label: TIP_TIME_FIELD,
            tip_button: USE_THIS_TIP,
            tip_height: l.tip_text.0.clone(),
            tip_time: l.tip_text.1.clone(),
            tip_refused: l.tip_refused.then_some(TIP_OLDER),
            answer: l.answer.clone(),
            typed_answer: l.typed_answer.clone(),
        })
    }

    /// The registration file (C9-6 item 3): mr's policy for this card at (k, e), slot 0 and the
    /// kept tip, from the plates and seat checks `finish::held_inputs` gives, with no node
    /// call. `Err` is mr's refusal (its lines), or why no file can be made now.
    pub fn registration_file(&self) -> Result<RegistrationFile, String> {
        let view = self.register_view().ok_or_else(String::new)?;
        if !view.file_enabled {
            return Err(view.file_reason.unwrap_or_default());
        }
        let m = self.minted.as_ref().ok_or_else(String::new)?;
        let (Some(e), Some((blocks, time))) = (m.late.e, m.late.tip) else {
            return Err(String::new());
        };
        let src = self.finish_source().ok_or_else(String::new)?;
        let held = finish::held_inputs(&src)?;
        let (height, time) = (
            u32::try_from(blocks).map_err(|_| "the tip is out of range".to_owned())?,
            u32::try_from(time).map_err(|_| "the tip is out of range".to_owned())?,
        );
        let k = m.late.k as usize;
        let name = view.name.clone();
        let build = move || {
            let seat_check = held
                .seat_checks
                .iter()
                .filter_map(|s| mr_codec::seatcheck::parse(s).ok())
                .collect::<Vec<_>>();
            let req = MemberRequest {
                card: held.card.clone(),
                epoch: e,
                shape: (k > 0).then_some(k),
                slot: 0,
                keys: KeyRequest {
                    keys: held.plates.clone(),
                    ..KeyRequest::default()
                },
                tip: TipRequest {
                    height,
                    time,
                    accept_tip: false,
                },
                guards: GuardRequest {
                    min_lead: 180,
                    ..GuardRequest::default()
                },
                seat_checks: SeatCheckRequest { seat_check },
                ..MemberRequest::default()
            };
            let mut io = mr_codec::api::ScriptedIo::new("");
            let o = mr_codec::api::member_policy(req, crate::restore::session_network(), &mut io);
            match &o.result {
                Ok((_, Some(p))) => Ok((p.desc_template.clone(), p.keys_info.clone())),
                _ => {
                    let text = o.stderr();
                    Err(if text.trim().is_empty() {
                        "mr refused".to_owned()
                    } else {
                        text.trim_end().to_owned()
                    })
                }
            }
        };
        let (desc_template, keys_info) = std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn(build)
            .map_err(|e| e.to_string())?
            .join()
            .map_err(|_| "mr did not finish".to_owned())??;
        let json = serde_json::json!({
            "name": name,
            "desc_template": desc_template,
            "keys_info": keys_info,
        });
        Ok(RegistrationFile {
            file_name: view.file_name,
            bytes: serde_json::to_vec_pretty(&json).map_err(|e| e.to_string())?,
        })
    }
}

/// The epoch seam of step 8 (a `Debug` wrapper, as the model derives it).
#[derive(Clone)]
pub struct EpochApi(pub(super) Arc<dyn AddressApi>);

impl std::fmt::Debug for EpochApi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("EpochApi")
    }
}

impl CreateModel {
    /// The registration file's save dialog starts at `<NAME>.json` in `home`; `None` while no
    /// epoch is known.
    pub fn registration_dialog_path(&self, home: &std::path::Path) -> Option<std::path::PathBuf> {
        let v = self.register_view()?;
        (!v.name.is_empty()).then(|| home.join(v.file_name))
    }

    /// "Save" (and, with `replace`, the replace question's "Replace") in the registration
    /// file's dialog: mr's policy written as the file form. mr's refusal writes nothing.
    pub fn save_registration(
        &mut self,
        path: &std::path::Path,
        replace: bool,
    ) -> super::SaveResult {
        let file = match self.registration_file() {
            Ok(f) => f,
            Err(text) if text.is_empty() => return super::SaveResult::NothingToSave,
            Err(text) => return super::SaveResult::Failed(text),
        };
        if !replace && path.exists() {
            return super::SaveResult::AskReplace;
        }
        match crate::saveload::file::write_private(path, &file.bytes) {
            Ok(()) => {
                self.registration_saved(&path.display().to_string());
                super::SaveResult::Saved
            }
            Err(e) => super::SaveResult::Failed(super::save_failed(
                &path.display().to_string(),
                &e.to_string(),
            )),
        }
    }
}

impl CreateModel {
    /// The epoch seam step 8 and step 9's job call.
    pub fn epoch_api(&self) -> Arc<dyn AddressApi> {
        Arc::clone(&self.epoch_api.0)
    }
}
