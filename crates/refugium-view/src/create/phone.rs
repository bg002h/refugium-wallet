//! W2 phase B (design/SPEC_w2_mr_gui_sitting.md §W2-12): the phone wallet question of
//! step 4, the `hot` block of the plan (I1) and the draft's `hot` object.

use mr_codec::sitting::{closing, handback, plan};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::keys::KeyField;
use super::menu::seeds::{Make, SeedId, SeedKind};
use super::{
    CreateModel, Entry, RowId, W2_C_01, W2_C_02, W2_C_03, W2_C_04, W2_C_05, W2_C_06, W2_C_07,
    W2_C_08, W2_C_09, W2_H_01, W2_H_05, W2_H_06, W2_W_01, W2_W_02, W2_W_03, W2_W_05, W2_W_06,
    w2_h_02, w2_h_03, w2_h_07, w2_h_08, w2_w_04,
};
use crate::wizard::texts::fill;

/// How writing I8 went for the card shown (§W2-12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ClosingFile {
    /// Written at the closing-in path.
    Written,
    /// Not written: the OS error (W2-C-07).
    Failed(String),
    /// A `hot` plan whose mr output has not exactly one phone wallet check command (W2-C-08).
    NoSpan,
}

/// The closing file's state and the last read's refusal.
#[derive(Clone, Debug, Default)]
pub(super) struct ClosingState {
    pub(super) file: Option<ClosingFile>,
    /// I8's bytes, for "Write the closing file again".
    pub(super) bytes: Vec<u8>,
    /// W2-C-03 or W2-C-04 of the last read.
    pub(super) note: Option<String>,
    /// "None of these" is chosen (W2-W-05; not kept in the draft).
    pub(super) none: bool,
}

/// I8's `arg` words (§W2-12; W1T §T10.1): the one backquoted span of `create`'s stdout that
/// begins `` `mr verify MR1_CARD `` and holds ` --hot-record `, after `mr verify`, with the
/// card's strings for `MR1_CARD`, the parent key's seat records for `"KEY_1" "KEY_2"`,
/// quotes removed. `None` for none or more than one such span.
fn closing_args(
    stdout: &[String],
    cards: &[String],
    hb: &handback::HandBack,
) -> Option<Vec<String>> {
    let text = stdout.join("\n");
    let spans: Vec<&str> = text
        .split('`')
        .enumerate()
        .filter(|(i, p)| {
            i % 2 == 1 && p.starts_with("mr verify MR1_CARD") && p.contains(" --hot-record ")
        })
        .map(|(_, p)| p)
        .collect();
    let [span] = spans.as_slice() else {
        return None;
    };
    let parent = hb
        .keys
        .iter()
        .find(|k| Some(k.letter) == hb.hot.as_ref().map(|h| h.letter))?;
    let records: Vec<String> = parent
        .records
        .iter()
        .map(|r| format!("@{}=[{}/{}]{}", r.seat, r.fingerprint, r.path, r.xpub))
        .collect();
    let mut out = Vec::new();
    for w in span.split_whitespace().skip(2) {
        match w.trim_matches('"') {
            "MR1_CARD" => out.extend(cards.iter().cloned()),
            "KEY_1" => out.extend(records.iter().cloned()),
            "KEY_2" => {}
            other => out.push(other.to_owned()),
        }
    }
    Some(out)
}

/// The two radios of W2-H-01.
pub const PHONE_NO: &str = refugium_words::create::NO;
/// The two radios of W2-H-01.
pub const PHONE_YES: &str = refugium_words::create::YES;
/// The "Whose" select's label (§W2-12).
pub const PHONE_WHOSE: &str = refugium_words::create::WHOSE;
/// The "From which seed" select's label (§W2-12).
pub const PHONE_FROM: &str = refugium_words::create::FROM_WHICH_SEED;
/// The "Words" select's label (§W2-12).
pub const PHONE_WORDS: &str = refugium_words::create::WORDS;
/// The one action of W2-H-03 and W2-H-07 (§W2-12, STOP-9).
pub const HOT_DECLINE: &str = refugium_words::create::HOT_DECLINE;

/// The closing result's action (§W2-12).
pub const CLOSING_READ: &str = "Read the closing result";
/// The action after a failed write of the closing file (§W2-12).
pub const CLOSING_WRITE_AGAIN: &str = "Write the closing file again";

/// What reading the closing result gave (§W2-12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClosingRead {
    /// `result pass`.
    Pass,
    /// `result fail`.
    Fail,
    /// W2-C-03 or W2-C-04: the text shown, nothing kept.
    Refused(String),
}

/// One account radio of W2-W-03.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountPick {
    /// 86, 84, 49 or 44.
    pub account: u16,
    /// `BIP <n>: <its first address>`.
    pub label: String,
    /// It is the chosen one.
    pub chosen: bool,
}

/// What step 5 shows after W2-C-05 (§W2-13).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpendWatch {
    /// W2-W-01.
    pub body: &'static str,
    /// "Spend from this computer".
    pub spend_label: &'static str,
    /// Always false: no hot wallet yet (STOP-4).
    pub spend_enabled: bool,
    /// W2-W-02.
    pub spend_reason: &'static str,
    /// "Watch only; my phone spends".
    pub watch_label: &'static str,
    /// Watch only is chosen.
    pub watch: bool,
    /// W2-W-03 with Watch only chosen.
    pub account_question: Option<&'static str>,
    /// The four accounts, in the order BIP 86, 84, 49, 44; empty before Watch only.
    pub accounts: Vec<AccountPick>,
    /// W2-W-06.
    pub none_label: &'static str,
    /// W2-W-04 once an account is chosen.
    pub account_line: Option<String>,
    /// W2-W-05 after "None of these".
    pub none_warning: Option<String>,
}

/// What steps 5 and 6 show of the closing check (§W2-12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosingView {
    /// W2-C-01 and W2-C-02, -07 or -08, or W2-C-05, or W2-C-06; then a refusal of the
    /// last read.
    pub lines: Vec<String>,
    /// The actions offered.
    pub actions: Vec<&'static str>,
    /// The check passed (W2-C-05): the line shows the pass glyph, not the warning triangle.
    pub pass: bool,
}

/// What shows when the plan has a phone wallet and the hand-back has none (§W2-12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HotNotice {
    /// W2-H-03 (letter plan), W2-H-07 (`hot ?`), or W2-H-05 once the action is taken.
    pub text: String,
    /// [`HOT_DECLINE`] until it is taken.
    pub action: Option<&'static str>,
}

/// The closing check's result kept in the draft (§W2-15 `hot.closing`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closing {
    /// `result pass`.
    Pass,
    /// `result fail`.
    Fail,
}

/// The phone wallet answers (§W2-15 `hot`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Hot {
    pub(super) on: bool,
    pub(super) holder: Option<RowId>,
    pub(super) parent: Option<SeedId>,
    pub(super) words: u8,
    pub(super) plate: bool,
    pub(super) declined: bool,
    pub(super) backup_binding: Option<String>,
    pub(super) backups: Option<super::backups::Receipt>,
    pub(super) closing: Option<Closing>,
    pub(super) watch: bool,
    pub(super) account: Option<u16>,
}

impl Default for Hot {
    fn default() -> Self {
        Hot {
            on: false,
            holder: None,
            parent: None,
            words: 24,
            plate: true,
            declined: false,
            backup_binding: None,
            backups: None,
            closing: None,
            watch: false,
            account: None,
        }
    }
}

/// One entry of a select: its id, label and whether it is the chosen one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pick<T> {
    /// What the entry stands for.
    pub id: T,
    /// Its label.
    pub label: String,
    /// It is the chosen entry.
    pub chosen: bool,
}

/// The "Phone wallet" section (§W2-12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhoneSection {
    /// W2-H-01.
    pub question: &'static str,
    /// The answer is Yes.
    pub on: bool,
    /// "Whose": the persons offered.
    pub whose: Vec<Pick<RowId>>,
    /// "From which seed": the chosen person's seeds offered.
    pub parents: Vec<Pick<SeedId>>,
    /// "Words": 24 and 12; empty for a brought parent or with the answer No.
    pub words: Vec<Pick<u8>>,
    /// W2-H-06; empty with the answer No.
    pub plate_hint: String,
    /// W2-H-02, or W2-H-08 for a brought parent; empty with the answer No.
    pub hint: String,
}

/// The phone wallet's account paths in the plan: BIP 86, 84, 49 and 44, account 0, at the
/// network's coin type.
pub fn phone_paths(network: mr_codec::api::Network) -> Vec<String> {
    let coin = network.coin_type();
    [86, 84, 49, 44]
        .map(|purpose| format!("m/{purpose}h/{coin}h/0h"))
        .to_vec()
}

impl CreateModel {
    /// The seeds a phone wallet can be made from (§W2-12 "Whose", "From which seed"): a
    /// sitting seed of the Creator, the emergency key or a Co-signer, never an Heir's.
    fn phone_seeds(&self) -> Vec<SeedId> {
        if self.entry != Entry::BuildMyOwn {
            return Vec::new();
        }
        let seeds = self.build_seeds();
        seeds
            .iter()
            .copied()
            .filter(|s| s.kind != SeedKind::Heir)
            .filter(|s| self.makes.get(*s).is_some() && !self.ambiguous_brought(*s, &seeds))
            .collect()
    }

    /// A brought parent has only a person and role in the plan, no ordinal.
    pub(super) fn ambiguous_brought(&self, s: SeedId, seeds: &[SeedId]) -> bool {
        matches!(s.kind, SeedKind::Creator | SeedKind::Cosigner)
            && self.phone_brought(s)
            && seeds.iter().any(|&other| {
                other != s
                    && other.person == s.person
                    && other.kind == s.kind
                    && self.phone_brought(other)
            })
    }

    /// The persons offered, in row order.
    fn phone_people(&self) -> Vec<RowId> {
        let seeds = self.phone_seeds();
        self.people
            .ids()
            .into_iter()
            .filter(|p| seeds.iter().any(|s| s.person == *p))
            .collect()
    }

    /// The chosen person and seed whatever the answer: the stored ones while they are still
    /// offered, else the first.
    fn phone_choice(&self) -> Option<(RowId, SeedId)> {
        let people = self.phone_people();
        let seeds = self.phone_seeds();
        let holder = self
            .sitting
            .hot
            .holder
            .filter(|h| people.contains(h))
            .or_else(|| people.first().copied())?;
        let parent = self
            .sitting
            .hot
            .parent
            .filter(|s| s.person == holder && seeds.contains(s))
            .or_else(|| seeds.iter().copied().find(|s| s.person == holder))?;
        Some((holder, parent))
    }

    /// The person and seed of the phone wallet when the answer is Yes.
    fn phone_effective(&self) -> Option<(RowId, SeedId)> {
        self.sitting.hot.on.then(|| self.phone_choice()).flatten()
    }

    fn phone_brought(&self, s: SeedId) -> bool {
        self.makes.get(s) == Some(Make::Existing)
    }

    /// "Phone wallet" (§W2-12); `None` when no person is eligible.
    pub fn phone_section(&self) -> Option<PhoneSection> {
        let (holder, parent) = self.phone_choice()?;
        let on = self.sitting.hot.on;
        let h = &self.sitting.hot;
        let whose = self
            .phone_people()
            .into_iter()
            .map(|p| Pick {
                id: p,
                label: self.people.title(p),
                chosen: p == holder,
            })
            .collect();
        let parents = self
            .phone_seeds()
            .into_iter()
            .filter(|s| s.person == holder)
            .map(|s| Pick {
                id: s,
                label: self.seed_title(s),
                chosen: s == parent,
            })
            .collect();
        let brought = self.phone_brought(parent);
        let title = self.people.title(parent.person);
        let letter = (!brought).then(|| self.letters.get(parent).unwrap_or('?'));
        let words = if on && !brought {
            [24u8, 12]
                .into_iter()
                .map(|w| Pick {
                    id: w,
                    label: format!("{w} words"),
                    chosen: h.words == w,
                })
                .collect()
        } else {
            Vec::new()
        };
        let (hint, plate_hint) = if !on {
            (String::new(), String::new())
        } else {
            (
                match letter {
                    Some(l) => w2_h_02(&title, l, h.words),
                    None => {
                        let numbered = self.build_seeds().iter().any(|&s| {
                            s != parent && s.person == parent.person && s.kind == parent.kind
                        });
                        let name = if numbered {
                            self.seed_title(parent)
                        } else {
                            title.clone()
                        };
                        w2_h_08(&self.people.title(holder), &name)
                    }
                },
                W2_H_06.to_owned(),
            )
        };
        Some(PhoneSection {
            question: W2_H_01,
            on,
            whose,
            parents,
            words,
            plate_hint,
            hint,
        })
    }

    /// The seed chosen as the phone wallet's parent; `None` with the answer No.
    pub fn phone_parent(&self) -> Option<SeedId> {
        self.phone_effective().map(|(_, s)| s)
    }

    /// Answer W2-H-01; whether the answer changed. Yes needs a person to offer.
    pub fn set_phone_wallet(&mut self, on: bool) -> bool {
        if on == self.sitting.hot.on || (on && self.phone_choice().is_none()) {
            return false;
        }
        self.sitting.hot.on = on;
        self.sitting.hot.declined = false;
        self.changed(false);
        true
    }

    /// Choose whose phone wallet; whether it changed. The first of their seeds is the parent.
    pub fn set_phone_holder(&mut self, p: RowId) -> bool {
        if !self.phone_people().contains(&p) || self.phone_choice().map(|c| c.0) == Some(p) {
            return false;
        }
        self.sitting.hot.holder = Some(p);
        self.sitting.hot.parent = None;
        self.sitting.hot.declined = false;
        self.changed(false);
        true
    }

    /// Choose the parent seed (one of the chosen person's); whether it changed.
    pub fn set_phone_parent(&mut self, s: SeedId) -> bool {
        let Some((holder, parent)) = self.phone_choice() else {
            return false;
        };
        if s == parent || s.person != holder || !self.phone_seeds().contains(&s) {
            return false;
        }
        self.sitting.hot.holder = Some(holder);
        self.sitting.hot.parent = Some(s);
        self.sitting.hot.declined = false;
        self.changed(false);
        true
    }

    /// Choose 12 or 24 words (not for a brought parent); whether it changed.
    pub fn set_phone_words(&mut self, w: u8) -> bool {
        let Some((_, parent)) = self.phone_choice() else {
            return false;
        };
        if !matches!(w, 12 | 24) || w == self.sitting.hot.words || self.phone_brought(parent) {
            return false;
        }
        self.sitting.hot.words = w;
        self.changed(false);
        true
    }

    /// The notice of a hand-back with no `hot` block for a plan with one (§W2-12).
    pub fn phone_notice(&self) -> Option<HotNotice> {
        let e = self.sitting.exported.as_ref()?;
        let plan = plan::parse(&e.bytes).ok()?;
        let planned = plan.hot?;
        let hb = handback::parse(&self.sitting.read.as_ref()?.bytes).ok()?;
        if hb.hot.is_some() {
            return None;
        }
        if self.sitting.hot.declined {
            return Some(HotNotice {
                text: W2_H_05.to_owned(),
                action: None,
            });
        }
        let text = match planned.parent {
            plan::HotParent::Letter { letter, .. } => w2_h_03(letter),
            plan::HotParent::Brought { person, role } => {
                let l = hb
                    .keys
                    .iter()
                    .zip(&plan.keys)
                    .find(|(_, k)| {
                        k.person == person && k.role == role && k.make == plan::Make::Existing
                    })
                    .map_or('?', |(k, _)| k.letter);
                w2_h_07(l)
            }
        };
        Some(HotNotice {
            text,
            action: Some(HOT_DECLINE),
        })
    }

    /// Take "Make the card without a phone wallet"; whether it changed. The hand-back
    /// and the plan stay as they are (§W2-12).
    pub fn decline_phone_wallet(&mut self) -> bool {
        if self.phone_notice().is_none_or(|n| n.action.is_none()) {
            return false;
        }
        self.sitting.hot.declined = true;
        true
    }

    /// The `hot_*` fields of a Mint (§W2-12): the plan has a `hot` block and the hand-back
    /// answers it.
    pub(super) fn hot_request(&self) -> Option<super::run::HotRequest> {
        let e = self.sitting.exported.as_ref()?;
        plan::parse(&e.bytes).ok()?.hot?;
        let hb = handback::parse(&self.sitting.read.as_ref()?.bytes).ok()?;
        let h = hb.hot?;
        let parent = hb.keys.iter().find(|k| k.letter == h.letter)?;
        // `create` asks the device's name (a free label, printed in the kit notes, never a
        // secret): "<holder>'s phone", the holder's title cut to what `create` accepts.
        let title = self
            .build_seeds()
            .into_iter()
            .find(|s| {
                self.plan_person(*s)
                    .is_some_and(|(p, _)| p == parent.person)
            })
            .map_or_else(String::new, |s| self.people.title(s.person));
        let words: Vec<String> = title
            .split_whitespace()
            .take(2)
            .map(|w| w.chars().take(12).collect())
            .collect();
        let device = refugium_words::create::s_phone(words.join(" "))
            .trim_start_matches("'s ")
            .to_owned();
        Some(super::run::HotRequest {
            device,
            child: format!("{}:{}", h.letter, h.words),
            record: format!("{}/{}/{}={}", h.letter, h.words, h.index, h.word1),
            keys: h.keys,
            parent_passphrase: h.parent_passphrase,
            parent_fp: parent.fingerprint.clone(),
            first: h.letter.to_string(),
        })
    }

    /// The `role` values, the one that lists the phone wallet's parent letter gaining
    /// `,hot` (§W2-12; a kit lists `hot`).
    pub(super) fn role_values_with_hot(&self) -> Vec<String> {
        let mut v = super::menu::derive::role_values(&self.people, &self.plane, &self.letters);
        let Some(h) = self.hot_request() else {
            return v;
        };
        let l = h.first;
        if let Some(r) = v.iter_mut().find(|r| {
            r.split_once(':')
                .is_some_and(|(_, ls)| ls.split(',').any(|x| x == l))
        }) {
            r.push_str(",hot");
        }
        v
    }

    /// "Spend or watch" (§W2-13): `None` until the closing check passed.
    pub fn spend_or_watch(&self) -> Option<SpendWatch> {
        if self.sitting.hot.closing != Some(Closing::Pass) || self.hot_request().is_none() {
            return None;
        }
        self.minted.as_ref()?;
        let h = &self.sitting.hot;
        let accounts = if h.watch {
            self.phone_addresses()
                .into_iter()
                .map(|(account, address)| AccountPick {
                    account,
                    label: refugium_words::create::bip_2(account, &address),
                    chosen: h.account == Some(account),
                })
                .collect()
        } else {
            Vec::new()
        };
        Some(SpendWatch {
            body: W2_W_01,
            spend_label: refugium_words::create::SPEND_FROM_THIS_COMPUTER,
            spend_enabled: false,
            spend_reason: W2_W_02,
            watch_label: refugium_words::create::WATCH_ONLY_MY_PHONE_SPENDS,
            watch: h.watch,
            account_question: h.watch.then_some(W2_W_03),
            accounts,
            none_label: W2_W_06,
            account_line: h
                .account
                .filter(|_| h.watch)
                .map(|a| w2_w_04(&format!("BIP {a}"))),
            none_warning: (h.watch && self.sitting.closing.none).then(|| W2_W_05.to_owned()),
        })
    }

    /// The four first addresses Mint printed for the phone wallet (mr's cheap wallet line:
    /// `first receive address of account 0: <a> (BIP 86), <a> (BIP 84), ...`).
    fn phone_addresses(&self) -> Vec<(u16, String)> {
        const KEY: &str = "first receive address of account 0: ";
        let Some(m) = &self.minted else {
            return Vec::new();
        };
        let Some(line) = m
            .stdout
            .iter()
            .find_map(|l| l.split_once(KEY).map(|(_, r)| r))
        else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for part in line.split(", ") {
            let Some((addr, bip)) = part.trim().rsplit_once(" (BIP ") else {
                continue;
            };
            if let Ok(n) = bip.trim_end_matches(')').parse::<u16>() {
                out.push((n, addr.to_owned()));
            }
        }
        out
    }

    /// The Open walk's phone wallet rows (`BIP <n>: <first address>`), from the card's phone
    /// wallet; none when the card has none (spec 3.3.5, RW-2 gap 2c).
    pub fn walk_phone_accounts(&self) -> Vec<String> {
        if self.walk().is_none_or(|w| w.input().hot.is_none()) {
            return Vec::new();
        }
        self.phone_addresses()
            .into_iter()
            // not words: the walk reads the account back from it.
            .map(|(account, address)| format!("BIP {account}: {address}"))
            .collect()
    }

    /// Choose "Watch only; my phone spends" (or leave it); whether it changed. The account
    /// goes with it.
    pub fn choose_watch(&mut self, on: bool) -> bool {
        if self.spend_or_watch().is_none() || self.sitting.hot.watch == on {
            return false;
        }
        self.sitting.hot.watch = on;
        self.sitting.hot.account = None;
        self.sitting.closing.none = false;
        true
    }

    /// Choose the account the phone wallet's first address matches (86, 84, 49, 44), or
    /// `None` for "None of these" (W2-W-05); whether it changed.
    pub fn choose_account(&mut self, account: Option<u16>) -> bool {
        if !self.sitting.hot.watch || self.spend_or_watch().is_none() {
            return false;
        }
        match account {
            Some(a) if [86, 84, 49, 44].contains(&a) => {
                if self.sitting.hot.account == Some(a) {
                    return false;
                }
                self.sitting.hot.account = Some(a);
                self.sitting.closing.none = false;
            }
            Some(_) => return false,
            None => {
                if self.sitting.closing.none && self.sitting.hot.account.is_none() {
                    return false;
                }
                self.sitting.hot.account = None;
                self.sitting.closing.none = true;
            }
        }
        true
    }

    /// Whether the exchange is complete (D1's ruling, text (5)): W2-C-05 shows and W2-W-04
    /// shows (an account is kept); "Make the card without a phone wallet" completes it at
    /// Minted; a card with no phone wallet planned is complete at Minted. Create's finish waits
    /// for it.
    pub fn exchange_complete(&self) -> bool {
        if self.minted.is_none() || self.entry != Entry::BuildMyOwn {
            return false;
        }
        let planned = self
            .sitting
            .exported
            .as_ref()
            .and_then(|e| plan::parse(&e.bytes).ok())
            .is_some_and(|p| p.hot.is_some());
        if !planned {
            return true;
        }
        if self.hot_request().is_none() {
            return self.sitting.hot.declined;
        }
        let h = &self.sitting.hot;
        h.closing == Some(Closing::Pass) && h.watch && h.account.is_some()
    }

    /// The closing check on steps 5 and 6; `None` before a card is minted.
    pub fn closing_view(&self) -> Option<ClosingView> {
        self.minted.as_ref()?;
        self.sitting.read.as_ref()?;
        self.sitting.exported.as_ref()?;
        if self.entry != Entry::BuildMyOwn {
            return None;
        }
        match self.sitting.hot.closing {
            Some(Closing::Pass) => {
                return Some(ClosingView {
                    lines: vec![W2_C_05.to_owned()],
                    actions: Vec::new(),
                    pass: true,
                });
            }
            Some(Closing::Fail) => {
                return Some(ClosingView {
                    lines: vec![W2_C_06.to_owned()],
                    actions: Vec::new(),
                    pass: false,
                });
            }
            None => {}
        }
        let (path, _) = self.sit_command()?.closing?;
        let shown = path.display().to_string();
        let mut lines = vec![W2_C_01.to_owned()];
        let mut actions = Vec::new();
        // After a reload the file's state is not kept: it was written when the card was minted.
        match self
            .sitting
            .closing
            .file
            .clone()
            .unwrap_or(ClosingFile::Written)
        {
            ClosingFile::Written => {
                lines.push(fill(W2_C_02, &[("<path>", &shown)]));
                actions.push(CLOSING_READ);
            }
            ClosingFile::Failed(os) => {
                lines.push(fill(W2_C_07, &[("<path>", &shown), ("<os error>", &os)]));
                actions.push(CLOSING_WRITE_AGAIN);
            }
            ClosingFile::NoSpan => lines.push(W2_C_08.to_owned()),
        }
        lines.extend(self.sitting.closing.note.clone());
        Some(ClosingView {
            lines,
            actions,
            pass: false,
        })
    }

    /// Read the closing result at the closing-out path (§W2-12).
    pub fn read_closing_result(&mut self) -> ClosingRead {
        let Some(((_, out), e)) = self
            .sit_command()
            .and_then(|c| c.closing)
            .zip(self.sitting.exported.clone())
        else {
            return ClosingRead::Refused(String::new());
        };
        let shown = out.display().to_string();
        let unread = |why: String| {
            ClosingRead::Refused(fill(W2_C_03, &[("<path>", &shown), ("<os error>", &why)]))
        };
        let refused = match super::sitting::read_regular_bounded(&out, 1_048_576) {
            Err(err) => unread(err.to_string()),
            Ok(bytes) => match closing::parse_i9(&bytes) {
                Err(err) => unread(err.to_string()),
                Ok(i9) => {
                    let hex = |b: &[u8]| -> String {
                        Sha256::digest(b)
                            .iter()
                            .map(|x| format!("{x:02x}"))
                            .collect()
                    };
                    let sha = hex(&e.bytes);
                    // s1 I-1: the result names the I8 it checked; this card's is the one
                    // written last (none for W2-C-08: no I8, so no result is this card's).
                    let this_card = self.sitting.hot.backup_binding.as_deref()
                        == Some(&i9.closing_in_sha256)
                        || (!self.sitting.closing.bytes.is_empty()
                            && i9.closing_in_sha256 == hex(&self.sitting.closing.bytes));
                    let network = plan::parse(&e.bytes).map(|p| p.network).unwrap_or_default();
                    let differs = if i9.plan_id != e.plan_id {
                        Some("plan-id")
                    } else if i9.plan_sha256 != sha {
                        Some("plan-sha256")
                    } else if i9.network != network {
                        Some("network")
                    } else {
                        None
                    };
                    match differs {
                        Some(what) => ClosingRead::Refused(fill(
                            W2_C_04,
                            &[
                                ("<path>", &shown),
                                ("<plan-id, plan-sha256 or network>", what),
                            ],
                        )),
                        None if !this_card => {
                            ClosingRead::Refused(fill(W2_C_09, &[("<path>", &shown)]))
                        }
                        None if i9.pass => ClosingRead::Pass,
                        None => ClosingRead::Fail,
                    }
                }
            },
        };
        match &refused {
            ClosingRead::Refused(t) => self.sitting.closing.note = Some(t.clone()),
            other => {
                self.sitting.closing.note = None;
                self.sitting.hot.closing = Some(if *other == ClosingRead::Pass {
                    Closing::Pass
                } else {
                    Closing::Fail
                });
            }
        }
        refused
    }

    /// Write the closing file again at the same path; whether it was written.
    pub fn write_closing_again(&mut self) -> bool {
        if !matches!(self.sitting.closing.file, Some(ClosingFile::Failed(_))) {
            return false;
        }
        self.put_closing();
        matches!(self.sitting.closing.file, Some(ClosingFile::Written))
    }

    /// After a Mint that gave a card (§W2-12, W1T §T19.3 items 2 and 3): the closing file
    /// I8 at the closing-in path, for every plan with a hand-back read.
    pub(super) fn prepare_closing(&mut self) {
        let previous = self.sitting.hot.backup_binding.take();
        self.prepare_closing_records();
        if previous.is_none() || previous != self.sitting.hot.backup_binding {
            self.drop_creator_photo();
        }
    }

    fn prepare_closing_records(&mut self) {
        self.sitting.hot.backups = None;
        self.sitting.hot.backup_binding = None;
        self.sitting.closing = ClosingState::default();
        self.sitting.hot.closing = None;
        self.sitting.hot.watch = false;
        self.sitting.hot.account = None;
        let (Some(m), Some(e), Some(r)) =
            (&self.minted, &self.sitting.exported, &self.sitting.read)
        else {
            return;
        };
        let (Ok(planned), Ok(hb)) = (plan::parse(&e.bytes), handback::parse(&r.bytes)) else {
            return;
        };
        let cards = m.view.strings.clone();
        let args = if planned.hot.is_some() && hb.hot.is_some() {
            match closing_args(&m.stdout, &cards, &hb) {
                Some(a) => a,
                None => {
                    self.sitting.closing.file = Some(ClosingFile::NoSpan);
                    return;
                }
            }
        } else {
            Vec::new()
        };
        let sha = |b: &[u8]| -> String {
            Sha256::digest(b)
                .iter()
                .map(|x| format!("{x:02x}"))
                .collect()
        };
        // Each seat no key of the hand-back fills: the record typed in mr-gui.
        let records: Vec<String> = (0..self.keys.len())
            .filter(|j| !self.seat_is_sitting(*j))
            .filter_map(|j| self.keys.get(j).and_then(KeyField::record))
            .collect();
        let i8 = closing::ClosingIn {
            network: planned.network.clone(),
            plan_id: e.plan_id.clone(),
            plan_sha256: sha(&e.bytes),
            handback_sha256: sha(&r.bytes),
            cards,
            records,
            args,
        };
        self.sitting.closing.bytes = closing::write_i8(&i8);
        self.sitting.hot.backup_binding = Some(sha(&self.sitting.closing.bytes));
    }

    /// Publish an accepted mint once its closing and kit records have been prepared.
    pub(super) fn publish_prepared_closing(&mut self) {
        if self.sitting.hot.backup_binding.is_some() && !self.sitting.closing.bytes.is_empty() {
            self.put_closing();
        }
    }

    /// Write I8 atomically (`<path>.tmp`, write, fsync, rename) and keep how it went.
    fn put_closing(&mut self) {
        let Some((path, _)) = self.sit_command().and_then(|c| c.closing) else {
            return;
        };
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = std::path::PathBuf::from(tmp);
        if self.backup_inventory().is_some()
            && let Err(e) = self.write_inventory(&path)
        {
            self.sitting.closing.note =
                Some(refugium_words::create::physical_kit_inventory_unavailable_use_the(&e));
        }
        let made = crate::saveload::file::private(
            std::fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true),
        )
        .open(&tmp)
        .and_then(|mut f| {
            std::io::Write::write_all(&mut f, &self.sitting.closing.bytes)?;
            f.sync_all()
        })
        .and_then(|()| std::fs::rename(&tmp, &path));
        self.sitting.closing.file = Some(match made {
            Ok(()) => ClosingFile::Written,
            Err(err) => {
                let _ = std::fs::remove_file(&tmp);
                ClosingFile::Failed(err.to_string())
            }
        });
    }

    /// Whether the plan has a phone wallet plate (the answer is Yes, its tick is on).
    pub(super) fn phone_plate_counts(&self) -> bool {
        self.phone_effective().is_some() && self.sitting.hot.plate
    }

    /// I1's `hot` block (§W2-12), when the answer is Yes.
    pub(super) fn plan_hot(&self) -> Option<plan::Hot> {
        let (_, parent) = self.phone_effective()?;
        let (holder, role) = self.plan_person(parent)?;
        let mut taken: Vec<char> = self
            .build_seeds()
            .into_iter()
            .filter(|s| *s != parent && self.makes.get(*s).is_some_and(|m| m != Make::Existing))
            .filter_map(|s| self.letters.get(s))
            .collect();
        taken.sort_unstable();
        taken.dedup();
        let parent_form = if self.phone_brought(parent) {
            plan::HotParent::Brought {
                person: holder.clone(),
                role: role.to_owned(),
            }
        } else {
            plan::HotParent::Letter {
                letter: self.letters.get(parent)?,
                words: self.sitting.hot.words,
                floor: None,
            }
        };
        Some(plan::Hot {
            parent: parent_form,
            holder,
            seat: None,
            taken,
            plate: self.sitting.hot.plate,
            paths: phone_paths(crate::restore::session_network()),
        })
    }

    /// The draft's `hot` object (§W2-15): the person and seed as chosen now when the
    /// answer is Yes.
    pub(super) fn hot_value(&self) -> Value {
        use super::draft::seed_value;
        let h = &self.sitting.hot;
        let (holder, parent) = match self.phone_effective() {
            Some((p, s)) => (Some(p), Some(s)),
            None => (h.holder, h.parent),
        };
        let mut value = json!({
            "on": h.on,
            "holder": holder.map_or(Value::Null, |p| json!(p.0)),
            "parent": parent.map_or(Value::Null, seed_value),
            "words": h.words,
            "plate": h.plate,
            "declined": h.declined,
            "closing": match h.closing {
                Some(Closing::Pass) => json!("pass"),
                Some(Closing::Fail) => json!("fail"),
                None => Value::Null,
            },
            "use": if h.watch { json!("watch") } else { Value::Null },
            "account": h.account.map_or(Value::Null, |a| json!(a)),
        });
        if let Some(binding) = &h.backup_binding {
            value["backup_binding"] = json!(binding);
        }
        if let Some(report) = &h.backups {
            value["backups"] = json!(report);
        }
        value
    }

    /// Restore the draft's `hot` object; a draft with none loads the defaults (STOP-P1 (b)).
    /// `None` for a malformed one.
    pub(super) fn load_hot(&mut self, v: Option<&Value>) -> Option<()> {
        use super::draft::read_seed;
        let mut h = Hot::default();
        if let Some(v) = v {
            let o = v.as_object()?;
            h.backup_binding = o
                .get("backup_binding")
                .and_then(Value::as_str)
                .map(str::to_owned);
            h.backups = match o.get("backups") {
                None | Some(Value::Null) => None,
                Some(v) => Some(super::backups::parse_receipt(v.clone())?),
            };
            h.on = o.get("on")?.as_bool()?;
            h.holder = match o.get("holder")? {
                Value::Null => None,
                x => Some(RowId(u32::try_from(x.as_u64()?).ok()?))
                    .filter(|p| self.people.ids().contains(p)),
            };
            h.parent = match o.get("parent")? {
                Value::Null => None,
                x => Some(read_seed(x)?).filter(|s| self.build_seeds().contains(s)),
            };
            h.words = match o.get("words")?.as_u64()? {
                12 => 12,
                24 => 24,
                _ => return None,
            };
            // SH-4 (DS-13): the phone wallet's plate is always made.
            if !o.get("plate")?.as_bool()? {
                return None;
            }
            h.declined = o.get("declined")?.as_bool()?;
            h.closing = match o.get("closing")? {
                Value::Null => None,
                x => match x.as_str()? {
                    "pass" => Some(Closing::Pass),
                    "fail" => Some(Closing::Fail),
                    _ => return None,
                },
            };
            h.watch = match o.get("use")? {
                Value::Null => false,
                x if x.as_str()? == "watch" => true,
                _ => return None,
            };
            h.account = match o.get("account")? {
                Value::Null => None,
                x => match x.as_u64()? {
                    a @ (86 | 84 | 49 | 44) => Some(u16::try_from(a).ok()?),
                    _ => return None,
                },
            };
        }
        self.sitting.hot = h;
        Some(())
    }
}
