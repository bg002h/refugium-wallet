//! The Open walk (spec 3.3.2 to 3.3.7, 4.8): what Create shows after the sitting's result is
//! taken: Connect your node (OP-1), Signing devices (OP-2) with its per-seed screens, the phone
//! wallet (OP-4), Test receive and spend (OP-5) and the finish. The counting rule (3.3.4) is
//! here, pure: it takes the card's refuges and their paths as given and keeps its answers in
//! the walk record (4.8).

use std::collections::BTreeSet;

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
}

/// One spending path of a refuge at its current epoch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalkPath {
    /// What signs it (`Evaluator::member_key_sets`).
    pub quorum: Quorum,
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

/// The walk.
#[derive(Clone, Debug)]
pub struct Walk {
    input: WalkInput,
    record: WalkRecord,
}

impl WalkRecord {
    /// A record at the start of the walk.
    pub fn new() -> WalkRecord {
        unimplemented!()
    }

    /// The record's bytes (UTF-8 JSON).
    pub fn to_bytes(&self) -> Vec<u8> {
        unimplemented!()
    }

    /// The record from its bytes; `None` when they are not a record.
    pub fn from_bytes(_bytes: &[u8]) -> Option<WalkRecord> {
        unimplemented!()
    }
}

impl Default for WalkRecord {
    fn default() -> Self {
        WalkRecord::new()
    }
}

impl Walk {
    /// The walk at its start.
    pub fn new(input: WalkInput) -> Walk {
        Walk {
            input,
            record: WalkRecord::new(),
        }
    }

    /// The walk resumed from a kept record.
    pub fn resume(input: WalkInput, record: WalkRecord) -> Walk {
        Walk { input, record }
    }

    /// The record to keep.
    pub fn record(&self) -> &WalkRecord {
        &self.record
    }

    /// The screens, in order: no node screen when mr-gui is connected, no phone screen without a
    /// phone wallet.
    pub fn screens(&self) -> Vec<Screen> {
        unimplemented!()
    }

    /// The screen the walk is at (the resume point).
    pub fn screen(&self) -> Screen {
        unimplemented!()
    }

    /// "Next" or "Done" on the screen: marks it done and moves on.
    pub fn done(&mut self) {
        unimplemented!()
    }

    /// "Skip" or "Skip for now" on the screen: marks it skipped and moves on.
    pub fn skip(&mut self) {
        unimplemented!()
    }

    /// The node screen's title and buttons; `None` when mr-gui is connected.
    pub fn node_screen(&self) -> Option<(String, Vec<String>)> {
        unimplemented!()
    }

    /// OP-2's intro.
    pub fn devices_intro(&self) -> String {
        unimplemented!()
    }

    /// The Signing devices rows, one per seed letter of the card, roots and the phone wallet
    /// excluded.
    pub fn device_rows(&self) -> Vec<DeviceRow> {
        unimplemented!()
    }

    /// One seed's screens in order; a `register_only` seed has no OP-LOAD.
    pub fn seed_screens(&self, _letter: char, _register_only: bool) -> Vec<SeedScreen> {
        unimplemented!()
    }

    /// The text of a seed screen.
    pub fn seed_text(&self, _screen: SeedScreen) -> String {
        unimplemented!()
    }

    /// The buttons of a seed screen.
    pub fn seed_buttons(&self, _screen: SeedScreen) -> Vec<String> {
        unimplemented!()
    }

    /// The answer to OP-FP. Returns the text shown after it, when there is one.
    pub fn answer_fp(&mut self, _letter: char, _matched: bool) -> Option<String> {
        unimplemented!()
    }

    /// The answer to OP-ADDR for refuge `refuge`; returns the text shown after it (`None` when the
    /// seed's fingerprint did not match: nothing is shown and nothing counts).
    pub fn answer_addr(&mut self, _letter: char, _refuge: usize, _matched: bool) -> Option<String> {
        unimplemented!()
    }

    /// "This device no longer holds seed <L>": clears every count of the seed.
    pub fn clear_device(&mut self, _letter: char) {
        unimplemented!()
    }

    /// Seed `letter` is counted for the refuge at its current epoch.
    pub fn is_counted(&self, _letter: char, _refuge: usize) -> bool {
        unimplemented!()
    }

    /// Some path of the refuge counts: its limit lifts.
    pub fn limit_lifted(&self, _refuge: usize) -> bool {
        unimplemented!()
    }

    /// `<needed>` letters: the smallest set of uncounted seeds that would make a path count.
    pub fn needed(&self, _refuge: usize, _only_unlocked: bool) -> Vec<char> {
        unimplemented!()
    }

    /// `<needed>` written "seed <L> (<person>)", joined by ", " and " and ".
    pub fn needed_text(&self, _letters: &[char]) -> String {
        unimplemented!()
    }

    /// OP-RCV-HOT's text, when every path of the refuge needs the phone wallet's key.
    pub fn receive_hot_text(&self, _refuge: usize) -> Option<String> {
        unimplemented!()
    }

    /// The phone wallet screen; `None` when the card has no phone wallet. `accounts` are the
    /// four rows (`BIP <n>: <first address>`).
    pub fn phone_screen(&self, _accounts: &[String]) -> Option<PhoneScreen> {
        unimplemented!()
    }

    /// T-CE-23 and the fingerprint sentence, after "The device refused it" for a seed whose
    /// fingerprint matched.
    pub fn reg_refused_text(&self, _letter: char, _refuge: usize) -> String {
        unimplemented!()
    }

    /// The answer to the phone wallet's question: the account that matched (`Some(86)`), or
    /// `None` for "None of these". Returns the line shown.
    pub fn answer_phone(&mut self, _account: Option<u16>) -> String {
        unimplemented!()
    }

    /// The Test receive and spend screen.
    pub fn test_screen(&self) -> TestScreen {
        unimplemented!()
    }

    /// The finish; the button works when the result's import is accepted.
    pub fn finish_screen(&self, _import_accepted: bool) -> FinishScreen {
        unimplemented!()
    }
}

#[allow(dead_code)]
fn _unused(_: BTreeSet<u8>) {}
