//! Build my own's spending paths (S4-5): the five types, their defaults, the
//! editor's fields and their refusals, and the path's summary.

use crate::create::RowId;
use crate::dashboard::format::wait_text;
use crate::wizard::texts::fill;

/// Δ, one epoch, in blocks: fixed, with no field (U18).
pub const DELTA_BLOCKS: u32 = 52_560;

/// The last day a date lock may name: 2038-01-19, as days since 1970-01-01.
pub const LAST_DATE_DAYS: i64 = 24_855;

/// The longest "Not before" in blocks after Mint: ten Δ.
pub const NB_MAX_BLOCKS: u64 = 525_600;

/// The picker's title (S4-5).
pub const PICKER_TITLE: &str = refugium_words::create::WHO_CAN_SIGN_THIS_PATH;

/// The picker's hint while a row holds only the Executor role (S4-5).
pub const PICKER_EXECUTOR_HINT: &str = refugium_words::create::A_PERSON_WHO_IS_ONLY_AN;

/// Why "Add this path" is disabled (S4-5).
pub const PICKER_ADD_REASON: &str = refugium_words::create::TICK_WHO_SIGNS_THEN_PICK_A;

/// The editor's note under "People:" (S4-5).
pub const EDITOR_PEOPLE_HINT: &str = refugium_words::create::TO_CHANGE_WHO_SIGNS_REMOVE_THIS;

/// The hint under a Secondary heir's always-ticked Not before (S4-5).
pub const NB_LOCKED_HINT: &str = refugium_words::create::A_SECONDARY_HEIRS_PATH_ALWAYS_HAS;

const WAIT_HINT_DAYS: &str = refugium_words::create::WAIT_HINT_DAYS;
const NB_DATE_HINT: &str = refugium_words::create::NB_DATE_HINT;
const WAIT_BLOCKS_REFUSAL: &str = refugium_words::create::WAIT_BLOCKS_REFUSAL;
const WAIT_DAYS_REFUSAL: &str = refugium_words::create::WAIT_DAYS_REFUSAL;
const NB_BLOCKS_REFUSAL: &str = refugium_words::create::NB_BLOCKS_REFUSAL;
const NB_BLOCKS_REFUSAL_SECONDARY: &str = refugium_words::create::NB_BLOCKS_REFUSAL_SECONDARY;
const NB_DATE_REFUSAL: &str = refugium_words::create::NB_DATE_REFUSAL;
/// The sentence the Blocks after Mint hint adds under 4,800 blocks (§PM-13 A4).
const NB_LOW_BLOCKS_HINT: &str = refugium_words::create::NB_LOW_BLOCKS_HINT;
const NB_DATE_REFUSAL_SECONDARY: &str = refugium_words::create::NB_DATE_REFUSAL_SECONDARY;

/// A path's id (stable while it exists, unique on the card).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PathId(pub u32);

/// The five types of path (S4-5), in the pills' order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PathKind {
    /// An heir, alone, after a wait.
    PrimaryHeir,
    /// An heir, alone, from a set block and after the longest wait.
    SecondaryHeir,
    /// People signing together.
    Multisig,
    /// A multisig whose keys needed fall after a wait.
    Decaying,
    /// The Creator's second key.
    Emergency,
}

impl PathKind {
    /// The pills, in order.
    pub const ALL: [PathKind; 5] = [
        PathKind::PrimaryHeir,
        PathKind::SecondaryHeir,
        PathKind::Multisig,
        PathKind::Decaying,
        PathKind::Emergency,
    ];

    /// The pill's label, also the summary's `<type>`.
    pub fn label(self) -> &'static str {
        match self {
            PathKind::PrimaryHeir => refugium_words::create::PRIMARY_HEIR,
            PathKind::SecondaryHeir => refugium_words::create::SECONDARY_HEIR,
            PathKind::Multisig => refugium_words::create::MULTISIG,
            PathKind::Decaying => refugium_words::create::DECAYING_MULTISIG,
            PathKind::Emergency => refugium_words::create::EMERGENCY_KEY,
        }
    }

    /// The type's info text (S4-5, body role).
    pub fn info(self) -> &'static str {
        match self {
            PathKind::PrimaryHeir => refugium_words::create::A_PRIMARY_HEIR_OFTEN_A_SPOUSE,
            PathKind::SecondaryHeir => refugium_words::create::A_SECONDARY_HEIR_CAN_SPEND_ALONE,
            PathKind::Multisig => refugium_words::create::THESE_PEOPLE_SIGN_TOGETHER_THE_PATH,
            PathKind::Decaying => refugium_words::create::THESE_PEOPLE_SIGN_TOGETHER_AND_ONCE,
            PathKind::Emergency => refugium_words::create::A_SECOND_KEY_OF_YOURS_MADE,
        }
    }
}

/// The unit one path counts all its waits in (S4-5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    /// Blocks.
    Blocks,
    /// Days (BIP 68's 512-second units).
    Days,
}

/// The pill of a "Not before" (S4-5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NbMode {
    /// "Blocks after Mint".
    Blocks,
    /// "Date (UTC)".
    Date,
}

/// A number or date field of the editor, in the editor's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// "Wait before fewer keys are needed" (Decaying multisig only).
    DecayWait,
    /// "Wait after each deposit".
    Wait,
    /// "Not before".
    NotBefore,
}

/// One part of the editor, in order (S4-5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorPart {
    /// "People:" and its hint.
    People,
    /// "Keys needed" (or "at first" and "after the wait").
    Keys,
    /// "Waits counted in".
    Units,
    /// "Wait before fewer keys are needed".
    DecayWait,
    /// "Wait after each deposit".
    Wait,
    /// "Not before".
    NotBefore,
}

/// The majority of `n` people: floor(n / 2) + 1 (S4-5 "Defaults").
pub fn majority(n: usize) -> u32 {
    u32::try_from(n / 2 + 1).unwrap_or(u32::MAX)
}

/// `older(...)` for a wait of `d` days: BIP 68's type flag plus 512-second
/// units, rounded up (S4-5 "What a lock becomes").
pub fn older_for_days(d: u32) -> u32 {
    4_194_304 + (u64::from(d) * 86_400).div_ceil(512) as u32
}

/// `n` with thousands commas.
pub fn commas(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Row titles joined by ", " with " and " before the last.
pub fn join_names(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [init @ .., last] => format!("{} and {}", init.join(", "), last),
    }
}

/// Days since 1970-01-01 of a civil date (proleptic Gregorian).
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The civil date of days since 1970-01-01, `YYYY-MM-DD`.
pub fn date_text(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// `YYYY-MM-DD` as days since 1970-01-01; `None` unless a real date written
/// exactly so.
pub fn parse_date(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    let digits = |r: std::ops::Range<usize>| -> Option<i64> {
        let t = &s[r];
        t.bytes()
            .all(|c| c.is_ascii_digit())
            .then(|| t.parse().ok())
            .flatten()
    };
    let (y, m, d) = (digits(0..4)?, digits(5..7)?, digits(8..10)?);
    if !(1..=12).contains(&m) || d < 1 {
        return None;
    }
    let days = days_from_civil(y, m, d);
    (date_text(days) == s).then_some(days)
}

/// A whole number written as digits only, or with a comma before each group
/// of three digits from the right (`^[0-9]+$` or `^[0-9]{1,3}(,[0-9]{3})+$`).
fn parse_whole(s: &str) -> Option<u64> {
    let mut groups = s.split(',');
    let first = groups.next()?;
    let rest: Vec<&str> = groups.collect();
    let digits = |g: &str| !g.is_empty() && g.bytes().all(|c| c.is_ascii_digit());
    let ok = if rest.is_empty() {
        digits(first)
    } else {
        digits(first) && first.len() <= 3 && rest.iter().all(|g| g.len() == 3 && digits(g))
    };
    if !ok {
        return None;
    }
    let t: String = s.chars().filter(|c| *c != ',').collect();
    Some(t.parse().unwrap_or(u64::MAX))
}

/// One spending path.
#[derive(Clone, Debug)]
pub struct Path {
    pub(crate) id: PathId,
    pub(crate) kind: PathKind,
    /// The people, in step 2's row order.
    pub(crate) people: Vec<RowId>,
    pub(crate) keys: u32,
    pub(crate) keys_after: u32,
    pub(crate) unit: Unit,
    pub(crate) decay: String,
    pub(crate) wait_on: bool,
    pub(crate) wait: String,
    pub(crate) nb_on: bool,
    pub(crate) nb_mode: NbMode,
    pub(crate) nb: String,
    // Reconstructed from the immutable catalog policy when reading a draft.
    pub(in crate::create) catalog_deadline: bool,
}

impl Path {
    /// A path with its type's defaults (S4-5 "Defaults"); `wait` overrides a
    /// Multisig's wait (M3's 13,140).
    pub fn new(id: PathId, kind: PathKind, people: Vec<RowId>, wait: Option<u32>) -> Path {
        let n = people.len();
        let mut p = Path {
            id,
            kind,
            people,
            keys: 1,
            keys_after: 1,
            unit: Unit::Blocks,
            decay: String::new(),
            wait_on: false,
            wait: String::new(),
            nb_on: false,
            nb_mode: NbMode::Blocks,
            nb: String::new(),
            catalog_deadline: false,
        };
        match kind {
            PathKind::PrimaryHeir => {
                p.wait_on = true;
                p.wait = "26280".to_owned();
            }
            PathKind::SecondaryHeir => {
                p.wait_on = true;
                p.wait = "65535".to_owned();
                p.nb_on = true;
                p.nb = "105120".to_owned();
            }
            PathKind::Multisig => {
                p.keys = majority(n);
                if let Some(w) = wait {
                    p.wait_on = true;
                    p.wait = w.to_string();
                }
            }
            PathKind::Decaying => {
                p.keys = majority(n);
                p.decay = DELTA_BLOCKS.to_string();
            }
            PathKind::Emergency => {
                p.wait_on = true;
                p.wait = "61215".to_owned();
            }
        }
        p
    }

    /// Set the precise catalog threshold and heir lock on an immutable named path.
    pub(in crate::create) fn set_catalog_terms(&mut self, name: &str, keys: Option<u32>) {
        if let Some(keys) = keys {
            self.set_keys(keys);
        }
        if matches!(self.kind, PathKind::PrimaryHeir | PathKind::SecondaryHeir) {
            let relative = name.starts_with("3of5-2heirs") && self.kind == PathKind::PrimaryHeir;
            self.catalog_deadline = !relative;
            self.wait_on = relative;
            self.wait = if relative {
                super::super::seats::HEIR1_WAIT.to_string()
            } else {
                String::new()
            };
            self.nb_on = !relative;
            self.nb = if relative {
                String::new()
            } else {
                super::super::seats::DEADLINE.to_string()
            };
        }
    }

    pub(crate) fn catalog_field(&self) -> (&'static str, u32) {
        if self.catalog_deadline {
            (
                refugium_words::create::EARLIEST_SPENDING_BLOCK_AT_ORIGIN,
                self.nb.parse().unwrap_or_default(),
            )
        } else if self.kind == PathKind::Multisig && self.people.len() > 1 {
            (refugium_words::create::REQUIRED_SIGNATURES, self.keys)
        } else {
            (
                refugium_words::create::WAIT_AFTER_EACH_DEPOSIT_BLOCKS,
                self.wait.parse().unwrap_or_default(),
            )
        }
    }

    pub(crate) fn apply_catalog_value(&mut self, value: u32) -> Result<(), &'static str> {
        if self.catalog_deadline {
            if !(1..500_000_000).contains(&value) {
                return Err(refugium_words::create::ENTER_AN_ABSOLUTE_BLOCK_HEIGHT_FROM);
            }
            self.nb = value.to_string();
        } else if self.kind == PathKind::Multisig && self.people.len() > 1 {
            if value == 0 || value as usize > self.people.len() {
                return Err(refugium_words::create::CHOOSE_A_THRESHOLD_BETWEEN_ONE_AND);
            }
            self.keys = value;
        } else {
            if value > 65_535 || (value == 0 && self.kind != PathKind::Multisig) {
                return Err(refugium_words::create::ENTER_A_DEPOSIT_WAIT_OF_1);
            }
            self.wait_on = value != 0;
            self.wait = if self.wait_on {
                value.to_string()
            } else {
                String::new()
            };
        }
        Ok(())
    }

    /// The first stepper's range, when the editor has one.
    pub fn keys_range(&self) -> Option<(u32, u32)> {
        let n = u32::try_from(self.people.len()).unwrap_or(u32::MAX);
        match self.kind {
            PathKind::Multisig if n >= 2 => Some((1, n)),
            PathKind::Decaying => Some((2, n.max(2))),
            _ => None,
        }
    }

    /// The second stepper's range (Decaying multisig only).
    pub fn keys_after_range(&self) -> Option<(u32, u32)> {
        (self.kind == PathKind::Decaying).then(|| (1, self.keys.saturating_sub(1).max(1)))
    }

    /// Set the first stepper; a value outside its range changes nothing.
    pub fn set_keys(&mut self, k: u32) -> bool {
        let Some((lo, hi)) = self.keys_range() else {
            return false;
        };
        if k < lo || k > hi || k == self.keys {
            return false;
        }
        self.keys = k;
        if self.kind == PathKind::Decaying && self.keys_after > k - 1 {
            self.keys_after = k - 1;
        }
        true
    }

    /// Set the second stepper.
    pub fn set_keys_after(&mut self, k: u32) -> bool {
        let Some((lo, hi)) = self.keys_after_range() else {
            return false;
        };
        if k < lo || k > hi || k == self.keys_after {
            return false;
        }
        self.keys_after = k;
        true
    }

    /// Switch the unit of every wait: the wait fields are emptied.
    pub fn set_unit(&mut self, u: Unit) -> bool {
        if self.unit == u {
            return false;
        }
        self.unit = u;
        self.decay.clear();
        self.wait.clear();
        true
    }

    /// Tick or untick the wait box; a Secondary heir's Not before cannot be
    /// unticked.
    pub fn set_wait_on(&mut self, on: bool) -> bool {
        if self.wait_on == on {
            return false;
        }
        self.wait_on = on;
        true
    }

    /// Whether the Not before box is drawn ticked and disabled.
    pub fn nb_locked(&self) -> bool {
        self.kind == PathKind::SecondaryHeir
    }

    /// Tick or untick Not before; unticking does nothing on a Secondary heir.
    pub fn set_nb_on(&mut self, on: bool) -> bool {
        if self.nb_on == on || (self.nb_locked() && !on) {
            return false;
        }
        self.nb_on = on;
        true
    }

    /// Choose Not before's pill; the field is emptied.
    pub fn set_nb_mode(&mut self, m: NbMode) -> bool {
        if self.nb_mode == m {
            return false;
        }
        self.nb_mode = m;
        self.nb.clear();
        true
    }

    /// A field's text as typed.
    pub fn field_text(&self, f: Field) -> &str {
        match f {
            Field::DecayWait => &self.decay,
            Field::Wait => &self.wait,
            Field::NotBefore => &self.nb,
        }
    }

    /// Type into a field; whether it changed.
    pub fn set_field(&mut self, f: Field, text: &str) -> bool {
        let slot = match f {
            Field::DecayWait => &mut self.decay,
            Field::Wait => &mut self.wait,
            Field::NotBefore => &mut self.nb,
        };
        if slot == text {
            return false;
        }
        *slot = text.to_owned();
        true
    }

    /// Whether the editor shows the field.
    pub fn shows(&self, f: Field) -> bool {
        match f {
            Field::DecayWait => self.kind == PathKind::Decaying,
            Field::Wait => self.wait_on,
            Field::NotBefore => self.nb_on,
        }
    }

    /// The editor's parts, in order, for this path.
    pub fn parts(&self) -> Vec<EditorPart> {
        let mut v = vec![EditorPart::People];
        if self.keys_range().is_some() {
            v.push(EditorPart::Keys);
        }
        v.push(EditorPart::Units);
        if self.kind == PathKind::Decaying {
            v.push(EditorPart::DecayWait);
        }
        v.push(EditorPart::Wait);
        v.push(EditorPart::NotBefore);
        v
    }

    fn wait_refusal(&self, text: &str) -> Option<String> {
        let (max, msg) = match self.unit {
            Unit::Blocks => (65_535, WAIT_BLOCKS_REFUSAL),
            Unit::Days => (388, WAIT_DAYS_REFUSAL),
        };
        match parse_whole(text) {
            Some(v) if (1..=max).contains(&v) => None,
            _ => Some(msg.to_owned()),
        }
    }

    /// A shown field's refusal, in amber; `now` is this computer's clock.
    pub fn field_refusal(&self, f: Field, now: u64) -> Option<String> {
        if !self.shows(f) {
            return None;
        }
        match f {
            Field::DecayWait => self.wait_refusal(&self.decay),
            Field::Wait => self.wait_refusal(&self.wait),
            Field::NotBefore => self.nb_refusal(now),
        }
    }

    fn nb_refusal(&self, now: u64) -> Option<String> {
        if self.catalog_deadline {
            return None;
        }
        let secondary = self.kind == PathKind::SecondaryHeir;
        let today = i64::try_from(now / 86_400).unwrap_or(i64::MAX);
        match self.nb_mode {
            NbMode::Blocks => {
                let lo = if secondary { 65_535 } else { 1 };
                match parse_whole(&self.nb) {
                    Some(v) if (lo..=NB_MAX_BLOCKS).contains(&v) => None,
                    _ if secondary => Some(NB_BLOCKS_REFUSAL_SECONDARY.to_owned()),
                    _ => Some(NB_BLOCKS_REFUSAL.to_owned()),
                }
            }
            NbMode::Date => {
                let lo = if secondary { today + 457 } else { today + 1 };
                match parse_date(&self.nb) {
                    Some(d) if (lo..=LAST_DATE_DAYS).contains(&d) => None,
                    _ if secondary => Some(fill(
                        NB_DATE_REFUSAL_SECONDARY,
                        &[("<today + 457 days>", &date_text(today + 457))],
                    )),
                    _ => Some(NB_DATE_REFUSAL.to_owned()),
                }
            }
        }
    }

    /// A shown field's hint, when it is not refused.
    pub fn field_hint(&self, f: Field, now: u64) -> Option<String> {
        if !self.shows(f) || self.field_refusal(f, now).is_some() {
            return None;
        }
        Some(match f {
            Field::DecayWait | Field::Wait => match self.unit {
                Unit::Blocks => {
                    let b = parse_whole(self.field_text(f)).unwrap_or(0);
                    refugium_words::create::about_after_each_deposit_or_refresh(wait_text(
                        u32::try_from(b).unwrap_or(u32::MAX),
                    ))
                }
                Unit::Days => WAIT_HINT_DAYS.to_owned(),
            },
            Field::NotBefore => match self.nb_mode {
                NbMode::Blocks => {
                    let o = parse_whole(&self.nb).unwrap_or(0);
                    let about = refugium_words::create::about_after_mint(wait_text(
                        u32::try_from(o).unwrap_or(u32::MAX),
                    ));
                    if o < 4_800 {
                        format!("{about} {NB_LOW_BLOCKS_HINT}")
                    } else {
                        about
                    }
                }
                NbMode::Date => NB_DATE_HINT.to_owned(),
            },
        })
    }

    /// A wait field's number in the path's unit.
    pub fn wait_raw(&self, f: Field, now: u64) -> Option<u32> {
        self.wait_value(f, now)
    }

    fn wait_value(&self, f: Field, now: u64) -> Option<u32> {
        if !self.shows(f) || self.field_refusal(f, now).is_some() {
            return None;
        }
        parse_whole(self.field_text(f)).and_then(|v| u32::try_from(v).ok())
    }

    /// A wait field as the `older(...)` value it becomes (S4-5 "What a lock
    /// becomes"); `None` when the field is not shown or is refused.
    pub fn older_value(&self, f: Field, now: u64) -> Option<u32> {
        let v = self.wait_value(f, now)?;
        Some(match self.unit {
            Unit::Blocks => v,
            Unit::Days => older_for_days(v),
        })
    }

    /// A wait field in seconds (a block is 660 s, d days is 512 x
    /// ceil(d x 86400 / 512) s).
    pub fn wait_seconds(&self, f: Field, now: u64) -> Option<u64> {
        let v = u64::from(self.wait_value(f, now)?);
        Some(match self.unit {
            Unit::Blocks => v * 660,
            Unit::Days => (v * 86_400).div_ceil(512) * 512,
        })
    }

    /// The Not before as an `after(...)` value at a Mint whose tip is at
    /// `height`; `None` when it is off or refused.
    pub fn after_value(&self, height: u64, now: u64) -> Option<u64> {
        if self.catalog_deadline {
            return self.nb.parse().ok();
        }
        if !self.nb_on || self.nb_refusal(now).is_some() {
            return None;
        }
        match self.nb_mode {
            NbMode::Blocks => Some(height + parse_whole(&self.nb)?),
            NbMode::Date => Some(u64::try_from(parse_date(&self.nb)? * 86_400).ok()?),
        }
    }

    /// The Not before's mode when it counts (on and not refused).
    pub fn nb_counts(&self, now: u64) -> Option<NbMode> {
        (self.nb_on && self.nb_refusal(now).is_none()).then_some(self.nb_mode)
    }

    /// The people of the path, in step 2's row order.
    pub fn people(&self) -> &[RowId] {
        &self.people
    }

    /// Whether the path counts its waits in days.
    pub fn wait_unit_is_days(&self) -> bool {
        self.unit == Unit::Days
    }

    /// The path's type.
    pub fn kind(&self) -> PathKind {
        self.kind
    }

    /// Keys needed (at first).
    pub fn keys(&self) -> u32 {
        self.keys
    }

    /// Keys needed after the decay wait.
    pub fn keys_after(&self) -> u32 {
        self.keys_after
    }

    /// The path's wait (S4-5) in seconds and as step 3 prints it ("<wait> after each
    /// deposit" minus its tail); `None` when the path has no wait.
    pub fn wait_phrase_of(&self, now: u64) -> Option<(u64, String)> {
        let v = self.wait_value(Field::Wait, now)?;
        Some((self.wait_seconds(Field::Wait, now)?, self.wait_phrase(v)))
    }

    fn wait_phrase(&self, v: u32) -> String {
        match self.unit {
            // The library's own form already names the blocks (SP-23).
            Unit::Blocks => wait_text(v),
            Unit::Days => format!("{v} {}", if v == 1 { "day" } else { "days" }),
        }
    }

    /// The Not before as step 3 prints it ("52,560 blocks after Mint", "<date> (UTC)"); `None`
    /// when it is off or refused.
    pub fn nb_phrase_of(&self, now: u64) -> Option<String> {
        self.nb_phrase(now)
    }

    fn nb_phrase(&self, now: u64) -> Option<String> {
        if self.catalog_deadline {
            return Some(refugium_words::create::block_at_origin(commas(
                self.nb.parse().ok()?,
            )));
        }
        if !self.nb_on || self.nb_refusal(now).is_some() {
            return None;
        }
        Some(match self.nb_mode {
            NbMode::Blocks => {
                let o = parse_whole(&self.nb).unwrap_or(0);
                refugium_words::create::after_mint_2(
                    commas(o),
                    if o == 1 { "block" } else { "blocks" },
                )
            }
            NbMode::Date => format!("{} (UTC)", self.nb),
        })
    }

    /// In row order, one entry per person and the number of keys they hold.
    pub fn holders(&self) -> Vec<(RowId, u32)> {
        self.people
            .chunk_by(|a, b| a == b)
            .map(|ids| (ids[0], ids.len() as u32))
            .collect()
    }

    /// How many keys this person holds on this path.
    pub fn keys_of(&self, id: RowId) -> u32 {
        self.people.iter().filter(|&&p| p == id).count() as u32
    }

    pub(in crate::create) fn person_count(title: String, n: u32) -> String {
        if n == 1 {
            refugium_words::create::person_one_key(title)
        } else {
            refugium_words::create::person_keys(title, n)
        }
    }

    pub(in crate::create) fn holder_titles(&self, title: &dyn Fn(RowId) -> String) -> Vec<String> {
        let holders = self.holders();
        let numbered = holders.len() != self.people.len();
        holders
            .into_iter()
            .map(|(id, n)| {
                if numbered {
                    Self::person_count(title(id), n)
                } else {
                    title(id)
                }
            })
            .collect()
    }

    pub(in crate::create) fn holders_phrase(&self, title: &dyn Fn(RowId) -> String) -> String {
        let names = self.holder_titles(title);
        if names.len() == self.people.len() {
            join_names(&names)
        } else if names.len() == 1 {
            refugium_words::create::one_persons_keys(title(self.people[0]), self.people.len())
        } else {
            refugium_words::create::keys_held_by(self.people.len(), join_names(&names))
        }
    }

    /// The row text after "Spending path <j>: " (S4-5 "The path's summary").
    /// A field that is empty or refused counts as absent.
    pub fn summary(&self, title: &dyn Fn(RowId) -> String, now: u64) -> String {
        let names: Vec<String> = self.people.iter().map(|p| title(*p)).collect();
        let when = self.first_when(now);
        let label = self.kind.label();
        if self.kind == PathKind::Decaying {
            let w0 = self.wait_value(Field::Wait, now);
            let d = self.wait_value(Field::DecayWait, now);
            let tail = match d {
                Some(d) => {
                    let w1 = w0.map_or(d, |a| a.max(d));
                    refugium_words::create::once_a_coin_has_waited(self.wait_phrase(w1))
                }
                None => refugium_words::create::AFTER_THE_WAIT.to_owned(),
            };
            return refugium_words::create::of_then_of_them(
                self.keys,
                self.holders_phrase(title),
                self.keys_after,
                label,
                &when,
                &tail,
            );
        }
        let who = match (self.kind, names.as_slice()) {
            (PathKind::Emergency, [one]) => refugium_words::create::s_emergency_key_alone(one),
            (_, [one]) => format!("{one} alone"),
            _ if self.holders().len() < names.len() => {
                format!("{} of {}", self.keys, self.holders_phrase(title))
            }
            _ if self.keys as usize >= names.len() => format!("{} together", join_names(&names)),
            _ => format!("{} of {}", self.keys, join_names(&names)),
        };
        format!("{label}: {who}, {when}")
    }
}

/// The open person picker (S4-5).
#[derive(Clone, Debug, Default)]
pub struct Picker {
    /// The refuge it adds to.
    pub(crate) refuge: Option<super::RefugeId>,
    /// Who is ticked, in step 2's row order.
    pub(crate) ticked: Vec<(RowId, u32)>,
    /// The chosen pill.
    pub(crate) chosen: Option<PathKind>,
    /// The offer that opened it (M2 or M3): Cancel removes its refuge.
    pub(crate) offer: Option<super::Offer>,
}

impl Path {
    pub(in crate::create) fn first_when(&self, now: u64) -> String {
        let wait = self
            .wait_value(Field::Wait, now)
            .map(|v| refugium_words::create::after_each_deposit_4(self.wait_phrase(v)));
        let nb = self.nb_phrase(now).map(|nb| format!("from {nb}"));
        match (nb, wait) {
            (None, None) => "any time".to_owned(),
            (None, Some(w)) => w,
            (Some(n), None) => n,
            (Some(n), Some(w)) => refugium_words::create::and_2(&n, &w),
        }
    }
}
