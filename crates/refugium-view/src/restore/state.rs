//! MOH wallet state of a restored (or created) owner-heir wallet: the `0x0012` record, the
//! network floors, the month field and the restored wallet restore page (spec 5.1 R4, 5.3).
use super::RestoreModel;

/// Every member that a writer of a seat entry has written (`device.rs`). A new member goes in
/// here with its writer.
const SEAT_MEMBERS: [&str; 6] = [
    "letter",
    "fp",
    "fp_at",
    "registered_at",
    "address_at",
    "epoch",
];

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
        let seats = v.get("seats")?.as_array()?.clone();
        // A seat entry is kept whole, so the comparison below cannot see a member of a later
        // release in it.
        let mut members = seats.iter().filter_map(|s| s.as_object()).flatten();
        if members.any(|(k, _)| !SEAT_MEMBERS.contains(&k.as_str())) {
            return None;
        }
        let state = WalletState {
            birth,
            scan_from: v.get("scan_from")?.as_u64(),
            missing,
            seats,
        };
        // What the next save would drop is a form this release does not know.
        serde_json::from_slice(&state.to_record())
            .is_ok_and(|w| crate::saveload::format::holds_all(&w, &v))
            .then_some(state)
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

    /// Code 1 as the page prints it, when the birth is known and its name holds a letter.
    pub fn code1(&self) -> Option<String> {
        let b = self.birth.as_ref()?;
        let name = code1_name(&b.name)?;
        Some(format!(
            "wallet birth: {} {} {} {name}",
            b.chain, b.height, b.date
        ))
    }
}

/// A record's wallet name as code 1 and the page's title hold it: one line, no space at either
/// end; `None` when nothing is left. An older record can hold the name as it was typed.
pub(crate) fn code1_name(name: &str) -> Option<String> {
    let line = name.replace(char::is_control, " ");
    let name = line.trim();
    (!name.is_empty()).then(|| name.to_owned())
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

/// Whether code 1 `a` was born before code 1 `b`, by its date or by its block. `false` where either
/// has no birth.
pub(crate) fn born_before(a: &str, b: &str) -> bool {
    use super::birth::{Birth, BirthCode};
    let chain = refugium_node::node::Network::session().chain();
    let born = |line: &str| match BirthCode::parse(line, chain).ok()?.birth {
        Birth::Known {
            height,
            year,
            month,
            day,
        } => Some((height, (year, month, day))),
        Birth::Unknown => None,
    };
    match (born(a), born(b)) {
        (Some(a), Some(b)) => a.0 < b.0 || a.1 < b.1,
        _ => false,
    }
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
pub const RESTORED_WARNING: &str = refugium_words::restore::IF_A_SEED_HERE_HAS_A;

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

    /// Whether the month typed begins more than a day after `now` (Unix seconds): the holder's own
    /// calendar can be 14 hours ahead of UTC, and the median time runs behind the clock. The scan
    /// starts a month before the one typed, so a day costs nothing.
    fn month_after(&self, now: u64) -> bool {
        self.month_input()
            .and_then(|(y, m)| first_of_month(y, m))
            .is_some_and(|first| first > now.saturating_add(86_400))
    }

    /// The refusal of a month that has not come yet, while the month is asked: by the node's
    /// median time when a node is Synced, else by this computer's `clock` (Unix seconds).
    pub fn month_refusal(
        &self,
        node: &refugium_node::node::Node,
        clock: u64,
    ) -> Option<&'static str> {
        use refugium_node::node::NodeState;
        self.month_prompt()?;
        let now = match node.session_tip() {
            Some(t) if node.state() == &NodeState::Synced => t.mediantime,
            _ => clock,
        };
        self.month_after(now)
            .then_some(refugium_words::restore::THAT_MONTH_HAS_NOT_COME_YET)
    }

    /// The line above the month field: shown while no birth date is held (R3 read no code 1, or
    /// code 1's `unknown yet` form).
    pub fn month_prompt(&self) -> Option<&'static str> {
        use super::birth::{Birth, BirthCode};
        match &self.birth_line {
            None => Some(refugium_words::restore::CODE_1_WAS_NOT_READ_IN),
            Some(line) => {
                let chain = refugium_node::node::Network::session().chain();
                match BirthCode::parse(line, chain) {
                    Ok(BirthCode {
                        birth: Birth::Unknown,
                        ..
                    }) => Some(refugium_words::restore::CODE_1_HAS_NO_BIRTH_DATE),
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
        let Some((tip, now)) = node.session_tip().map(|t| (t.blocks, t.mediantime)) else {
            return (StartPlan::Whole, 0);
        };
        let chain = refugium_node::node::Network::session().chain();
        let known = self
            .earlier_birth_line
            .as_deref()
            .or(self.birth_line.as_deref())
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
                    .map(|t| t.and_utc().timestamp().max(0) as u64)
        {
            return (StartPlan::Birth { height, date }, tip);
        }
        // A month that has not come would start the scan after the payments: as if none was typed.
        if let Some((year, month)) = self.month_input().filter(|_| !self.month_after(now)) {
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
    /// The name a new save file is offered: code 1's, else "refugium"; never one with a set id in
    /// it, since the name of a file is not encrypted (SPEC_no_trace 4.7).
    pub fn file_name(&self) -> String {
        use super::birth::BirthCode;
        let chain = refugium_node::node::Network::session().chain();
        let code = (self.birth_line.as_deref()).and_then(|l| BirthCode::parse(l, chain).ok());
        (code.map(|code| code.name))
            .filter(|name| !name.starts_with("watch-"))
            .unwrap_or_else(|| "refugium".to_owned())
    }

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
    /// The scan floor shown and used by "Scan again": this network's, or its nominal one while
    /// the session has no tip.
    fn scan_floor(&self, node: &refugium_node::node::Node) -> u64 {
        let chain = refugium_node::node::Network::session().chain();
        floor_for(chain, node.session_tip().map_or(u64::MAX, |t| t.blocks))
    }

    /// MOH 5.3: the missing-payments line, while it stands.
    pub fn missing_line(&self, node: &refugium_node::node::Node) -> Option<MissingLine> {
        if self.wallet_state.as_ref()?.missing.as_deref() != Some("open") {
            return None;
        }
        let floor = crate::create::approve::group_digits(self.scan_floor(node));
        Some(MissingLine {
            text: refugium_words::restore::does_a_payment_seem_to_be(&floor),
            scan_again: refugium_words::restore::scan_again_from_block(&floor),
            nothing: refugium_words::restore::NOTHING_IS_MISSING,
        })
    }

    /// What a run needs of the held birth. `catch_up`: this run may be the opening's one
    /// catch-up (taken once per opening).
    pub(crate) fn observe_plan(
        &mut self,
        node: &refugium_node::node::Node,
        catch_up: bool,
    ) -> super::run::ObservePlan {
        let held = self
            .wallet_state
            .as_ref()
            .and_then(|w| w.birth.as_ref())
            .map(|b| (b.height, b.fixed))
            .or_else(|| {
                // Code 1 as read at R3 is the held birth until Watch's first run records it.
                use super::birth::{Birth, BirthCode};
                let chain = refugium_node::node::Network::session().chain();
                let code = BirthCode::parse(self.birth_line.as_deref()?, chain).ok()?;
                match code.birth {
                    Birth::Known { height, .. } => Some((height, false)),
                    Birth::Unknown => None,
                }
            });
        let catch_up = catch_up && !self.catch_up_done && held.is_some();
        self.catch_up_done = true;
        let floor = node.session_tip().map_or(0, |t| {
            floor_for(refugium_node::node::Network::session().chain(), t.blocks)
        });
        let scanned_from = self.wallet_state.as_ref().and_then(|w| {
            if w.missing.as_deref() == Some("rescanned") {
                Some(floor)
            } else {
                w.scan_from
            }
        });
        super::run::ObservePlan {
            held,
            floor,
            catch_up,
            rescan_from: None,
            only: false,
            start: self
                .wallet_state
                .as_ref()
                .and_then(|w| w.scan_from.or(w.birth.as_ref().map(|b| b.height))),
            scanned_from,
            birth_read: self.earlier_birth_line.is_some()
                || self.birth_line != self.state_birth_line,
            tip: node.session_tip().map_or(0, |t| t.blocks),
        }
    }

    /// MOH 5.3: the observation's birth into the wallet state.
    pub(crate) fn apply_observed(
        &mut self,
        node: &refugium_node::node::Node,
        observed: Option<super::run::Observed>,
    ) {
        let Some(o) = observed else { return };
        let chain = refugium_node::node::Network::session().chain().to_owned();
        let name = self
            .wallet_state
            .as_ref()
            .and_then(|w| w.birth.as_ref())
            .map(|b| b.name.clone())
            .or_else(|| self.save_name(node))
            .unwrap_or_default();
        let w = self.wallet_state.get_or_insert_with(WalletState::default);
        w.birth = Some(StateBirth {
            chain,
            height: o.height,
            date: o.date,
            name,
            fixed: o.fixed,
        });
    }

    /// MOH 5.3: a completed "Scan again" removes the line.
    pub(crate) fn mark_rescanned(&mut self) {
        if let Some(w) = self.wallet_state.as_mut()
            && w.missing.is_some()
        {
            w.missing = Some("rescanned".to_owned());
        }
    }

    /// MOH 5.3: "Nothing is missing" (a check event): the line goes; with a node, the birth
    /// is observed.
    pub fn nothing_is_missing(
        &mut self,
        node: &mut refugium_node::node::Node,
        core: &mut dyn refugium_node::core::Core,
        clock: &dyn refugium_node::node::Clock,
        _now: std::time::Duration,
    ) -> Result<(), super::Gate> {
        let Some(w) = self.wallet_state.as_mut() else {
            return Ok(());
        };
        w.missing = Some("dismissed".to_owned());
        let Some(set_id) = self.step5(node).set_id else {
            return Ok(());
        };
        let Ok(ticket) = node.begin_job(refugium_node::job::JobKind::Run) else {
            return Ok(());
        };
        let mut observe = self.observe_plan(node, false);
        observe.only = true;
        let call = self.check_call(ticket, super::run::wallet_name(&set_id), observe);
        let done = super::run::run_watch(call, core, clock, &mut |_| {});
        let observed = done.observed.clone();
        let _ = done.finish(node);
        self.apply_observed(node, observed);
        Ok(())
    }

    /// MOH 5.3: "Scan again from block <floor>": a run that rescans the wallet from the floor.
    pub fn begin_scan_again_from_floor(
        &mut self,
        node: &mut refugium_node::node::Node,
    ) -> Result<super::run::RunCall, super::Gate> {
        let from = self.scan_floor(node);
        let mut call = self.begin_scan_again(node)?;
        call.observe.rescan_from = Some(from);
        Ok(call)
    }

    /// MOH 5.3: "Nothing is missing" as a run: the line goes at the press; the run only observes
    /// the birth.
    pub fn begin_nothing_is_missing(
        &mut self,
        node: &mut refugium_node::node::Node,
    ) -> Result<super::run::RunCall, super::Gate> {
        let no = super::Gate {
            enabled: false,
            reason: None,
        };
        let w = self.wallet_state.as_mut().ok_or_else(|| no.clone())?;
        w.missing = Some("dismissed".to_owned());
        let set_id = self.step5(node).set_id.ok_or_else(|| no.clone())?;
        let ticket = node
            .begin_job(refugium_node::job::JobKind::Run)
            .map_err(|_| no)?;
        let mut observe = self.observe_plan(node, false);
        observe.only = true;
        Ok(self.check_call(ticket, super::run::wallet_name(&set_id), observe))
    }

    /// MOH 5.3: "Scan again from block <floor>" on this thread.
    pub fn scan_again(
        &mut self,
        node: &mut refugium_node::node::Node,
        core: &mut dyn refugium_node::core::Core,
        clock: &dyn refugium_node::node::Clock,
        now: std::time::Duration,
    ) -> Result<(), super::Gate> {
        let call = self.begin_scan_again_from_floor(node)?;
        self.drive(node, call, core, clock, now);
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::super::run::StartPlan;
    use super::*;
    use refugium_node::fake::ScriptedCore;
    use refugium_node::node::{Clock, Network, Node};

    /// 2026-10-02.
    const NOW: u64 = 1_790_986_000;

    struct At;
    impl Clock for At {
        fn now(&self) -> u64 {
            NOW
        }
    }

    /// A new save file's name never holds a set id: the file's name is not encrypted.
    #[test]
    fn nt_save_name_neutral() {
        let mut m = RestoreModel::new();
        assert_eq!(m.file_name(), "refugium");
        for (name, offered) in [
            ("watch-52f7710e", "refugium"),
            ("Owner and Heir", "Owner and Heir"),
        ] {
            m.birth_line = Some(format!("wallet birth: signet 301234 2026-12-14 {name}"));
            assert_eq!(m.file_name(), offered);
        }
    }

    /// 2026-10-31 11:00 UTC: on Kiritimati it is 1 November, and a wallet made that morning was made
    /// in November.
    #[test]
    fn the_month_of_the_holders_own_calendar_is_taken() {
        let evening = 1_793_444_400;
        let mut m = RestoreModel::new();
        m.set_month(11, "2026");
        assert!(!m.month_after(evening));
        assert!(m.month_after(evening - 86_400));
        m.set_month(12, "2026");
        assert!(m.month_after(evening));
    }

    /// A run started again with a month typed since that has not come: the floor, never that month.
    #[test]
    fn no_scan_starts_from_a_month_that_has_not_come() {
        let sc = ScriptedCore::new().synced(NOW);
        let mut node = Node::new(Network::signet(), "/nonexistent/signet/.cookie".into());
        node.connect_with(&sc.factory(), &At, &|| "/nonexistent/signet/.cookie".into())
            .unwrap();
        let mut m = RestoreModel::new();
        m.set_month(10, "2026");
        assert!(matches!(m.start_plan(&node).0, StartPlan::Month { .. }));
        for (month, year) in [(11, "2026"), (5, "2072")] {
            m.set_month(month, year);
            assert!(
                matches!(m.start_plan(&node).0, StartPlan::Floor(_)),
                "{month} {year}"
            );
        }
    }
}
