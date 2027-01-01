//! MOH R5 (spec 5.3): a restored owner-heir wallet's signing-device setup. It is built from the
//! card each time the wallet opens: each seat's letter (the card's seat map), fingerprint and
//! what it spends. The screens are W1r (what the holder has), W1s (load from a seed page), W1g
//! (regrow from root 1), the offline-computer guide, W2r (which seat, typed fingerprint), W3
//! (register) and W4 (the first address); W3 and W4 use today's texts from the Open walk.

use std::collections::BTreeMap;

use crate::create::approve::group_digits;

use super::RestoreModel;
use super::state::WalletState;

/// The wallet page's button.
pub const SETUP_BUTTON: &str = refugium_words::restore::SETUP_BUTTON;
/// The wallet page's line while no seat is counted.
pub const NO_SIGNER_LINE: &str = refugium_words::restore::NO_SIGNER_LINE;
/// W1r's question.
pub const W1R_QUESTION: &str = refugium_words::restore::W1R_QUESTION;
/// W1r's second answer.
pub const W1R_HOLDS: &str = refugium_words::restore::W1R_HOLDS;
/// W1r's third answer.
pub const W1R_ROOT: &str = refugium_words::restore::W1R_ROOT;
/// W1s's instruction.
pub const W1S_LINE: &str = refugium_words::restore::W1S_LINE;
/// W1s's More.
pub const W1S_MORE: &str = refugium_words::restore::W1S_MORE;
/// The button of W1s and W1g (RW-16).
pub const HOLDS_SEED: &str = "My device now holds my seed";
/// W1g's instruction.
pub const W1G_LINE: &str = refugium_words::restore::W1G_LINE;
/// The line under W1g's instruction.
pub const NO_OFFLINE_LINE: &str = refugium_words::restore::NO_OFFLINE_LINE;
/// The offline-computer guide's six steps (RW-12).
pub const GUIDE: [&str; 6] = [
    "1. On another computer, write a live Linux image, such as Ubuntu, to a USB stick.",
    "2. Copy the Linux .tar.gz of Refugium Wallet to a second USB stick: mr-sitting is in it. If you download it, check it first as your printed page or the release page says. If there are no checks, do not use it.",
    "3. Unplug the spare computer's network cable, then start it from the first stick.",
    "4. In the live system, turn Wi-Fi off before anything else.",
    "5. Plug in the second stick and unpack the file into the home folder. Open a terminal in the new folder and type your command there, with ./ before mr-sitting.",
    "6. When done, shut the computer down: the live system keeps nothing.",
];
/// W2r's instruction.
pub const W2R_LINE: &str = refugium_words::restore::W2R_LINE;
/// W2r's format line.
pub const W2R_FORMAT: &str = refugium_words::restore::W2R_FORMAT;
/// W2r's second no-match line.
pub const W2R_NO_MATCH_2: &str = refugium_words::restore::W2R_NO_MATCH_2;
/// W2r's buttons: the field's check (default) and Back. No seat buttons, no catch-all.
pub const W2R_BUTTONS: [&str; 2] = ["Check", "Back"];

/// What a seat spends (the card's paths).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Spends {
    /// Any time.
    Any,
    /// After this block height.
    After(u64),
}

/// One seat of the card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceSeat {
    /// Its place in the card.
    pub seat: u8,
    /// Its letter, from the card's seat map.
    pub letter: char,
    /// Its fingerprint, 8 lowercase hex.
    pub fp: String,
    /// What it spends.
    pub spends: Spends,
}

/// What W2r finds in the 8 characters typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fp {
    /// Not 8 characters 0-9 or A-F: the format line.
    Format(String),
    /// No seat has it: the two lines.
    NoMatch([String; 2]),
    /// A seat has it: its index in `seats()` and W3's first line.
    Seat(usize, String),
}

/// One row of W1g.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct W1gRow {
    /// The seat's spend label.
    pub spends: String,
    /// The seat's letter.
    pub letter: char,
    /// The command.
    pub command: String,
}

/// A restored owner-heir wallet's device setup, from its card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceSetup {
    seats: Vec<DeviceSeat>,
    network: String,
    /// The epoch whose lock, registration and first address R5 uses (spec 5.3 R5).
    epoch: u64,
}

impl DeviceSetup {
    /// The setup of the card, `None` unless it is an owner-heir (or owner-heir-tr) card: two
    /// seats, seat @0 spending any time and seat @1 after one absolute block height, each with
    /// a fingerprint on the card. Any other card keeps today's device walk (spec R5).
    #[must_use]
    pub fn from_card(card: &[String], network: &str) -> Option<DeviceSetup> {
        Self::from_card_at(card, network, 0)
    }

    /// The setup at epoch `epoch` (spec 5.3 R5: the deposit epoch d(0)): the template is told
    /// from member (0, 0), as [`Self::from_card`] tells it, and seat @1's lock is member
    /// (`epoch`, 0)'s.
    #[must_use]
    pub fn from_card_at(card: &[String], network: &str, epoch: u64) -> Option<DeviceSetup> {
        let codec = super::session_network();
        let card = mr_codec::app::common::read_card(card, codec).ok()?;
        if card.seat_letters.len() != 2 {
            return None;
        }
        let member = card.evaluator().member(0, 0).ok()?;
        let [lock] = member.locks.as_slice() else {
            return None;
        };
        if lock.kind != mr_codec::tree::AbsKind::Height || !lock.in_range || lock.value < 0 {
            return None;
        }
        let text = mr_codec::describe::template_text(card.walk());
        let (at0, at1) = (text.find("@0")?, text.find("@1")?);
        if at0 > at1 || text.matches("after(").count() != 1 {
            return None;
        }
        // SPEC R5: only the owner-heir and owner-heir-tr templates, at any lock (rw#327 I3).
        let (head, tail) = text.split_once("after(")?;
        let (_, rest) = tail.split_once(')')?;
        let norm = format!("{head}after(1260000){rest}");
        if !mr_codec::app::create::TEMPLATE_PRESETS[..2]
            .iter()
            .any(|(_, t, _)| *t == norm)
        {
            return None;
        }
        // Seat @1's lock is the bound epoch's (spec 5.3 R5), not epoch 0's.
        let at = card.evaluator().member(epoch, 0).ok()?;
        let [lock] = at.locks.as_slice() else {
            return None;
        };
        if lock.kind != mr_codec::tree::AbsKind::Height || !lock.in_range || lock.value < 0 {
            return None;
        }
        let fps = card.descriptor().tlv.fingerprints.as_ref()?;
        let mut seats = Vec::new();
        for (i, l) in card.seat_letters.iter().enumerate() {
            let seat = u8::try_from(i).ok()?;
            let fp = fps.iter().find(|(s, _)| *s == seat)?.1;
            seats.push(DeviceSeat {
                seat,
                letter: mr_codec::header::letter_char(*l),
                fp: fp.iter().map(|b| format!("{b:02x}")).collect(),
                spends: if i == 0 {
                    Spends::Any
                } else {
                    Spends::After(u64::try_from(lock.value).ok()?)
                },
            });
        }
        Some(DeviceSetup {
            seats,
            network: network.to_owned(),
            epoch,
        })
    }

    /// The epoch R5 uses: W3's lock line, W3's registration file and W4's address.
    #[must_use]
    pub fn epoch(&self) -> u64 {
        self.epoch
    }

    /// The card's seats.
    #[must_use]
    pub fn seats(&self) -> &[DeviceSeat] {
        &self.seats
    }

    /// W1r's question and its three answers (the card's letters from its seat map).
    #[must_use]
    pub fn w1r(&self) -> (String, Vec<String>) {
        let first = refugium_words::restore::a_page_titled(
            self.seats
                .iter()
                .map(|s| format!("SEED {}", s.letter))
                .collect::<Vec<_>>()
                .join(" or "),
        );
        (
            W1R_QUESTION.to_owned(),
            vec![first, W1R_HOLDS.to_owned(), W1R_ROOT.to_owned()],
        )
    }

    /// W1g's rows: one per seat, with its spend label and its command.
    #[must_use]
    pub fn w1g_rows(&self) -> Vec<W1gRow> {
        self.seats
            .iter()
            .map(|s| W1gRow {
                spends: match &s.spends {
                    Spends::Any => refugium_words::restore::SPENDS_ANY_TIME.to_owned(),
                    Spends::After(h) => {
                        refugium_words::restore::spends_after_block(group_digits(*h))
                    }
                },
                letter: s.letter,
                command: format!(
                    "mr-sitting child --network {} --letters {}",
                    self.network, s.letter
                ),
            })
            .collect()
    }

    /// W1g's More: today's grown Load text for each seat.
    #[must_use]
    pub fn w1g_more(&self) -> String {
        self.seats
            .iter()
            .map(|s| {
                let (l, net) = (s.letter, &self.network);
                format!(
                    "Seed {l} grows from root 1, and root 1's plate is never loaded on a device. On the offline computer, run: mr-sitting child --network {net} --letters {l}. Type root 1's plate when it asks, and root 1's passphrase if it has one, and type the words it prints for seed {l} into the device (a new or empty one, and no other unless its own seed is backed up), with seed {l}'s passphrase if it has one. If root 1's passphrase begins or ends with a space or a tab, add --passphrase-exact to that command."
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    /// W2r's matcher: spaces are ignored and case does not matter; the 8 characters match a
    /// seat's fingerprint from the card.
    #[must_use]
    pub fn check_fingerprint(&self, typed: &str) -> Fp {
        let s: String = typed.chars().filter(|c| !c.is_whitespace()).collect();
        if s.len() != 8 || !s.chars().all(|c| c.is_ascii_hexdigit()) {
            return Fp::Format(W2R_FORMAT.to_owned());
        }
        let s = s.to_ascii_lowercase();
        match self.seats.iter().position(|d| d.fp == s) {
            Some(i) => Fp::Seat(i, self.spends_line(i)),
            None => Fp::NoMatch([
                refugium_words::restore::no_seat_of_this_wallet_has(s.to_ascii_uppercase()),
                W2R_NO_MATCH_2.to_owned(),
            ]),
        }
    }

    /// W3's first line for the seat at `i`.
    #[must_use]
    pub fn spends_line(&self, i: usize) -> String {
        match self.seats.get(i).map(|s| &s.spends) {
            Some(Spends::After(h)) => {
                refugium_words::restore::this_device_spends_after_block(group_digits(*h))
            }
            _ => refugium_words::restore::THIS_DEVICE_SPENDS_ANY_TIME.to_owned(),
        }
    }

    /// W3's instruction (today's Reg text).
    fn reg_text(name: &str) -> String {
        refugium_words::restore::register_on_the_device_save_the_2(name)
    }

    /// W4's question (today's Addr text).
    fn addr_text(name: &str, address: &str) -> String {
        refugium_words::restore::on_the_device_show_the_first_2(name, address)
    }

    /// W3's refusal line (today's text, the fingerprint having matched).
    fn refused_text(name: &str) -> String {
        refugium_words::restore::this_devices_fingerprint_matched_so_its_2(
            crate::create::texts::register_refused(refugium_node::node::Network::session()),
            name,
        )
    }

    /// W4's mismatch line (today's text).
    fn differs_text(&self, name: &str) -> String {
        let net = refugium_node::node::chain_text(&self.network);
        refugium_words::restore::this_devices_address_for_differs_so_2(name, net)
    }

    /// The counted line of the seat at `i` (today's text).
    fn counted_text(&self, i: usize, name: &str) -> String {
        let s = &self.seats[i];
        let head = refugium_words::restore::seed_s_device_is_registered_for_2(s.letter, name);
        match s.spends {
            Spends::Any => {
                refugium_words::restore::the_registered_devices_can_now_spend_2(&head, name)
            }
            Spends::After(_) => {
                refugium_words::restore::the_registered_devices_can_spend_from_2(&head, name)
            }
        }
    }
}

/// The device screens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DScreen {
    /// W1r.
    W1r,
    /// W1s.
    W1s,
    /// W1g.
    W1g,
    /// The offline-computer guide.
    Guide,
    /// W2r.
    W2r,
    /// W3 for the seat at this index.
    W3(usize),
    /// W4 for the seat at this index.
    W4(usize),
    /// The seat at this index is counted.
    Counted(usize),
}

/// The walk's state while the panel is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceWalk {
    screen: DScreen,
    /// The screen the guide returns to.
    from: DScreen,
    typed: String,
    lines: Vec<String>,
    notice: Option<String>,
    /// W4's first address, or the line that stands in its place.
    address: Option<Result<String, String>>,
    /// The epoch W4's address was asked for.
    asked: Option<u64>,
}

/// What the wallet page shows of R5.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceOffer {
    /// The line while no seat is counted.
    pub line: Option<&'static str>,
    /// The button is the page's primary one (no seat is counted).
    pub primary: bool,
    /// The panel is open.
    pub open: bool,
}

/// What the panel shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeviceView {
    /// The title.
    pub title: String,
    /// The instruction lines.
    pub text: Vec<String>,
    /// The More text; empty when the screen has none.
    pub more: String,
    /// W1g's rows.
    pub rows: Vec<W1gRow>,
    /// The guide's line and button under W1g, when shown.
    pub guide_line: String,
    /// The field shows (W2r).
    pub field: bool,
    /// What is typed in the field.
    pub typed: String,
    /// The lines under the field or the screen's notices.
    pub lines: Vec<String>,
    /// The buttons, in order; the first is the primary one.
    pub buttons: Vec<String>,
}

/// What a press asks of the caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeviceAction {
    /// Nothing more.
    None,
    /// W3's registration file for the seat at this index is wanted.
    SaveRegistration,
}

/// The date `now` (seconds) falls on, UTC, ISO.
pub(super) fn iso(now: u64) -> String {
    i64::try_from(now)
        .ok()
        .and_then(|t| chrono::DateTime::from_timestamp(t, 0))
        .map(|d| d.date_naive().to_string())
        .unwrap_or_default()
}

impl RestoreModel {
    /// Whether the open wallet's card is an owner-heir card (rewalk 1, W-DASH-1: its dashboard
    /// has no view switcher). A wallet Create's finish holds counts too: the card's shape
    /// decides, not how the wallet came to be open (review walkfix1 s1 I1).
    #[must_use]
    pub fn is_owner_heir(&self) -> bool {
        DeviceSetup::from_card(&self.card_values(), super::session_network().as_str()).is_some()
    }

    /// The wallet's device setup: only a restored owner-heir wallet has one (not a wallet
    /// Create's finish holds, and no other card).
    #[must_use]
    pub fn device_setup(&self) -> Option<DeviceSetup> {
        if self.held() {
            return None;
        }
        DeviceSetup::from_card_at(
            &self.card_values(),
            // mr-sitting's own spelling (testnet4 is `testnet`), rw#327 I1.
            super::session_network().as_str(),
            self.device_epoch()?,
        )
    }

    /// R5's epoch (spec 5.3): d(0), the deposit epoch, as Receive reads it (mr's first
    /// receivable epoch of refuge 0 at the 180-day lead, at the session tip); `None` before a
    /// session tip, or when mr answers none or refuses.
    #[must_use]
    pub fn device_epoch(&self) -> Option<u64> {
        self.device_epoch.as_ref().and_then(|(_, _, e)| *e)
    }

    /// Read R5's epoch again when the session tip or the card changed since the last read (spec
    /// 5.3 R5: R5 is built again when its epoch changes). Without a session tip the held value
    /// stays.
    pub fn device_epoch_refresh(&mut self, node: &refugium_node::node::Node) {
        let Some(tip) = node.session_tip() else {
            return;
        };
        let card = self.card_values();
        if self
            .device_epoch
            .as_ref()
            .is_some_and(|(t, c, _)| *t == tip && *c == card)
        {
            return;
        }
        let strings = card.clone();
        let read = move || match crate::balance::first_epoch(
            &strings,
            0,
            crate::epoch::LEAD_DAYS,
            super::session_network(),
            tip,
            &crate::balance::RealAddressApi,
        ) {
            crate::balance::FirstEpoch::Epoch(e) => Some(e),
            _ => None,
        };
        let e = std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn(read)
            .ok()
            .and_then(|h| h.join().ok())
            .flatten();
        self.device_epoch = Some((tip, card, e));
        // W4's address is one of the epoch it was asked for: with another epoch it is read again.
        if let Some(d) = self.device.as_mut()
            && d.asked != e
        {
            d.address = None;
        }
    }

    /// The registered device of the seat of `letter`: the entry of that seat and of the
    /// fingerprint the card's key has there. An entry of another key counts for nothing.
    fn state_seat(&self, letter: char) -> Option<&serde_json::Value> {
        let state = self.wallet_state.as_ref()?;
        let setup = self.device_setup()?;
        let fp = setup
            .seats()
            .iter()
            .find(|s| s.letter == letter)?
            .fp
            .clone();
        let text = |s: &serde_json::Value, k: &str| {
            s.get(k)
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        };
        state.seats.iter().find(|s| {
            text(s, "letter") == Some(letter.to_string()) && text(s, "fp").as_ref() == Some(&fp)
        })
    }

    /// Whether the seat of `letter` is counted: W4 matched for it on this computer.
    #[must_use]
    pub fn device_counted(&self, letter: char) -> bool {
        let Some(s) = self.state_seat(letter) else {
            return false;
        };
        // W-31's rule counts at the current epoch (spec 5.3 R5): W4 matched at R5's epoch. An
        // entry with no "epoch" was written while R5 bound epoch 0.
        let at = s.get("epoch").map_or(Some(0), serde_json::Value::as_u64);
        s.get("address_at")
            .is_some_and(serde_json::Value::is_string)
            && at.is_some()
            && at == self.device_epoch()
    }

    /// The dates of the seat of `letter`: `fp_at`, `registered_at`, `address_at`.
    #[must_use]
    pub fn device_dates(&self, letter: char) -> [Option<String>; 3] {
        let s = self.state_seat(letter);
        let get = |k: &str| {
            s.and_then(|s| s.get(k))
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        };
        [get("fp_at"), get("registered_at"), get("address_at")]
    }

    fn set_seat_date(&mut self, setup: &DeviceSetup, i: usize, key: &str, now: u64) {
        let Some(seat) = setup.seats().get(i) else {
            return;
        };
        let state = self.wallet_state.get_or_insert_with(WalletState::default);
        let letter = seat.letter.to_string();
        let pos = state.seats.iter().position(|s| {
            s.get("letter").and_then(serde_json::Value::as_str) == Some(letter.as_str())
        });
        let mut entry = pos
            .map(|p| state.seats[p].clone())
            .filter(|e| e.get("fp").and_then(serde_json::Value::as_str) == Some(seat.fp.as_str()))
            .unwrap_or_else(|| {
                serde_json::json!({
                    "letter": letter, "fp": seat.fp,
                    "fp_at": null, "registered_at": null, "address_at": null,
                })
            });
        entry[key] = serde_json::Value::String(iso(now));
        if key == "address_at" {
            entry["epoch"] = serde_json::json!(setup.epoch());
        }
        match pos {
            Some(p) => state.seats[p] = entry,
            None => state.seats.push(entry),
        }
    }

    /// W4's address differs: an earlier match of this seat's device counts no longer.
    fn uncount_seat(&mut self, setup: &DeviceSetup, i: usize) {
        let (Some(seat), Some(state)) = (setup.seats().get(i), self.wallet_state.as_mut()) else {
            return;
        };
        for entry in &mut state.seats {
            if entry.get("letter").and_then(serde_json::Value::as_str)
                == Some(seat.letter.to_string().as_str())
            {
                entry["address_at"] = serde_json::Value::Null;
            }
        }
    }

    /// What the wallet page shows of R5; `None` when the wallet has no device setup.
    #[must_use]
    pub fn device_offer(&self) -> Option<DeviceOffer> {
        let setup = self.device_setup()?;
        let counted = setup.seats().iter().any(|s| self.device_counted(s.letter));
        Some(DeviceOffer {
            line: (!counted).then_some(NO_SIGNER_LINE),
            primary: !counted,
            open: self.device.is_some(),
        })
    }

    /// "Set up a signing device": the panel opens at W1r.
    pub fn device_open(&mut self) {
        if self.device_setup().is_some() {
            self.device = Some(DeviceWalk {
                screen: DScreen::W1r,
                from: DScreen::W1r,
                typed: String::new(),
                lines: Vec::new(),
                notice: None,
                address: None,
                asked: None,
            });
        }
    }

    /// The panel closes.
    pub fn device_close(&mut self) {
        self.device = None;
    }

    /// The screen the panel stands on.
    #[must_use]
    pub fn device_screen(&self) -> Option<DScreen> {
        self.device.as_ref().map(|d| d.screen)
    }

    /// W2r's field is edited.
    pub fn device_edit(&mut self, typed: &str) {
        if let Some(d) = self.device.as_mut()
            && d.screen == DScreen::W2r
        {
            d.typed = typed.to_owned();
            d.lines.clear();
        }
    }

    /// The name W3 and W4 call the wallet by: code 1's, else `watch-<set id first 8>`.
    fn device_name(&self, node: &refugium_node::node::Node) -> String {
        self.save_name(node)
            .unwrap_or_else(|| refugium_words::restore::THIS_WALLET.to_owned())
    }

    /// The panel's view.
    #[must_use]
    pub fn device_view(&self, node: &refugium_node::node::Node) -> Option<DeviceView> {
        let setup = self.device_setup()?;
        let d = self.device.as_ref()?;
        let name = self.device_name(node);
        let connected = node.state() == &refugium_node::node::NodeState::Synced;
        let mut v = DeviceView {
            title: refugium_words::restore::SIGNING_DEVICES_3.to_owned(),
            lines: d.lines.clone(),
            ..DeviceView::default()
        };
        if let Some(n) = &d.notice {
            v.lines.insert(0, n.clone());
        }
        let strs = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        match d.screen {
            DScreen::W1r => {
                let (q, answers) = setup.w1r();
                v.text = vec![q];
                v.buttons = answers;
            }
            DScreen::W1s => {
                v.text = vec![W1S_LINE.to_owned()];
                v.more = W1S_MORE.to_owned();
                v.buttons = strs(&[HOLDS_SEED, "Back"]);
            }
            DScreen::W1g => {
                v.text = vec![W1G_LINE.to_owned()];
                v.rows = setup.w1g_rows();
                v.more = setup.w1g_more();
                v.guide_line = NO_OFFLINE_LINE.to_owned();
                v.buttons = strs(&[HOLDS_SEED, "How", "Back"]);
            }
            DScreen::Guide => {
                v.title = refugium_words::restore::AN_OFFLINE_COMPUTER.to_owned();
                v.text = GUIDE.iter().map(|s| (*s).to_owned()).collect();
                v.buttons = strs(&["Close"]);
            }
            DScreen::W2r => {
                v.text = vec![W2R_LINE.to_owned()];
                v.field = true;
                v.typed = d.typed.clone();
                v.buttons = strs(&W2R_BUTTONS);
            }
            DScreen::W3(i) => {
                v.text = vec![setup.spends_line(i), DeviceSetup::reg_text(&name)];
                v.buttons = strs(&[
                    "Done",
                    "Save the registration file…",
                    "The device refused it",
                    "Back",
                ]);
            }
            DScreen::W4(_) => match &d.address {
                Some(Ok(a)) => {
                    v.text = vec![DeviceSetup::addr_text(&name, a)];
                    v.buttons = strs(&["Yes, it matches", "No, it is different", "Back"]);
                }
                Some(Err(line)) => {
                    v.text = vec![line.clone()];
                    v.buttons = strs(&["Back"]);
                }
                None => {
                    v.text = vec![if connected {
                        crate::create::walk_address::OP_ADDR_WAITING.to_owned()
                    } else {
                        crate::create::walk_address::OP_ADDR_NO_NODE.to_owned()
                    }];
                    v.buttons = strs(&["Back"]);
                }
            },
            DScreen::Counted(i) => {
                v.text = vec![setup.counted_text(i, &name)];
                v.buttons = strs(&["Done"]);
            }
        }
        Some(v)
    }

    /// Press button `button` of the panel's screen (the view's `buttons`, in order); `now` is
    /// this computer's time in seconds. W3's "Save the registration file…" asks the caller.
    pub fn device_press(
        &mut self,
        node: &refugium_node::node::Node,
        button: usize,
        now: u64,
    ) -> DeviceAction {
        let Some(view) = self.device_view(node) else {
            return DeviceAction::None;
        };
        let Some(label) = view.buttons.get(button).cloned() else {
            return DeviceAction::None;
        };
        let Some(setup) = self.device_setup() else {
            return DeviceAction::None;
        };
        let Some(screen) = self.device.as_ref().map(|d| d.screen) else {
            return DeviceAction::None;
        };
        let name = self.device_name(node);
        let go = |m: &mut Self, to: DScreen| {
            if let Some(d) = m.device.as_mut() {
                d.from = d.screen;
                d.screen = to;
                d.notice = None;
            }
        };
        match (screen, label.as_str()) {
            (DScreen::W1r, _) => match button {
                0 => go(self, DScreen::W1s),
                1 => go(self, DScreen::W2r),
                _ => go(self, DScreen::W1g),
            },
            (DScreen::W1s | DScreen::W1g, HOLDS_SEED) => go(self, DScreen::W2r),
            (DScreen::W1s | DScreen::W1g | DScreen::W2r, "Back") => go(self, DScreen::W1r),
            (DScreen::W1g, "How") => go(self, DScreen::Guide),
            (DScreen::Guide, "Close") => {
                let back = self.device.as_ref().map_or(DScreen::W1r, |d| d.from);
                go(self, back);
            }
            (DScreen::W2r, "Check") => {
                let typed = self
                    .device
                    .as_ref()
                    .map(|d| d.typed.clone())
                    .unwrap_or_default();
                match setup.check_fingerprint(&typed) {
                    Fp::Format(l) => self.set_device_lines(vec![l]),
                    Fp::NoMatch(l) => self.set_device_lines(l.to_vec()),
                    Fp::Seat(i, _) => {
                        self.set_seat_date(&setup, i, "fp_at", now);
                        go(self, DScreen::W3(i));
                    }
                }
            }
            (DScreen::W3(i), "Done") => {
                self.set_seat_date(&setup, i, "registered_at", now);
                if let Some(d) = self.device.as_mut() {
                    d.address = None;
                }
                go(self, DScreen::W4(i));
            }
            (DScreen::W3(_), "Save the registration file…") => {
                return DeviceAction::SaveRegistration;
            }
            (DScreen::W3(i), "The device refused it") => {
                let text = DeviceSetup::refused_text(&name);
                let _ = i;
                go(self, DScreen::W2r);
                if let Some(d) = self.device.as_mut() {
                    d.notice = Some(text);
                }
            }
            (DScreen::W3(_), "Back") => go(self, DScreen::W2r),
            (DScreen::W4(i), "Yes, it matches") => {
                self.set_seat_date(&setup, i, "address_at", now);
                go(self, DScreen::Counted(i));
            }
            (DScreen::W4(i), "No, it is different") => {
                let text = setup.differs_text(&name);
                self.uncount_seat(&setup, i);
                go(self, DScreen::W3(i));
                if let Some(d) = self.device.as_mut() {
                    d.notice = Some(text);
                }
            }
            (DScreen::W4(i), "Back") => go(self, DScreen::W3(i)),
            (DScreen::Counted(_), "Done") => self.device = None,
            _ => {}
        }
        DeviceAction::None
    }

    fn set_device_lines(&mut self, lines: Vec<String>) {
        if let Some(d) = self.device.as_mut() {
            d.lines = lines;
        }
    }

    /// The registration file W3 offers: mr's policy for the wallet's first refuge at its epoch,
    /// slot 0, at the session tip, in the Coldcard file form.
    pub fn device_registration_file(
        &self,
        node: &refugium_node::node::Node,
    ) -> Result<crate::saveload::file::Registration, String> {
        use mr_codec::api::{
            GuardRequest, KeyRequest, MemberRequest, SeatCheckRequest, TipRequest,
        };
        let tip = node
            .session_tip()
            .ok_or_else(|| crate::create::walk_address::OP_ADDR_NO_NODE.to_owned())?;
        let inputs = self.inputs().ok_or_else(String::new)?;
        let epoch = self.device_setup().ok_or_else(String::new)?.epoch();
        let name = self.device_name(node);
        let height = u32::try_from(tip.blocks)
            .map_err(|_| refugium_words::restore::THE_TIP_IS_OUT_OF_RANGE_4.to_owned())?;
        let time = u32::try_from(tip.mediantime)
            .map_err(|_| refugium_words::restore::THE_TIP_IS_OUT_OF_RANGE_5.to_owned())?;
        let build = move || {
            let inputs = super::check::prepared(inputs, super::session_network())?;
            let req = MemberRequest {
                card: inputs.card.clone(),
                epoch,
                shape: None,
                slot: 0,
                keys: KeyRequest {
                    keys: inputs.keys.clone(),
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
                seat_checks: SeatCheckRequest {
                    seat_check: inputs.seat_checks.clone(),
                },
                ..MemberRequest::default()
            };
            let mut io = mr_codec::api::ScriptedIo::new("");
            let o = mr_codec::api::member_policy(req, super::session_network(), &mut io);
            match &o.result {
                Ok((_, Some(p))) => Ok((p.desc_template.clone(), p.keys_info.clone())),
                _ => {
                    let text = o.stderr();
                    Err(if text.trim().is_empty() {
                        refugium_words::restore::MR_REFUSED_2.to_owned()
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
            .map_err(|_| refugium_words::restore::MR_DID_NOT_FINISH_2.to_owned())??;
        let json = serde_json::json!({
            "name": name, "desc_template": desc_template, "keys_info": keys_info,
        });
        Ok(crate::saveload::file::Registration {
            name,
            bytes: serde_json::to_vec_pretty(&json).map_err(|e| e.to_string())?,
        })
    }

    /// W3's registration file was saved or refused: its line shows on the screen.
    pub fn device_note(&mut self, line: String) {
        if let Some(d) = self.device.as_mut() {
            d.notice = Some(line);
        }
    }

    /// W4 is shown with no address and no line yet: the first address is due once the node is
    /// Synced and no job runs.
    #[must_use]
    pub fn device_address_due(&self, node: &refugium_node::node::Node) -> bool {
        matches!(
            self.device,
            Some(DeviceWalk {
                screen: DScreen::W4(_),
                address: None,
                ..
            })
        ) && node.state() == &refugium_node::node::NodeState::Synced
            && node.running().is_none()
    }

    /// Start W4's address job (the Open walk's job over this wallet's inputs).
    pub fn begin_device_address(
        &mut self,
        node: &mut refugium_node::node::Node,
    ) -> Option<crate::create::walk_address::WalkAddressCall> {
        if !self.device_address_due(node) {
            return None;
        }
        let inputs = self.inputs()?;
        let epoch = self.device_setup()?.epoch();
        let name = self.device_name(node);
        if let Some(d) = self.device.as_mut() {
            d.asked = Some(epoch);
        }
        let ticket = node
            .begin_job_as(
                refugium_node::job::JobKind::ReceiveRead,
                refugium_words::restore::SHOW_THE_FIRST_ADDRESS_2,
            )
            .ok()?;
        Some(crate::create::walk_address::WalkAddressCall::for_wallet(
            ticket,
            inputs,
            name,
            self.generation,
            epoch,
        ))
    }

    /// W4's address job ended: the node takes its end, the panel its address or the line.
    pub fn finish_device_address(
        &mut self,
        node: &mut refugium_node::node::Node,
        done: crate::create::walk_address::WalkAddressDone,
    ) {
        let (stamp, result) = done.settle(node);
        if stamp != crate::create::walk_address::Stamp::Restore(self.generation) {
            return;
        }
        let epoch = self.device_epoch();
        if let (Some(d), Some(r)) = (self.device.as_mut(), result)
            && matches!(d.screen, DScreen::W4(_))
            && d.asked == epoch
        {
            d.address = Some(r);
        }
    }
}

/// The dates of every seat the record holds, by letter (for tests and the saved record).
#[must_use]
pub fn seat_dates(state: &WalletState) -> BTreeMap<String, [Option<String>; 3]> {
    state
        .seats
        .iter()
        .filter_map(|s| {
            let l = s.get("letter")?.as_str()?.to_owned();
            let get = |k: &str| {
                s.get(k)
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned)
            };
            Some((l, [get("fp_at"), get("registered_at"), get("address_at")]))
        })
        .collect()
}
