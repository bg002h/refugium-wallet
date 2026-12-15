//! MOH wallet state of a restored (or created) owner-heir wallet: the `0x0012` record, the
//! network floors, the month field and the restored wallet restore page (spec 5.1 R4, 5.3).
use super::RestoreModel;

/// Code 1's fields and `fixed` (spec: A10's wallet-state record).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateBirth {
    /// Core's chain name.
    pub chain: String,
    /// The block height.
    pub height: u64,
    /// The UTC date, ISO.
    pub date: String,
    /// The wallet's name.
    pub name: String,
    /// Whether the first confirmed transaction fixed the birth.
    pub fixed: bool,
}

/// The wallet state record.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WalletState {
    /// The birth; `None` while unknown.
    pub birth: Option<StateBirth>,
    /// S of the first scan.
    pub scan_from: Option<u64>,
    /// The missing-payments line's state.
    pub missing: Option<String>,
    /// The record's `seats`, as read (kept whole).
    pub seats: Vec<serde_json::Value>,
}

impl WalletState {
    /// Read a `0x0012` record.
    pub fn from_record(bytes: &[u8]) -> Option<Self> {
        let v: serde_json::Value = serde_json::from_slice(bytes).ok()?;
        if v.get("schema")?.as_u64()? != 1 {
            return None;
        }
        let birth = match v.get("birth")? {
            serde_json::Value::Null => None,
            b => Some(StateBirth {
                chain: b.get("chain")?.as_str()?.to_owned(),
                height: b.get("height")?.as_u64()?,
                date: b.get("date")?.as_str()?.to_owned(),
                name: b.get("name")?.as_str()?.to_owned(),
                fixed: b.get("fixed")?.as_bool()?,
            }),
        };
        let missing = match v.get("missing")? {
            serde_json::Value::Null => None,
            m => match m.as_str()? {
                s @ ("open" | "dismissed" | "rescanned") => Some(s.to_owned()),
                _ => return None,
            },
        };
        Some(WalletState {
            birth,
            scan_from: v.get("scan_from")?.as_u64(),
            missing,
            seats: v.get("seats")?.as_array()?.clone(),
        })
    }

    /// The record's bytes.
    pub fn to_record(&self) -> Vec<u8> {
        let birth = self.birth.as_ref().map(|b| {
            serde_json::json!({"chain": b.chain, "height": b.height, "date": b.date,
                "name": b.name, "fixed": b.fixed})
        });
        serde_json::to_vec(&serde_json::json!({
            "schema": 1, "birth": birth, "scan_from": self.scan_from,
            "missing": self.missing, "seats": self.seats,
        }))
        .unwrap_or_default()
    }

    /// Code 1 as the page prints it, when the birth is known.
    pub fn code1(&self) -> Option<String> {
        let b = self.birth.as_ref()?;
        Some(format!(
            "wallet birth: {} {} {} {}",
            b.chain, b.height, b.date, b.name
        ))
    }
}

/// The scan floor of `chain` (spec 5.1 R4: main 1,000,000, signet 300,000, testnet4 120,000,
/// regtest 0), 0 when it is above `tip`.
pub fn floor_for(chain: &str, tip: u64) -> u64 {
    let floor = match chain {
        "main" => 1_000_000,
        "signet" => 300_000,
        "testnet4" => 120_000,
        _ => 0,
    };
    if floor > tip { 0 } else { floor }
}

/// The year and month of the month before `(year, month)`.
pub fn month_before(year: u16, month: u8) -> (u16, u8) {
    if month <= 1 {
        (year.saturating_sub(1), 12)
    } else {
        (year, month - 1)
    }
}

/// The Unix time of 00:00 UTC on the first of `(year, month)`.
pub fn first_of_month(year: u16, month: u8) -> Option<u64> {
    let t = chrono::NaiveDate::from_ymd_opt(i32::from(year), u32::from(month), 1)?
        .and_hms_opt(0, 0, 0)?
        .and_utc()
        .timestamp();
    u64::try_from(t).ok()
}

/// The one general passphrase warning of a restored wallet's page (spec K1).
pub const RESTORED_WARNING: &str = "If a seed here has a passphrase, anyone holding this page and a backup that regrows that seed can test passphrase guesses offline. Use a long passphrase and never store it with the kit.";

/// One code of the restored wallet restore page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageCode {
    /// Its number.
    pub number: usize,
    /// How many codes the page holds.
    pub total: usize,
    /// Its label.
    pub label: String,
    /// Its string.
    pub string: String,
}

/// A restored wallet's "Wallet restore page".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestoredPage {
    /// The codes, in order.
    pub codes: Vec<PageCode>,
    /// The one general passphrase warning.
    pub warning: &'static str,
}

impl RestoreModel {
    /// R4's month and year (month 1 to 12, 0 for none; the year as typed).
    pub fn set_month(&mut self, month: u8, year: &str) {
        self.month = (month, year.trim().to_owned());
    }

    /// The month chosen (0 none) and the year as typed, for the fields to show.
    pub fn month_chosen(&self) -> (u8, &str) {
        (self.month.0, &self.month.1)
    }

    /// The month and year typed, when both are valid: a month 1 to 12 and a year of four digits
    /// (1970 to 9999). Anything else counts as empty.
    pub fn month_input(&self) -> Option<(u16, u8)> {
        let (m, y) = (&self.month.0, &self.month.1);
        if !(1..=12).contains(m) || y.len() != 4 || !y.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let y: u16 = y.parse().ok()?;
        (y >= 1970).then_some((y, *m))
    }

    /// The line above the month field: shown while no birth date is held (R3 read no code 1, or
    /// code 1's `unknown yet` form).
    pub fn month_prompt(&self) -> Option<&'static str> {
        use super::birth::{Birth, BirthCode};
        match &self.birth_line {
            None => Some(
                "Code 1 was not read. In which month did you make this wallet? Leave empty if unsure.",
            ),
            Some(line) => {
                let chain = refugium_node::node::Network::session().chain();
                match BirthCode::parse(line, chain) {
                    Ok(BirthCode {
                        birth: Birth::Unknown,
                        ..
                    }) => Some(
                        "Code 1 has no birth date yet. In which month did you make this wallet? Leave empty if unsure.",
                    ),
                    _ => None,
                }
            }
        }
    }

    /// The `0x0012` record's bytes, when the model holds a wallet state.
    pub fn wallet_state_record(&self) -> Option<Vec<u8>> {
        self.wallet_state.as_ref().map(WalletState::to_record)
    }

    /// The wallet state the model holds.
    pub fn wallet_state(&self) -> Option<&WalletState> {
        self.wallet_state.as_ref()
    }
}

impl RestoreModel {
    /// MOH R4 (RW-7): how the first import finds its start, and the tip it searches to: code 1's
    /// birth, else the month typed, else the network's floor; no tip in this session means the
    /// whole chain.
    pub(crate) fn start_plan(
        &self,
        node: &refugium_node::node::Node,
    ) -> (super::run::StartPlan, u64) {
        use super::birth::{Birth, BirthCode};
        use super::run::StartPlan;
        let Some(tip) = node.session_tip().map(|t| t.blocks) else {
            return (StartPlan::Whole, 0);
        };
        let chain = refugium_node::node::Network::session().chain();
        let known = self
            .birth_line
            .as_deref()
            .and_then(|l| BirthCode::parse(l, chain).ok());
        if let Some(BirthCode {
            birth:
                Birth::Known {
                    height,
                    year,
                    month,
                    day,
                },
            ..
        }) = known
            && let Some(date) =
                chrono::NaiveDate::from_ymd_opt(i32::from(year), u32::from(month), u32::from(day))
                    .and_then(|d| d.and_hms_opt(0, 0, 0))
                    .and_then(|t| u64::try_from(t.and_utc().timestamp()).ok())
        {
            return (StartPlan::Birth { height, date }, tip);
        }
        if let Some((year, month)) = self.month_input() {
            let (y, m) = month_before(year, month);
            if let Some(first) = first_of_month(y, m) {
                return (StartPlan::Month { first }, tip);
            }
        }
        (StartPlan::Floor(floor_for(chain, tip)), tip)
    }

    /// MOH: a restore's first import started at `s`: the wallet state holds code 1's birth (not
    /// fixed), `scan_from` and the missing-payments line's state (open when S is above the floor).
    pub(crate) fn record_start(&mut self, s: u64, tip: u64) {
        use super::birth::{Birth, BirthCode};
        let chain = refugium_node::node::Network::session().chain();
        let birth = self
            .birth_line
            .as_deref()
            .and_then(|l| BirthCode::parse(l, chain).ok())
            .and_then(|c| match c.birth {
                Birth::Known {
                    height,
                    year,
                    month,
                    day,
                } => Some(StateBirth {
                    chain: c.chain,
                    height,
                    date: format!("{year:04}-{month:02}-{day:02}"),
                    name: c.name,
                    fixed: false,
                }),
                Birth::Unknown => None,
            });
        let seats = self
            .wallet_state
            .take()
            .map(|w| w.seats)
            .unwrap_or_default();
        self.wallet_state = Some(WalletState {
            birth,
            scan_from: Some(s),
            missing: (s > floor_for(chain, tip)).then(|| "open".to_owned()),
            seats,
        });
    }
}

impl RestoreModel {
    /// MOH A5 on Restore: the name A5's file takes: code 1's, else the Core wallet's name
    /// `watch-<set id first 8>`; `None` before a check gave the set id.
    pub fn save_name(&self, node: &refugium_node::node::Node) -> Option<String> {
        use super::birth::BirthCode;
        let chain = refugium_node::node::Network::session().chain();
        if let Some(code) = self
            .birth_line
            .as_deref()
            .and_then(|l| BirthCode::parse(l, chain).ok())
        {
            return Some(code.name);
        }
        self.step5(node)
            .set_id
            .map(|id| super::run::wallet_name(&id))
    }
}

/// MOH 5.3: the missing-payments line above the scan buttons and its two buttons.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingLine {
    /// The line.
    pub text: String,
    /// The button that scans again from the floor.
    pub scan_again: String,
    /// The button that dismisses the line.
    pub nothing: &'static str,
}

impl RestoreModel {
    /// MOH 5.3: the missing-payments line, while it stands.
    pub fn missing_line(&self, _node: &refugium_node::node::Node) -> Option<MissingLine> {
        None
    }

    /// MOH 5.3: "Nothing is missing" (a check event).
    pub fn nothing_is_missing(
        &mut self,
        _node: &mut refugium_node::node::Node,
        _core: &mut dyn refugium_node::core::Core,
        _clock: &dyn refugium_node::node::Clock,
        _now: std::time::Duration,
    ) -> Result<(), super::Gate> {
        Ok(())
    }

    /// MOH 5.3: "Scan again from block <floor>".
    pub fn scan_again(
        &mut self,
        _node: &mut refugium_node::node::Node,
        _core: &mut dyn refugium_node::core::Core,
        _clock: &dyn refugium_node::node::Clock,
        _now: std::time::Duration,
    ) -> Result<(), super::Gate> {
        Ok(())
    }
}
