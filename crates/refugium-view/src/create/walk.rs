//! The Open walk (spec 3.3.2 to 3.3.7, 4.8): what Create shows after the sitting's result is
//! taken: Connect your node (OP-1), Signing devices (OP-2) with its per-seed screens, the phone
//! wallet (OP-4), Test receive and spend (OP-5) and the finish. The counting rule (3.3.4) is
//! here, pure: it takes the card's refuges and their paths as given and keeps its answers in
//! the walk record (4.8).

use std::collections::{BTreeMap, BTreeSet};

use mr_codec::paths::Quorum;

/// One seed of the card, as the walk needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalkSeed {
    /// The seed's letter.
    pub letter: char,
    /// The person whose seed it is.
    pub person: String,
    /// The backup's title in the receipt (e.g. `SEED B`).
    pub label: String,
    /// The hand-back's fingerprint of the seed with its passphrase, 8 lowercase hex.
    pub fp: String,
    /// The number of the root the seed grows from, when it grows from a root the creator holds.
    pub root: Option<u8>,
    /// The seed was typed in at the sitting (brought).
    pub brought: bool,
    /// The seed has a passphrase.
    pub passphrase: bool,
    /// MOH: where the receipt says the seed goes on a device: `sitting` (loaded in the sitting)
    /// or `later` (from its own backup page); empty for a walk that did not come from an
    /// owner-heir receipt.
    pub device: String,
}

/// One spending path of a refuge at its current epoch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalkPath {
    /// What signs it (`Evaluator::member_key_sets`).
    pub quorum: Quorum,
    /// The path's keys (seat indexes), what a quorum too large to list is read against.
    pub keys: BTreeSet<u8>,
    /// It has a time lock, reached or not.
    pub locked: bool,
}

/// One refuge of the card at its current epoch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalkRefuge {
    /// The refuge's name.
    pub name: String,
    /// Its current epoch.
    pub epoch: u64,
    /// The seed letter of each seat, by seat index.
    pub seat_letters: Vec<char>,
    /// The refuge's first address (index 0) at its current epoch, as the device is asked to show it.
    pub first_address: String,
    /// Its spending paths in mr-codec order.
    pub paths: Vec<WalkPath>,
}

/// What the walk is built from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalkInput {
    /// The card's seeds.
    pub seeds: Vec<WalkSeed>,
    /// The card's refuges.
    pub refuges: Vec<WalkRefuge>,
    /// The letter of the phone wallet's seed, when the card has one.
    pub hot: Option<char>,
    /// The title of the phone wallet's backup, when the card has one.
    pub phone_label: Option<String>,
    /// mr-gui is connected to a node.
    pub connected: bool,
    /// The sitting skipped its backup checks (`test_network_skip`).
    pub skip: bool,
    /// The plan's network line (main, signet, testnet or regtest).
    pub network: String,
    /// MOH: the accepted approval's Words QR switch (A4).
    pub words_qr: bool,
    /// MOH W-31: Receive warns while no device has checked an address (owner-heir wallets).
    pub unchecked_warn: bool,
}

/// A walk screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// OP-1.
    Node,
    /// OP-2.
    Devices,
    /// OP-4.
    Phone,
    /// OP-5.
    Test,
    /// The finish.
    Finish,
}

/// A screen of one seed's sequence under Signing devices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeedScreen {
    /// OP-LOAD, OP-LOAD-ROOT or OP-LOAD-SKIP.
    Load(char),
    /// OP-FP.
    Fp(char),
    /// OP-REG for the refuge at this index.
    Reg(char, usize),
    /// OP-ADDR for the refuge at this index.
    Addr(char, usize),
    /// OP-COUNTED for the refuge at this index.
    Counted(char, usize),
}

/// One count of a seed: the refuge's index and the epoch it was matched at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CountRecord {
    /// The refuge's index.
    pub refuge: usize,
    /// The epoch.
    pub epoch: u64,
}

/// One device of the walk record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceRecord {
    /// The seed's letter.
    pub letter: char,
    /// OP-FP matched.
    pub fp_matched: bool,
    /// The (refuge, epoch) pairs OP-ADDR matched.
    pub counts: Vec<CountRecord>,
}

/// The Open walk record (spec 4.8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalkRecord {
    /// `done`, `skipped` or `open`.
    pub node: String,
    /// One entry per seed that has an answer.
    pub devices: Vec<DeviceRecord>,
    /// `matched <account>`, `skipped`, `open` or `none`.
    pub phone: String,
    /// `done`, `skipped` or `open`.
    pub test: String,
    /// The resume point: `node`, `devices`, `phone`, `test` or `finish`.
    pub screen: String,
}

/// One row of the Signing devices screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceRow {
    /// The seed's letter.
    pub letter: char,
    /// The row's text.
    pub text: String,
    /// Its buttons.
    pub buttons: Vec<String>,
}

/// The phone wallet screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhoneScreen {
    /// The title.
    pub title: String,
    /// The text.
    pub text: String,
    /// The rows (`BIP <n>: <first address>`).
    pub rows: Vec<String>,
    /// The last row.
    pub none_label: String,
    /// The buttons.
    pub buttons: Vec<String>,
}

/// The Test receive and spend screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestScreen {
    /// The title.
    pub title: String,
    /// The text.
    pub text: String,
    /// The buttons.
    pub buttons: Vec<String>,
}

/// The finish.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinishScreen {
    /// The button's label.
    pub button: String,
    /// The ready note.
    pub ready_note: String,
    /// The button works.
    pub enabled: bool,
}

/// Why Receive shows only a refuge's first address (3.3.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RcvCondition {
    /// OP-RCV-HOT: every path needs the phone wallet's key.
    Hot,
    /// OP-RCV-EPOCH: a count existed at an earlier epoch of the refuge.
    Epoch,
    /// OP-RCV-NONE: no seed is counted for the refuge at its epoch.
    None,
    /// OP-RCV-PART: some seeds are counted, not enough to spend.
    Part,
}

/// What Receive shows under a refuge whose limit holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiveNote {
    /// The condition shown (the first that holds, in the order of 3.3.8).
    pub condition: RcvCondition,
    /// Its text.
    pub text: String,
    /// OP-SKIP's first sentence, added under the condition when the sitting skipped backups.
    pub skip_note: Option<String>,
    /// MOH W-31: the line added while no signing device has confirmed an address of an
    /// owner-heir wallet (it warns and never refuses; OP-RCV-NONE's note stays).
    pub unchecked_note: Option<String>,
}

/// OP-RCV-NONE's text for the refuge `name` (spec 3.3.8).
fn none_text(name: &str) -> String {
    format!(
        "Only the first address is shown: no signing device is registered for {name} yet, and spending from it needs registered devices that can complete one of its spending paths. Register them under Signing devices."
    )
}

impl ReceiveNote {
    /// What Receive shows when the walk that limits it cannot be read (fail closed): index 0
    /// only and OP-RCV-NONE, with "this refuge" in place of a name the walk would have given.
    #[must_use]
    pub fn closed() -> ReceiveNote {
        ReceiveNote {
            condition: RcvCondition::None,
            text: none_text("this refuge"),
            skip_note: None,
            unchecked_note: None,
        }
    }
}

/// The walk.
#[derive(Clone, Debug)]
pub struct Walk {
    input: WalkInput,
    record: WalkRecord,
    /// Why a refuge's first address is not shown (a line held for the page, never kept).
    lines: BTreeMap<usize, String>,
    /// The Finish screen was pressed: the page the walk led from shows again (held, never kept).
    left: bool,
    /// MOH E18 holds (no kit page is checked yet): W4's More adds the line for it (held, never kept).
    receive_gated: bool,
}

const SCREEN_NAMES: [(&str, Screen); 5] = [
    ("node", Screen::Node),
    ("devices", Screen::Devices),
    ("phone", Screen::Phone),
    ("test", Screen::Test),
    ("finish", Screen::Finish),
];

fn screen_name(s: Screen) -> &'static str {
    SCREEN_NAMES
        .iter()
        .find(|(_, x)| *x == s)
        .map_or("node", |(n, _)| n)
}

fn screen_rank(s: Screen) -> usize {
    SCREEN_NAMES.iter().position(|(_, x)| *x == s).unwrap_or(0)
}

fn mark_ok(s: &str) -> bool {
    matches!(s, "done" | "skipped" | "open")
}

impl WalkRecord {
    /// A record at the start of the walk.
    pub fn new() -> WalkRecord {
        WalkRecord {
            node: "open".to_owned(),
            devices: Vec::new(),
            phone: "open".to_owned(),
            test: "open".to_owned(),
            screen: "node".to_owned(),
        }
    }

    /// The record's bytes (UTF-8 JSON).
    pub fn to_bytes(&self) -> Vec<u8> {
        let devices: Vec<serde_json::Value> = self
            .devices
            .iter()
            .map(|d| {
                serde_json::json!({
                    "letter": d.letter.to_string(),
                    "fp_matched": d.fp_matched,
                    "counts": d.counts.iter().map(|c| serde_json::json!({
                        "refuge": c.refuge,
                        "epoch": c.epoch,
                    })).collect::<Vec<_>>(),
                })
            })
            .collect();
        let v = serde_json::json!({
            "v": 1,
            "node": self.node,
            "devices": devices,
            "phone": self.phone,
            "test": self.test,
            "screen": self.screen,
        });
        serde_json::to_vec(&v).unwrap_or_default()
    }

    /// The record from its bytes; `None` when they are not a record.
    pub fn from_bytes(bytes: &[u8]) -> Option<WalkRecord> {
        let v: serde_json::Value = serde_json::from_slice(bytes).ok()?;
        if v.get("v")?.as_u64()? != 1 {
            return None;
        }
        let node = v.get("node")?.as_str()?.to_owned();
        let test = v.get("test")?.as_str()?.to_owned();
        let phone = v.get("phone")?.as_str()?.to_owned();
        let screen = v.get("screen")?.as_str()?.to_owned();
        let phone_ok =
            matches!(phone.as_str(), "skipped" | "open" | "none") || phone.starts_with("matched ");
        if !mark_ok(&node)
            || !mark_ok(&test)
            || !phone_ok
            || !SCREEN_NAMES.iter().any(|(n, _)| *n == screen)
        {
            return None;
        }
        let mut devices = Vec::new();
        for d in v.get("devices")?.as_array()? {
            let letter = d.get("letter")?.as_str()?;
            let mut it = letter.chars();
            let (Some(letter), None) = (it.next(), it.next()) else {
                return None;
            };
            let mut counts = Vec::new();
            for c in d.get("counts")?.as_array()? {
                counts.push(CountRecord {
                    refuge: usize::try_from(c.get("refuge")?.as_u64()?).ok()?,
                    epoch: c.get("epoch")?.as_u64()?,
                });
            }
            devices.push(DeviceRecord {
                letter,
                fp_matched: d.get("fp_matched")?.as_bool()?,
                counts,
            });
        }
        Some(WalkRecord {
            node,
            devices,
            phone,
            test,
            screen,
        })
    }
}

fn quorum_json(q: &Quorum) -> serde_json::Value {
    let set = |s: &BTreeSet<u8>| s.iter().copied().collect::<Vec<u8>>();
    match q {
        Quorum::Sets(v) => serde_json::json!({"sets": v.iter().map(set).collect::<Vec<_>>()}),
        Quorum::Groups { mand, groups } => serde_json::json!({
            "mand": set(mand),
            "groups": groups.iter().map(|(k, s)| serde_json::json!([k, set(s)])).collect::<Vec<_>>(),
        }),
        Quorum::Over => serde_json::json!({"over": true}),
    }
}

fn seat_set(v: &serde_json::Value) -> Option<BTreeSet<u8>> {
    v.as_array()?
        .iter()
        .map(|x| u8::try_from(x.as_u64()?).ok())
        .collect()
}

fn quorum_from(v: &serde_json::Value) -> Option<Quorum> {
    if let Some(sets) = v.get("sets") {
        return Some(Quorum::Sets(
            sets.as_array()?
                .iter()
                .map(seat_set)
                .collect::<Option<_>>()?,
        ));
    }
    if let Some(mand) = v.get("mand") {
        let mut groups = Vec::new();
        for g in v.get("groups")?.as_array()? {
            groups.push((
                usize::try_from(g.get(0)?.as_u64()?).ok()?,
                seat_set(g.get(1)?)?,
            ));
        }
        return Some(Quorum::Groups {
            mand: seat_set(mand)?,
            groups,
        });
    }
    v.get("over")?.as_bool()?.then_some(Quorum::Over)
}

impl WalkInput {
    /// The input's bytes (UTF-8 JSON), kept beside the walk record so a reopened wallet
    /// rebuilds the same walk.
    pub fn to_bytes(&self) -> Vec<u8> {
        let v = serde_json::json!({
            "v": 1,
            "seeds": self.seeds.iter().map(|s| serde_json::json!({
                "letter": s.letter.to_string(), "person": s.person, "label": s.label,
                "fp": s.fp, "root": s.root, "brought": s.brought, "passphrase": s.passphrase,
                "device": s.device,
            })).collect::<Vec<_>>(),
            "refuges": self.refuges.iter().map(|r| serde_json::json!({
                "name": r.name, "epoch": r.epoch,
                "seat_letters": r.seat_letters.iter().map(char::to_string).collect::<Vec<_>>(),
                "first_address": r.first_address,
                "paths": r.paths.iter().map(|p| serde_json::json!({
                    "quorum": quorum_json(&p.quorum),
                    "keys": p.keys.iter().copied().collect::<Vec<u8>>(),
                    "locked": p.locked,
                })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "hot": self.hot.map(|c| c.to_string()),
            "phone_label": self.phone_label,
            "connected": self.connected,
            "skip": self.skip,
            "network": self.network,
            "words_qr": self.words_qr,
            "unchecked_warn": self.unchecked_warn,
        });
        serde_json::to_vec(&v).unwrap_or_default()
    }

    /// The input from its bytes; `None` when they are not an input.
    pub fn from_bytes(bytes: &[u8]) -> Option<WalkInput> {
        let v: serde_json::Value = serde_json::from_slice(bytes).ok()?;
        if v.get("v")?.as_u64()? != 1 {
            return None;
        }
        let one = |x: &serde_json::Value| -> Option<char> {
            let mut it = x.as_str()?.chars();
            let c = it.next()?;
            it.next().is_none().then_some(c)
        };
        let text = |x: &serde_json::Value, k: &str| Some(x.get(k)?.as_str()?.to_owned());
        let mut seeds = Vec::new();
        for s in v.get("seeds")?.as_array()? {
            seeds.push(WalkSeed {
                letter: one(s.get("letter")?)?,
                person: text(s, "person")?,
                label: text(s, "label")?,
                fp: text(s, "fp")?,
                root: match s.get("root")? {
                    serde_json::Value::Null => None,
                    n => Some(u8::try_from(n.as_u64()?).ok()?),
                },
                brought: s.get("brought")?.as_bool()?,
                passphrase: s.get("passphrase")?.as_bool()?,
                device: s
                    .get("device")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
            });
        }
        let mut refuges = Vec::new();
        for r in v.get("refuges")?.as_array()? {
            let mut paths = Vec::new();
            for p in r.get("paths")?.as_array()? {
                paths.push(WalkPath {
                    quorum: quorum_from(p.get("quorum")?)?,
                    keys: seat_set(p.get("keys")?)?,
                    locked: p.get("locked")?.as_bool()?,
                });
            }
            refuges.push(WalkRefuge {
                name: text(r, "name")?,
                epoch: r.get("epoch")?.as_u64()?,
                seat_letters: r
                    .get("seat_letters")?
                    .as_array()?
                    .iter()
                    .map(one)
                    .collect::<Option<_>>()?,
                first_address: text(r, "first_address")?,
                paths,
            });
        }
        let hot = match v.get("hot")? {
            serde_json::Value::Null => None,
            c => Some(one(c)?),
        };
        let phone_label = match v.get("phone_label")? {
            serde_json::Value::Null => None,
            c => Some(c.as_str()?.to_owned()),
        };
        Some(WalkInput {
            seeds,
            refuges,
            hot,
            phone_label,
            connected: v.get("connected")?.as_bool()?,
            skip: v.get("skip")?.as_bool()?,
            network: text(&v, "network")?,
            words_qr: v
                .get("words_qr")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false),
            unchecked_warn: v
                .get("unchecked_warn")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false),
        })
    }
}

impl Default for WalkRecord {
    fn default() -> Self {
        WalkRecord::new()
    }
}

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_owned()).collect()
}

impl Walk {
    /// The walk at its start.
    pub fn new(input: WalkInput) -> Walk {
        let mut record = WalkRecord::new();
        if input.hot.is_none() {
            record.phone = "none".to_owned();
        }
        Walk {
            input,
            record,
            lines: BTreeMap::new(),
            left: false,
            receive_gated: false,
        }
    }

    /// The walk resumed from a kept record.
    pub fn resume(input: WalkInput, record: WalkRecord) -> Walk {
        Walk {
            input,
            record,
            lines: BTreeMap::new(),
            left: false,
            receive_gated: false,
        }
    }

    /// The record to keep.
    pub fn record(&self) -> &WalkRecord {
        &self.record
    }

    /// What the walk was built from.
    pub fn input(&self) -> &WalkInput {
        &self.input
    }

    /// mr-gui is, or is no longer, connected to a node (the node screen is then not shown).
    pub fn set_connected(&mut self, connected: bool) {
        self.input.connected = connected;
    }

    /// The first address of the refuge at this index, as read at its current epoch.
    pub fn set_first_address(&mut self, refuge: usize, address: &str) {
        if let Some(r) = self.input.refuges.get_mut(refuge) {
            r.first_address = address.to_owned();
        }
    }

    /// Why the refuge at this index shows no first address: no node, a line from the read, or
    /// the read is still running.
    fn address_missing_text(&self, refuge: usize) -> String {
        if !self.input.connected {
            return super::walk_address::OP_ADDR_NO_NODE.to_owned();
        }
        self.lines
            .get(&refuge)
            .cloned()
            .unwrap_or_else(|| super::walk_address::OP_ADDR_WAITING.to_owned())
    }

    /// The line to show in place of the refuge's first address (the read ended without one).
    pub fn set_address_line(&mut self, refuge: usize, line: &str) {
        self.lines.insert(refuge, line.to_owned());
    }

    /// Whether a line is held for the refuge's address.
    pub fn has_address_line(&self, refuge: usize) -> bool {
        self.lines.contains_key(&refuge)
    }

    /// The screens, in order: no node screen when mr-gui is connected, no phone screen without a
    /// phone wallet.
    pub fn screens(&self) -> Vec<Screen> {
        let mut v = Vec::new();
        if !self.input.connected {
            v.push(Screen::Node);
        }
        v.push(Screen::Devices);
        if self.input.hot.is_some() {
            v.push(Screen::Phone);
        }
        v.push(Screen::Test);
        v.push(Screen::Finish);
        v
    }

    /// The screen the walk is at (the resume point): the first screen of the walk at or after
    /// the kept one.
    pub fn screen(&self) -> Screen {
        let at = SCREEN_NAMES
            .iter()
            .find(|(n, _)| *n == self.record.screen)
            .map_or(Screen::Node, |(_, s)| *s);
        let all = self.screens();
        all.iter()
            .copied()
            .find(|s| screen_rank(*s) >= screen_rank(at))
            .unwrap_or(Screen::Finish)
    }

    fn advance(&mut self, mark: &str) {
        let at = self.screen();
        match at {
            Screen::Node => self.record.node = mark.to_owned(),
            Screen::Test => self.record.test = mark.to_owned(),
            Screen::Phone if mark == "skipped" => self.record.phone = "skipped".to_owned(),
            _ => {}
        }
        let all = self.screens();
        if let Some(i) = all.iter().position(|s| *s == at) {
            let next = all.get(i + 1).copied().unwrap_or(Screen::Finish);
            self.record.screen = screen_name(next).to_owned();
        }
    }

    /// "Next" or "Done" on the screen: marks it done and moves on.
    pub fn done(&mut self) {
        self.advance("done");
    }
    /// Leave the walk (the Finish screen's button): held only, the kept record is unchanged.
    pub fn leave(&mut self) {
        self.left = true;
    }

    /// Whether the walk was left from its Finish screen.
    pub fn is_left(&self) -> bool {
        self.left
    }

    /// "Skip" or "Skip for now" on the screen: marks it skipped and moves on.
    pub fn skip(&mut self) {
        self.advance("skipped");
    }

    /// The node screen's title and buttons; `None` when mr-gui is connected.
    pub fn node_screen(&self) -> Option<(String, Vec<String>)> {
        (!self.input.connected).then(|| {
            (
                "Connect your node".to_owned(),
                strings(&["Connect", "Skip"]),
            )
        })
    }

    /// Whether the walk comes from an owner-heir receipt (its seeds carry the receipt's `device`).
    fn is_moh(&self) -> bool {
        self.input.seeds.iter().any(|s| !s.device.is_empty())
    }

    /// A9's instruction (spec 3.3) for an owner-heir wallet, else OP-2's intro.
    pub fn devices_intro(&self) -> String {
        if self.is_moh() {
            return "Press Create the wallet to watch this Refugium in Bitcoin Core, then set up the devices.".to_owned();
        }
        self.devices_more()
    }

    /// OP-2's intro: A9's More on an owner-heir wallet.
    pub fn devices_more(&self) -> String {
        let rest = "To spend, load each seed into a signing device and register this Refugium on it. Do it now or at your leisure: until the registered devices can spend from a refuge, Receive shows only that refuge's first address.";
        if self.input.skip {
            format!(
                "Backups were skipped in the sitting (test network): load each seed from the words written down there. {rest}"
            )
        } else {
            format!("Your seeds are on the backups made in the sitting. {rest}")
        }
    }

    fn seed(&self, letter: char) -> Option<&WalkSeed> {
        self.input.seeds.iter().find(|s| s.letter == letter)
    }

    fn person(&self, letter: char) -> String {
        self.seed(letter)
            .map_or_else(String::new, |s| s.person.clone())
    }

    fn label(&self, letter: char) -> String {
        self.seed(letter)
            .map_or_else(String::new, |s| s.label.clone())
    }

    fn device(&self, letter: char) -> Option<&DeviceRecord> {
        self.record.devices.iter().find(|d| d.letter == letter)
    }

    fn device_mut(&mut self, letter: char) -> &mut DeviceRecord {
        if let Some(i) = self.record.devices.iter().position(|d| d.letter == letter) {
            return &mut self.record.devices[i];
        }
        self.record.devices.push(DeviceRecord {
            letter,
            fp_matched: false,
            counts: Vec::new(),
        });
        let last = self.record.devices.len() - 1;
        &mut self.record.devices[last]
    }

    fn is_hot(&self, letter: char) -> bool {
        self.input.hot == Some(letter)
    }

    /// The Signing devices rows, one per seed letter of the card, roots and the phone wallet
    /// excluded.
    pub fn device_rows(&self) -> Vec<DeviceRow> {
        let mut rows = Vec::new();
        for s in &self.input.seeds {
            if self.is_hot(s.letter) {
                continue;
            }
            let l = s.letter;
            let names: Vec<String> = (0..self.input.refuges.len())
                .filter(|k| self.is_counted(l, *k))
                .map(|k| self.input.refuges[k].name.clone())
                .collect();
            let (text, buttons) = if !names.is_empty() {
                (
                    format!(
                        "Seed {l}, {}: on a device, registered for {}",
                        s.person,
                        join_and(&names)
                    ),
                    vec![
                        "Register another refuge".to_owned(),
                        format!("This device no longer holds seed {l}"),
                    ],
                )
            } else if s.device == "none" {
                (
                    format!("Seed {l}, {}: loaded in the sitting", s.person),
                    strings(&["Register", "Load and register"]),
                )
            } else if s.device == "none" {
                (
                    format!("Seed {l}, {}: loads from seed {l}'s backup page", s.person),
                    strings(&["Load and register", "Later"]),
                )
            } else if s.brought {
                (
                    format!(
                        "Seed {l}, {}: typed in at the sitting. If its own device still holds it, choose Register.",
                        s.person
                    ),
                    strings(&["Register", "Load and register"]),
                )
            } else {
                (
                    format!("Seed {l}, {}: not on a device yet", s.person),
                    strings(&["Load and register"]),
                )
            };
            rows.push(DeviceRow {
                letter: l,
                text,
                buttons,
            });
        }
        rows
    }

    /// One seed's screens in order; a `register_only` seed has no OP-LOAD.
    pub fn seed_screens(&self, letter: char, register_only: bool) -> Vec<SeedScreen> {
        let mut v = Vec::new();
        if !register_only {
            v.push(SeedScreen::Load(letter));
        }
        v.push(SeedScreen::Fp(letter));
        for (k, r) in self.input.refuges.iter().enumerate() {
            if r.seat_letters.contains(&letter) {
                v.push(SeedScreen::Reg(letter, k));
                v.push(SeedScreen::Addr(letter, k));
                v.push(SeedScreen::Counted(letter, k));
            }
        }
        v
    }

    /// The text of a seed screen.
    pub fn seed_text(&self, screen: SeedScreen) -> String {
        match screen {
            SeedScreen::Load(l) => {
                let person = self.person(l);
                let label = self.label(l);
                if self.input.skip {
                    format!(
                        "Load seed {l} into {person}'s signing device from the words written down at the sitting (shown once there, never checked). If seed {l} has a passphrase, set it on the device too. Type the words only on the device."
                    )
                } else if let Some(n) = self.seed(l).and_then(|s| s.root) {
                    let net = &self.input.network;
                    format!(
                        "Seed {l} grows from root {n}, and root {n}'s plate is never loaded on a device. On the offline computer, run: mr-sitting child --network {net} --letters {l}. Type root {n}'s plate when it asks, and root {n}'s passphrase if it has one, and type the words it prints for seed {l} into the device, with seed {l}'s passphrase if it has one."
                    )
                } else {
                    format!(
                        "Load seed {l} into {person}'s signing device from its backup {label}. Restoring replaces the seed the device holds now: use a new device, or one whose own seed is backed up and holds no funds you need it for. On the device, choose to restore an existing seed and type the words from the backup, in order, never its ms1 string; if the backup holds only its ms1 string, decode it to words on the offline computer first, as its kit note says. If seed {l} has a passphrase, set it on the device too. Type the words only on the device, never on this computer or a phone. This also tests the backup."
                    )
                }
            }
            SeedScreen::Fp(l) => {
                let fp = self.seed(l).map_or("", |s| s.fp.as_str());
                format!("On the device, show its master key fingerprint. Does it show {fp}?")
            }
            SeedScreen::Reg(_, k) => {
                let name = &self.input.refuges[k].name;
                format!(
                    "Register {name} on the device: save the registration file to its card, or show it as a QR code, and accept it on the device. Register it with the Coldcard's Skip Checks setting off."
                )
            }
            SeedScreen::Addr(_, k) => {
                let r = &self.input.refuges[k];
                if r.first_address.is_empty() {
                    return self.address_missing_text(k);
                }
                format!(
                    "On the device, show the first address of {} (index 0). Does it show this one? {}",
                    r.name, r.first_address
                )
            }
            SeedScreen::Counted(l, k) => self.counted_text(l, k),
        }
    }

    /// Whether the seed has a backup page of its own to load from: any seed that does not grow
    /// from a root, and a grown one the receipt says was kept for later (`device` `later`).
    fn own_page(&self, letter: char) -> bool {
        self.seed(letter)
            .is_some_and(|s| s.root.is_none() || s.device == "later")
    }

    /// The instruction line of a seed screen (W1 to W4, spec 5.3); the old text is
    /// [`Walk::seed_more`].
    pub fn seed_instruction(&self, screen: SeedScreen) -> String {
        if screen == screen {
            return self.seed_text(screen);
        }
        match screen {
            SeedScreen::Load(l) => {
                if self.input.skip {
                    return self.seed_text(screen);
                }
                if self.own_page(l) {
                    if self.input.words_qr {
                        format!(
                            "Scan the CompactSeedQR on seed {l}'s backup page with the signing device, or type its 24 words."
                        )
                    } else {
                        format!(
                            "Type the 24 words from seed {l}'s backup page into the signing device."
                        )
                    }
                } else {
                    let n = self.seed(l).and_then(|s| s.root).unwrap_or(1);
                    format!(
                        "On the offline computer, regrow seed {l} from root {n}'s backup with this command."
                    )
                }
            }
            SeedScreen::Fp(_) | SeedScreen::Addr(..) | SeedScreen::Counted(..) => {
                self.seed_text(screen)
            }
            SeedScreen::Reg(_, k) => {
                let name = &self.input.refuges[k].name;
                format!(
                    "Register {name} on the device: open its registration file or QR code, and accept it."
                )
            }
        }
    }

    /// The command a W1 regrow line shows, with its copy button.
    pub fn seed_command(&self, screen: SeedScreen) -> Option<String> {
        let SeedScreen::Load(l) = screen else {
            return None;
        };
        (!self.input.skip && !self.own_page(l)).then(|| {
            format!(
                "mr-sitting child --network {} --letters {l}",
                self.input.network
            )
        })
    }

    /// The More text of a seed screen: today's text behind the new instruction; none for W2 and
    /// W3 (RW-18), and for W4 only the line E18 adds.
    pub fn seed_more(&self, screen: SeedScreen) -> Option<String> {
        match screen {
            SeedScreen::Load(_) if self.input.skip => None,
            SeedScreen::Load(_) => Some(self.seed_text(screen)),
            SeedScreen::Addr(..) => self
                .receive_gated
                .then(|| "Do not send coins here until a kit page is made and checked.".to_owned()),
            SeedScreen::Fp(_) | SeedScreen::Reg(..) | SeedScreen::Counted(..) => None,
        }
    }

    /// E18 holds: W4's More adds its line.
    pub fn set_receive_gated(&mut self, gated: bool) {
        self.receive_gated = gated;
    }

    /// W-31: the line beside Receive while no seed is counted for any refuge of the wallet; the
    /// caller shows it only on an owner-heir or owner-heir-tr wallet.
    pub fn unchecked_line(&self) -> Option<&'static str> {
        let counted = self
            .input
            .seeds
            .iter()
            .any(|s| (0..self.input.refuges.len()).any(|k| self.is_counted(s.letter, k)));
        (!counted).then_some(
            "No signing device has confirmed this address yet. Check it on one before sending much.",
        )
    }

    /// The buttons of a seed screen.
    pub fn seed_buttons(&self, screen: SeedScreen) -> Vec<String> {
        match screen {
            SeedScreen::Load(_) => strings(&["Done", "Back", "Skip"]),
            SeedScreen::Fp(_) => strings(&["It matches", "It does not match", "Skip", "Back"]),
            SeedScreen::Reg(..) => strings(&[
                "Done",
                "Save the registration file…",
                "Show it as a QR code",
                "The device refused it",
                "Back",
                "Skip",
            ]),
            SeedScreen::Addr(_, k) => {
                if self
                    .input
                    .refuges
                    .get(k)
                    .is_some_and(|r| r.first_address.is_empty())
                {
                    // No address to compare: only Back and Skip (fail closed).
                    return strings(&["Skip", "Back"]);
                }
                strings(&["Yes, it matches", "No, it is different", "Skip", "Back"])
            }
            SeedScreen::Counted(..) => strings(&["Back", "Skip"]),
        }
    }

    /// The answer to OP-FP. Returns the text shown after it, when there is one.
    pub fn answer_fp(&mut self, letter: char, matched: bool) -> Option<String> {
        let d = self.device_mut(letter);
        d.fp_matched = matched;
        if matched {
            return None;
        }
        d.counts.clear();
        let passphrase = self.seed(letter).is_some_and(|s| s.passphrase);
        if passphrase || !passphrase {
            return Some("The device holds another seed or passphrase.".to_owned());
        }
        Some(if passphrase {
            format!(
                "The device holds another seed or passphrase. Type seed {letter}'s passphrase on it, or wipe it and load again."
            )
        } else {
            format!(
                "The device holds another seed or passphrase. Wipe it and load seed {letter} again."
            )
        })
    }

    /// A device counts only after its fingerprint and the current member's first address match.
    pub fn answer_addr(&mut self, letter: char, refuge: usize, matched: bool) -> Option<String> {
        let r = self.input.refuges.get(refuge)?;
        if matched && r.first_address.is_empty() {
            return None;
        }
        let epoch = r.epoch;
        let d = self.device_mut(letter);
        if !d.fp_matched {
            return None;
        }
        d.counts.retain(|c| c.refuge != refuge);
        if matched {
            d.counts.push(CountRecord { refuge, epoch });
            return Some(self.counted_text(letter, refuge));
        }
        let name = &self.input.refuges[refuge].name;
        let net = &self.input.network;
        let mut t = format!(
            "This device's address for {name} differs, so it does not count toward spending. Its fingerprint matched, so its seed is right: on the device, pick the registration of {name} made just now (not an older one, and on {net}), show its first address again and compare; if it still differs, register again. Until the registered devices can spend, send only to the first address Receive shows."
        );
        if self.seed(letter).is_some_and(|s| s.brought) {
            t.push_str(
                " If this device held this seed before the sitting, the words typed in the sitting may differ from it: load the device from the sitting's backup.",
            );
        }
        Some(t)
    }

    /// "This device no longer holds seed <L>": clears every count of the seed.
    pub fn clear_device(&mut self, letter: char) {
        let d = self.device_mut(letter);
        d.counts.clear();
        d.fp_matched = false;
    }

    /// Seed `letter` is counted for the refuge at its current epoch (3.3.4): OP-FP matched and
    /// OP-ADDR matched for (k, e) on that device. The phone wallet never counts.
    pub fn is_counted(&self, letter: char, refuge: usize) -> bool {
        let Some(r) = self.input.refuges.get(refuge) else {
            return false;
        };
        !self.is_hot(letter)
            && self.device(letter).is_some_and(|d| {
                d.fp_matched
                    && d.counts
                        .iter()
                        .any(|c| c.refuge == refuge && c.epoch == r.epoch)
            })
    }

    fn seat_counted(&self, refuge: usize, seat: u8) -> bool {
        self.input.refuges[refuge]
            .seat_letters
            .get(usize::from(seat))
            .is_some_and(|l| self.is_counted(*l, refuge))
    }

    fn seat_is_hot(&self, refuge: usize, seat: u8) -> bool {
        self.input.refuges[refuge]
            .seat_letters
            .get(usize::from(seat))
            .is_some_and(|l| self.is_hot(*l))
    }

    /// The path counts: covered by counted seeds, time locks ignored (D20).
    fn covered(&self, refuge: usize, path: &WalkPath) -> bool {
        if path.keys.is_empty() {
            // Ruling 12-09: a keyless path is never counted (provisional, parked for Brian).
            return false;
        }
        let c = |s: &u8| self.seat_counted(refuge, *s);
        match &path.quorum {
            Quorum::Sets(v) => v.iter().any(|set| set.iter().all(c)),
            Quorum::Groups { mand, groups } => {
                mand.iter().all(c)
                    && groups
                        .iter()
                        .all(|(k, seats)| seats.iter().filter(|s| c(s)).count() >= *k)
            }
            Quorum::Over => path.keys.iter().all(c),
        }
    }

    /// For each way to complete the path without the phone wallet: the uncounted seeds it still
    /// needs, in seat order. Empty when every way needs the phone wallet.
    fn candidates(&self, refuge: usize, path: &WalkPath) -> Vec<Vec<char>> {
        if path.keys.is_empty() {
            return Vec::new();
        }
        let letters = &self.input.refuges[refuge].seat_letters;
        let uncounted = |seats: &[u8]| -> Vec<char> {
            let mut out: Vec<char> = Vec::new();
            for s in seats {
                if !self.seat_counted(refuge, *s)
                    && let Some(l) = letters.get(usize::from(*s))
                    && !out.contains(l)
                {
                    out.push(*l);
                }
            }
            out
        };
        match &path.quorum {
            Quorum::Sets(v) => v
                .iter()
                .filter(|set| !set.iter().any(|s| self.seat_is_hot(refuge, *s)))
                .map(|set| uncounted(&set.iter().copied().collect::<Vec<_>>()))
                .collect(),
            Quorum::Groups { mand, groups } => {
                if mand.iter().any(|s| self.seat_is_hot(refuge, *s)) {
                    return Vec::new();
                }
                let mut seats: Vec<u8> = mand.iter().copied().collect();
                for (k, g) in groups {
                    let free: Vec<u8> = g
                        .iter()
                        .copied()
                        .filter(|s| !self.seat_is_hot(refuge, *s))
                        .collect();
                    if free.len() < *k {
                        return Vec::new();
                    }
                    let have = free
                        .iter()
                        .filter(|s| self.seat_counted(refuge, **s))
                        .count();
                    let more = k.saturating_sub(have);
                    seats.extend(
                        free.iter()
                            .copied()
                            .filter(|s| !self.seat_counted(refuge, *s))
                            .take(more),
                    );
                }
                vec![uncounted(&seats)]
            }
            Quorum::Over => {
                if path.keys.iter().any(|s| self.seat_is_hot(refuge, *s)) {
                    return Vec::new();
                }
                vec![uncounted(&path.keys.iter().copied().collect::<Vec<_>>())]
            }
        }
    }

    /// Some path of the refuge counts: its limit lifts.
    pub fn limit_lifted(&self, refuge: usize) -> bool {
        self.input
            .refuges
            .get(refuge)
            .is_some_and(|r| r.paths.iter().any(|p| self.covered(refuge, p)))
    }

    /// `<needed>` letters: the smallest set of uncounted seeds that would make a path count,
    /// ties to the first path, then the first set by seat order; over the paths with no phone
    /// wallet seat, and with no time lock when `only_unlocked`.
    pub fn needed(&self, refuge: usize, only_unlocked: bool) -> Vec<char> {
        let Some(r) = self.input.refuges.get(refuge) else {
            return Vec::new();
        };
        r.paths
            .iter()
            .filter(|p| !(only_unlocked && p.locked))
            .flat_map(|p| self.candidates(refuge, p))
            .min_by_key(Vec::len)
            .unwrap_or_default()
    }

    /// `<needed>` written "seed <L> (<person>)", joined by ", " and " and ".
    pub fn needed_text(&self, letters: &[char]) -> String {
        let items: Vec<String> = letters
            .iter()
            .map(|l| format!("seed {l} ({})", self.person(*l)))
            .collect();
        join_and(&items)
    }

    /// OP-COUNTED (3.3.3), one of four forms.
    fn counted_text(&self, letter: char, refuge: usize) -> String {
        let r = &self.input.refuges[refuge];
        let name = &r.name;
        let head = format!("Seed {letter}'s device is registered for {name}.");
        let covered: Vec<&WalkPath> = r.paths.iter().filter(|p| self.covered(refuge, p)).collect();
        if !covered.is_empty() {
            if covered.iter().any(|p| !p.locked) {
                return format!(
                    "{head} The registered devices can now spend from {name}: Receive shows new addresses."
                );
            }
            let mut t = format!(
                "{head} The registered devices can spend from {name} only after its time lock: Receive shows new addresses."
            );
            let n = self.needed(refuge, true);
            if !n.is_empty() {
                t.push_str(&format!(
                    " To spend sooner, also register {}.",
                    self.needed_text(&n)
                ));
            }
            return t;
        }
        if self.every_path_needs_hot(refuge) {
            return format!(
                "{head} Every way to spend from {name} also needs the phone wallet's key, which Refugium Wallet cannot check as a signing device: send only to the first address Receive shows."
            );
        }
        let n = self.needed(refuge, false);
        format!(
            "{head} Not enough to spend from {name} yet: also register {}.",
            self.needed_text(&n)
        )
    }

    fn every_path_needs_hot(&self, refuge: usize) -> bool {
        let Some(r) = self.input.refuges.get(refuge) else {
            return false;
        };
        !r.paths.is_empty()
            && r.paths
                .iter()
                .all(|p| self.candidates(refuge, p).is_empty())
    }

    /// The refuge moved to another epoch (a new lock period): counts of the earlier epoch no
    /// longer count.
    pub fn set_epoch(&mut self, refuge: usize, epoch: u64) {
        if let Some(r) = self.input.refuges.get_mut(refuge)
            && r.epoch != epoch
        {
            r.epoch = epoch;
            // Neither the old member's address nor its refusal applies to the new member.
            r.first_address.clear();
            self.lines.remove(&refuge);
        }
    }

    /// What limits Receive at the refuge, for a hook that holds the walk: the note while its
    /// limit holds, [`ReceiveNote::closed`] for a refuge this walk does not hold (fail
    /// closed), `None` once the limit lifts.
    #[must_use]
    pub fn limit_note(&self, refuge: usize, epoch: u64) -> Option<ReceiveNote> {
        if refuge >= self.input.refuges.len() {
            return Some(ReceiveNote::closed());
        }
        if self.input.refuges[refuge].epoch != epoch {
            return Some(ReceiveNote::closed());
        }
        self.receive_note(refuge)
    }

    /// How many addresses of the refuge Receive shows while its limit holds: `Some(1)` (index 0
    /// only), `None` once the limit lifts.
    pub fn receive_limit(&self, refuge: usize) -> Option<usize> {
        (!self.limit_lifted(refuge)).then_some(1)
    }

    /// What Receive shows under the refuge while its limit holds (3.3.8); `None` once it lifts.
    /// When more than one condition holds, the first of OP-RCV-HOT, OP-RCV-EPOCH, OP-RCV-NONE
    /// and OP-RCV-PART is shown.
    pub fn receive_note(&self, refuge: usize) -> Option<ReceiveNote> {
        let r = self.input.refuges.get(refuge)?;
        if self.limit_lifted(refuge) {
            return None;
        }
        let name = &r.name;
        let counted: Vec<char> = self
            .input
            .seeds
            .iter()
            .map(|s| s.letter)
            .filter(|l| self.is_counted(*l, refuge))
            .collect();
        let earlier = self.record.devices.iter().any(|d| {
            d.fp_matched
                && d.counts
                    .iter()
                    .any(|c| c.refuge == refuge && c.epoch < r.epoch)
        });
        let (condition, text) = if let Some(t) = self.receive_hot_text(refuge) {
            (RcvCondition::Hot, t)
        } else if earlier {
            (
                RcvCondition::Epoch,
                format!(
                    "{name} moved to new addresses (a new lock period). Register its new spending rules on your devices and match its new first address; until then only its new first address is shown."
                ),
            )
        } else if counted.is_empty() {
            (RcvCondition::None, none_text(name))
        } else {
            let needed = self.needed(refuge, false);
            (
                RcvCondition::Part,
                format!(
                    "Only the first address is shown: the devices registered for {name} so far ({}) cannot spend from it on their own. Also register {}.",
                    self.needed_text(&counted),
                    self.needed_text(&needed)
                ),
            )
        };
        Some(ReceiveNote {
            condition,
            text,
            skip_note: self
                .input
                .skip
                .then(|| "Backups were skipped in the sitting (test network).".to_owned()),
            unchecked_note: if self.input.unchecked_warn
                && self.input.words_qr
                && !self.input.words_qr
            {
                self.unchecked_line().map(str::to_owned)
            } else {
                None
            },
        })
    }

    /// OP-RCV-HOT's text, when every path of the refuge needs the phone wallet's key.
    pub fn receive_hot_text(&self, refuge: usize) -> Option<String> {
        if !self.every_path_needs_hot(refuge) {
            return None;
        }
        let name = &self.input.refuges[refuge].name;
        Some(format!(
            "Only the first address is shown: every way to spend from {name} needs the phone wallet's key, and Refugium Wallet cannot check a phone wallet as a signing device for {name}. Send only to this first address."
        ))
    }

    /// The phone wallet screen; `None` when the card has no phone wallet. `accounts` are the
    /// four rows (`BIP <n>: <first address>`).
    pub fn phone_screen(&self, accounts: &[String]) -> Option<PhoneScreen> {
        self.input.hot?;
        let label = self.input.phone_label.as_ref()?;
        let first = if self.input.skip {
            "Type the phone wallet's words written down at the sitting into your phone wallet app, as a restored wallet.".to_owned()
        } else {
            format!(
                "Type the words from the backup titled {label} into your phone wallet app, as a restored wallet."
            )
        };
        Some(PhoneScreen {
            title: "Phone wallet".to_owned(),
            text: format!("{first} Which of these does the app show as its first receive address?"),
            rows: accounts.to_vec(),
            none_label: super::texts::W2_W_06.to_owned(),
            buttons: strings(&["Skip"]),
        })
    }

    /// T-CE-23 and the fingerprint sentence, after "The device refused it" for a seed whose
    /// fingerprint matched.
    pub fn reg_refused_text(&self, letter: char, refuge: usize) -> String {
        let mut t = super::texts::REGISTER_REFUSED.to_owned();
        if self.device(letter).is_some_and(|d| d.fp_matched) {
            let name = &self.input.refuges[refuge].name;
            t.push_str(&format!(
                " This device's fingerprint matched, so its seed is right. If it says the policy is too large or not supported, this device type cannot hold {name}: register {name} on another type of device."
            ));
        }
        t
    }

    /// The answer to the phone wallet's question: the account that matched (`Some(86)`), or
    /// `None` for "None of these". Returns the line shown.
    pub fn answer_phone(&mut self, account: Option<u16>) -> String {
        match account {
            Some(a) => {
                let label = format!("BIP {a}");
                self.record.phone = format!("matched {label}");
                super::texts::w2_w_04(&label)
            }
            None => super::texts::W2_W_05.to_owned(),
        }
    }

    /// The Test receive and spend screen.
    pub fn test_screen(&self) -> TestScreen {
        let title = "Test receive and spend".to_owned();
        let lifted = (0..self.input.refuges.len()).find(|k| self.limit_lifted(*k));
        let Some(k) = lifted else {
            return TestScreen {
                title,
                text: "Available once the registered devices can spend from a refuge. Register them first.".to_owned(),
                buttons: strings(&["Skip"]),
            };
        };
        if !(self.input.connected || self.record.node == "done") {
            return TestScreen {
                title,
                text: "Connect a node first.".to_owned(),
                buttons: strings(&["Connect your node", "Skip"]),
            };
        }
        let mut text = format!(
            "Send a small amount to {}'s first address from another wallet, then spend it back with your signing devices: that checks the whole way before a real deposit.",
            self.input.refuges[k].name
        );
        if self.input.network != "main" {
            text.push_str(&format!(
                " On {}, get test coins from a faucet.",
                self.input.network
            ));
        }
        TestScreen {
            title,
            text,
            buttons: strings(&["Open Receive", "Open Send", "Done", "Skip"]),
        }
    }

    /// The finish; the button works when the result's import is accepted.
    pub fn finish_screen(&self, import_accepted: bool) -> FinishScreen {
        FinishScreen {
            button: super::texts::OPEN_YOUR_REFUGIUM.to_owned(),
            ready_note: super::texts::READY_TITLE.to_owned(),
            enabled: import_accepted,
        }
    }
}

/// `a`, `a and b`, `a, b and c`.
fn join_and(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}
