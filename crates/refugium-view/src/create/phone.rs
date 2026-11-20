//! W2 phase B (design/SPEC_w2_mr_gui_sitting.md §W2-12): the phone wallet question of
//! step 4, the `hot` block of the plan (I1) and the draft's `hot` object.

use mr_codec::sitting::{handback, plan};
use serde_json::{Value, json};

use super::menu::seeds::{Make, SeedId, SeedKind};
use super::{
    CreateModel, Entry, RowId, W2_H_01, W2_H_05, w2_h_02, w2_h_03, w2_h_06, w2_h_07, w2_h_08,
};

/// The two radios of W2-H-01.
pub const PHONE_NO: &str = "No";
/// The two radios of W2-H-01.
pub const PHONE_YES: &str = "Yes";
/// The "Whose" select's label (§W2-12).
pub const PHONE_WHOSE: &str = "Whose";
/// The "From which seed" select's label (§W2-12).
pub const PHONE_FROM: &str = "From which seed";
/// The "Words" select's label (§W2-12).
pub const PHONE_WORDS: &str = "Words";
/// The plate tick's label (§W2-12).
pub const PHONE_PLATE: &str = "A plate for it";
/// The one action of W2-H-03 and W2-H-07 (§W2-12, STOP-9).
pub const HOT_DECLINE: &str = "Make the card without a phone wallet";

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

/// What steps 5 and 6 show of the closing check (§W2-12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosingView {
    /// W2-C-01 and W2-C-02, -07 or -08, or W2-C-05, or W2-C-06; then a refusal of the
    /// last read.
    pub lines: Vec<String>,
    /// The actions offered.
    pub actions: Vec<&'static str>,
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
    /// The plate tick.
    pub plate: bool,
    /// W2-H-06; empty with the answer No.
    pub plate_hint: String,
    /// W2-H-02, or W2-H-08 for a brought parent; empty with the answer No.
    pub hint: String,
}

impl CreateModel {
    /// The seeds a phone wallet can be made from (§W2-12 "Whose", "From which seed"): a
    /// sitting seed of the Creator, the emergency key or a Co-signer, never an Heir's.
    fn phone_seeds(&self) -> Vec<SeedId> {
        if self.entry != Entry::BuildMyOwn {
            return Vec::new();
        }
        self.build_seeds()
            .into_iter()
            .filter(|s| s.kind != SeedKind::Heir)
            .filter(|s| self.makes.get(*s).is_some_and(Make::is_sitting))
            .collect()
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
                    None => w2_h_08(&self.people.title(holder), &title),
                },
                w2_h_06(&title, letter),
            )
        };
        Some(PhoneSection {
            question: W2_H_01,
            on,
            whose,
            parents,
            words,
            plate: h.plate,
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

    /// Tick or untick the phone wallet's plate; whether it changed.
    pub fn set_phone_plate(&mut self, on: bool) -> bool {
        if on == self.sitting.hot.plate {
            return false;
        }
        self.sitting.hot.plate = on;
        self.changed(false);
        true
    }

    /// The notice of a hand-back with no `hot` block for a plan with one (§W2-12).
    pub fn phone_notice(&self) -> Option<HotNotice> {
        let e = self.sitting.exported.as_ref()?;
        let planned = plan::parse(&e.bytes).ok()?.hot?;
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
                    .find(|k| k.person == person && k.role == role)
                    .map_or('?', |k| k.letter);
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
        Some(super::run::HotRequest {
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

    /// The closing check on steps 5 and 6; `None` before a card is minted.
    pub fn closing_view(&self) -> Option<ClosingView> {
        None
    }

    /// Read the closing result at the closing-out path (§W2-12).
    pub fn read_closing_result(&mut self) -> ClosingRead {
        ClosingRead::Refused(String::new())
    }

    /// Write the closing file again at the same path; whether it was written.
    pub fn write_closing_again(&mut self) -> bool {
        false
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
            paths: ["m/86h/1h/0h", "m/84h/1h/0h", "m/49h/1h/0h", "m/44h/1h/0h"]
                .map(str::to_owned)
                .to_vec(),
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
        json!({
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
        })
    }

    /// Restore the draft's `hot` object; a draft with none loads the defaults (STOP-P1 (b)).
    /// `None` for a malformed one.
    pub(super) fn load_hot(&mut self, v: Option<&Value>) -> Option<()> {
        use super::draft::read_seed;
        let mut h = Hot::default();
        if let Some(v) = v {
            let o = v.as_object()?;
            h.on = o.get("on")?.as_bool()?;
            h.holder = match o.get("holder")? {
                Value::Null => None,
                x => Some(RowId(u32::try_from(x.as_u64()?).ok()?)).filter(|p| self.people.ids().contains(p)),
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
            h.plate = o.get("plate")?.as_bool()?;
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
