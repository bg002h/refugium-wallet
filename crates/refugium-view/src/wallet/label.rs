//! Reading a wallet's receive label (SP-2, B1). mr prints one part per spending path, the parts
//! joined by `; ` and one path's locks by ` and `. A part is read by what it contains and is
//! never split at ` and ` outside parentheses. Pure; the rows are `scpp_label_*` and friends.

use mr_codec::api::WatchDescriptor;

/// One lock of a part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lock {
    /// `any time`.
    AnyTime,
    /// `each UTXO's confirmation + <n> block(s)` or `second(s)`; the range after the word is not read.
    Wait { n: u64, seconds: bool },
    /// `from height H (...)`.
    FromHeight(i64),
    /// `from YYYY-MM-DD`.
    FromDate(String),
    /// `from after the year 9999`: a `from` lock with no date.
    FromNever,
}

/// What a part is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartKind {
    /// No wait and no `from` lock.
    Open,
    /// A wait, no `from` lock.
    Wait,
    /// A `from` lock, no wait: a date part.
    Date,
    /// Both: a floored wait.
    Floored,
}

/// One part of the label (one spending path).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    /// The part's text.
    pub text: String,
    /// Its locks.
    pub locks: Vec<Lock>,
    /// What it is.
    pub kind: PartKind,
}

/// The floor of a wait wallet (every part with a wait also has a `from` lock).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Floor {
    #[default]
    None,
    /// A height floor (ordered).
    Height(i64),
    /// A calendar floor (YYYY-MM-DD).
    Calendar(String),
}

/// A label read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pub parts: Vec<Part>,
    /// A wait wallet: some part has a relative lock.
    pub is_wait: bool,
    /// N: the smallest block count; only when every relative lock counts blocks.
    pub wait_blocks: Option<u64>,
    /// `<WAIT>`.
    pub wait_words: Option<String>,
    /// Some relative lock counts seconds.
    pub seconds_wait: bool,
    /// The epoch date H: the smallest `from height` of the date parts.
    pub epoch_date: Option<i64>,
    /// The earliest calendar date among the date parts.
    pub calendar_date: Option<String>,
    /// The floor.
    pub floor: Floor,
    /// A coin's opening is one height (no date in play) and some `from height` lock is in it.
    pub ordered: bool,
}

/// Item 1 of SP-8: the subtitle's kind part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Subtitle {
    /// T-WS-01.
    WaitDated,
    /// T-WS-02.
    Wait,
    /// T-WS-03.
    Date,
    /// Nothing.
    Neither,
    /// T-WS-31.
    Floor,
}

/// The dates of a wallet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dates {
    None,
    Epoch(i64),
    Calendar(String),
    Both(i64, String),
}

/// Item 4: the card family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Card {
    Wait,
    Date,
}

/// Item 5: the deposits lead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lead {
    /// A date wallet: no deposits section.
    NoSection,
    /// T-WS-11 (with T-WS-12 or T-WS-25 when dated).
    Plain,
    /// T-WS-34.
    Ordered,
    /// T-WS-33.
    CalendarFloor,
}

/// The one case of each of SP-8 items 1, 4 and 5 (and the dates the notes of item 2 read).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Classes {
    pub subtitle: Subtitle,
    pub dates: Dates,
    pub card: Card,
    pub lead: Lead,
}

/// SP-2: the receive descriptor of wallet (k, e): label begins `member (e, 0) `, last `; ` part
/// `shape k (id ...)`, not a change chain.
pub fn wallet_descriptor(descs: &[WatchDescriptor], k: usize, e: u64) -> Option<&WatchDescriptor> {
    let _ = (descs, k, e);
    None
}

/// Read a receive label; `None` when it is not a form this reading knows.
pub fn read_label(label: &str) -> Option<Reading> {
    let _ = label;
    Some(Reading::default())
}

/// The one case of each item of the wallet screen a reading falls in.
pub fn classes(r: &Reading) -> Classes {
    let _ = r;
    Classes {
        subtitle: Subtitle::Neither,
        dates: Dates::None,
        card: Card::Date,
        lead: Lead::NoSection,
    }
}

/// `<DAYS TO DATE>` for a height date H above `blocks`.
pub fn days_to_date(h: i64, blocks: u64) -> Option<String> {
    let _ = (h, blocks);
    None
}

/// The wallet's open height at `blocks` given the confirmations of its oldest counted output
/// (`None`: no confirmed output, a coin confirmed in the next block).
pub fn wallet_open_height(
    r: &Reading,
    blocks: u64,
    oldest_confirmations: Option<u64>,
) -> Option<u64> {
    let _ = (r, blocks, oldest_confirmations);
    None
}

impl Reading {
    /// The open height of a coin first confirmed at height `h` (SP-2 A coin's opening).
    pub fn coin_open_height(&self, h: u64) -> Option<u64> {
        let _ = h;
        None
    }
}
