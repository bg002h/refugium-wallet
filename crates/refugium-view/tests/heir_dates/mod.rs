//! Random Refugiums whose heirs each have a wait, a block or a date of their own, worked out here
//! from the consensus rules alone, and what the wallet's screens say of a coin in one. Shared by the
//! logic row and the regtest row, which asks Bitcoin Core the same question.
//!
//! - `after(H)` is final in block H + 1: open at the tip H (BIP 65, nLockTime);
//! - `after(T)` once the median time past is above T (BIP 113);
//! - `older(n)` lets a spend of a coin confirmed in block h into block h + n (BIP 68): the wallet calls
//!   the coin open once that block is there, one block after Core first takes the spend.
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

use refugium_view::balance::FirstEpoch;
use refugium_view::dashboard::format::{Dating, Tip};
use refugium_view::dashboard::grid::{Grid, GridCoin, GridRead, GridWallet, Tag, date_unix};
use refugium_view::epoch::{EpochValues, LEAD_DAYS};
use refugium_view::wallet::{Coin, WalletInput, WalletScreen, wallet_screen};

pub const DAY: u64 = 86_400;

pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    pub fn pick(&mut self, from: u64, to: u64) -> u64 {
        from + self.below(to - from)
    }
}

/// One heir's locks: a block or a date (never both, miniscript refuses that), a wait, or a wait with
/// either.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Heir {
    pub height: Option<u64>,
    /// Midnight UTC, as Create makes it.
    pub date: Option<u64>,
    pub wait: Option<u64>,
}

/// The tip a screen is read at, and the coin's confirmations.
#[derive(Clone, Copy, Debug)]
pub struct At {
    pub blocks: u64,
    pub mediantime: u64,
    pub confirmations: u64,
}

pub fn ymd(t: u64) -> String {
    chrono::DateTime::from_timestamp(i64::try_from(t).unwrap(), 0)
        .unwrap()
        .format("%Y-%m-%d")
        .to_string()
}

impl Heir {
    /// Seconds until this heir can spend the coin, a block counted as 600; none is now.
    pub fn left(&self, at: At) -> u64 {
        let height = self.height.map_or(0, |h| h.saturating_sub(at.blocks) * 600);
        let wait = self
            .wait
            .map_or(0, |n| (n + 1).saturating_sub(at.confirmations) * 600);
        let date = self
            .date
            .map_or(0, |t| (t + 1).saturating_sub(at.mediantime));
        height.max(wait).max(date)
    }

    fn text(&self, i: usize) -> String {
        let from = self
            .height
            .map(|h| format!("from height {h}"))
            .or_else(|| self.date.map(|t| format!("from {}", ymd(t))));
        let wait = self
            .wait
            .map(|n| format!("each UTXO's confirmation + {n} blocks"));
        let locks: Vec<String> = from.into_iter().chain(wait).collect();
        format!("@{} {}", i + 1, locks.join(" and "))
    }
}

/// The label of the main wallet of epoch 0, in mr's words.
pub fn label(heirs: &[Heir]) -> String {
    let paths: Vec<String> = heirs.iter().enumerate().map(|(i, h)| h.text(i)).collect();
    format!(
        "member (0, 0) [card 0af3092e]: chain 0, change chain 1; @0 any time; {}; shape 0 (id 41a87051)",
        paths.join("; ")
    )
}

/// What the screens say of one coin.
pub struct Said {
    pub tag: Option<Tag>,
    pub first: Option<i64>,
    pub hover: Vec<String>,
    pub reading: Vec<String>,
    pub page: WalletScreen,
}

/// mr's epoch values of a Refugium with one epoch looked at: the first epoch no lock of which is
/// reached, now (`o`) and at the lead (`d`).
fn epochs(heirs: &[Heir], at: At) -> EpochValues {
    let first = |blocks: u64, seconds: u64| {
        let clear = |h: &Heir| {
            h.height.is_none_or(|h| h >= at.blocks + blocks)
                && h.date.is_none_or(|t| t >= at.mediantime + seconds)
        };
        FirstEpoch::Epoch(u64::from(!heirs.iter().all(clear)))
    };
    let lead = u64::from(LEAD_DAYS);
    let anchor = heirs.iter().filter_map(|h| h.date).min();
    EpochValues {
        blocks: at.blocks,
        mediantime: at.mediantime,
        d: vec![first(lead * 144, lead * DAY)],
        o: vec![first(0, 0)],
        limit: vec![None],
        time_axis: vec![anchor.map(|t| (i64::try_from(t).unwrap(), 31_536_000))],
    }
}

pub fn said(heirs: &[Heir], at: At) -> Said {
    let label = label(heirs);
    let epochs = epochs(heirs, at);
    let (kind, date_passed) = (epochs.kind(0, 0), epochs.date_passed(0, 0));
    let d = epochs.d[0].clone();
    let time = Some(at.mediantime.saturating_sub(600 * at.confirmations));
    let read = GridRead {
        refuges: vec!["Savings".into()],
        wallets: vec![GridWallet {
            descriptor: String::new(),
            k: 0,
            e: 0,
            s: 0,
            label: label.clone(),
            coins: vec![GridCoin {
                before: None,
                sats: 100_000,
                confirmations: at.confirmations,
                txid: "ab".repeat(32),
                vout: 0,
                time,
            }],
        }],
        epochs,
        set_id: String::new(),
        complete: true,
        roles_known: true,
    };
    let grid = Grid::build(&read);
    let tip = Tip {
        height: i64::try_from(at.blocks).unwrap(),
        time: i64::try_from(at.mediantime).unwrap(),
    };
    let text = grid.cell_text(0, 0, Dating::Live(tip)).unwrap();
    let cell = grid.cell(0, 0).unwrap();
    let page = wallet_screen(&WalletInput {
        descriptor: "",
        refuge: "Savings",
        e: 0,
        label: &label,
        roles_known: true,
        coins: &[Coin {
            before: None,
            sats: 100_000,
            confirmations: at.confirmations,
            block_time: time,
            change: false,
            from_me: None,
        }],
        blocks: at.blocks,
        mediantime: at.mediantime,
        kind,
        d: &d,
        move_target: true,
        date_passed,
    });
    Said {
        tag: cell.tag,
        first: cell.first.map(|f| f.l),
        hover: text.hover,
        reading: text.reading,
        page,
    }
}

/// Seconds from the tip to the earliest opening `text` names, an estimate between two dates left
/// out; a line whose locks must all be behind counts by its last one. None when it names none.
pub fn earliest(text: &str, at: At) -> Option<u64> {
    let mut found = vec![];
    // The estimate's two dates are the block's own.
    let mut plain = String::new();
    for (i, piece) in text.split("estimated between ").enumerate() {
        plain.push_str(if i == 0 { piece } else { &piece[25..] });
    }
    for word in plain.split([' ', '(', ')', ';']) {
        let word = word.trim_end_matches(['.', ',', ':']);
        if word.len() == 10 && word.as_bytes()[4] == b'-' && word.as_bytes()[7] == b'-' {
            let t = u64::try_from(date_unix(word).unwrap()).unwrap();
            found.push((t + 1).saturating_sub(at.mediantime));
        }
    }
    for piece in plain.split("block ").skip(1) {
        let digits: String = piece
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == ',')
            .filter(char::is_ascii_digit)
            .collect();
        if let Ok(h) = digits.parse::<u64>() {
            found.push(h.saturating_sub(at.blocks) * 600);
        }
    }
    // "still have N blocks (…) left on their own wait".
    if let Some(n) = plain.split("still have ").nth(1) {
        let digits: String = n
            .split(' ')
            .next()
            .unwrap()
            .chars()
            .filter(char::is_ascii_digit)
            .collect();
        found.push(digits.parse::<u64>().unwrap() * 600);
    }
    if text.contains("whichever comes later") {
        found.into_iter().max()
    } else {
        found.into_iter().min()
    }
}

/// Every way the screens' words differ from `open`, whether some heir can spend the coin now, or
/// name its opening later than it is.
pub fn wrong(heirs: &[Heir], at: At, open: bool, said: &Said) -> Vec<String> {
    let mut v = vec![];
    let tagged = said.tag == Some(Tag::OpenToHeir);
    if tagged != open {
        v.push(format!("the cell's tag {:?}, open {open}", said.tag));
    }
    let row = &said.page.activity[0].opens;
    if open != (row == "open" || row.ends_with(", reached")) {
        v.push(format!("the coin's row {row:?}, open {open}"));
    }
    if !open {
        let left = heirs.iter().map(|h| h.left(at)).min().unwrap();
        // Inside the lead the cell asks for something; an estimate a day off is let pass.
        let warned = matches!(said.tag, Some(Tag::MoveSoon | Tag::RefreshSoon));
        if left < (u64::from(LEAD_DAYS) - 1) * DAY && !warned {
            v.push(format!("the cell's tag {:?} with {left} s left", said.tag));
        }
        // Two cases stand by design/SPEC_grid.md: an epoch inside the lead by one heir's own block or
        // date says Move soon (T-GR-23), and heirs who all wait for a date are given the first date
        // with the shortest wait, which is never later than the truth.
        let every_date = heirs.iter().all(|h| h.date.is_some());
        let every_wait = heirs.iter().all(|h| h.wait.is_some());
        if said.tag == Some(Tag::MoveSoon)
            && left > (u64::from(LEAD_DAYS) + 3) * DAY
            && every_wait
            && !every_date
        {
            v.push(format!("the cell says Move soon with {left} s left"));
        }
        let note = said.page.note.as_ref().map(|n| n.body.as_str());
        if let Some(n) = note.and_then(|n| earliest(n, at))
            && n + n / 10 + 3 * DAY < left
        {
            v.push(format!(
                "the note names {n} s, the truth is {left} s: {note:?}"
            ));
        }
        let hover = said.hover.join("\n");
        let card = said.page.card.join("\n");
        for (place, text) in [("hover", &hover), ("card", &card), ("row", row)] {
            let named = text.lines().filter_map(|l| earliest(l, at)).min();
            if named.is_some_and(|n| n > left) {
                v.push(format!(
                    "the {place} names {named:?} s, the truth is {left} s: {text}"
                ));
            }
            // Too early by more than a tenth and three days: a warning where all is well.
            if let Some(n) = named.filter(|n| !every_date && n + n / 10 + 3 * DAY < left) {
                v.push(format!(
                    "the {place} names {n} s, too early, the truth is {left} s: {text}"
                ));
            }
            if named.is_none() && place != "row" {
                v.push(format!("the {place} names no opening: {text}"));
            }
        }
    }
    v
}
