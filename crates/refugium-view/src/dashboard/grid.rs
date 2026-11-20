//! The dashboard's grid body (design/SPEC_grid.md): cells, states, texts, layout, orders and
//! banners as pure functions of the latest read (GR-21 item 11). No clock, no file, no node: the
//! read, the tip and the epoch answers come in as arguments.

#![allow(missing_docs)] // the fields are named by GR-2 and listed in the doc of their type

use crate::balance::FirstEpoch;
use crate::epoch::{EpochValues, Kind};

/// One counted output of a wallet of the grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridCoin {
    /// Its amount in satoshis.
    pub sats: u64,
    /// Its confirmations (0 = unconfirmed).
    pub confirmations: u64,
    /// Its transaction id (hex).
    pub txid: String,
    /// Its output index.
    pub vout: u32,
}

/// One receive member (e, s) of shape k, with its label and counted outputs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridWallet {
    /// The refuge's shape number.
    pub k: usize,
    /// The epoch.
    pub e: u64,
    /// The slot (0 is wallet (k, e), above 0 a hidden variant).
    pub s: usize,
    /// The member's receive label.
    pub label: String,
    /// Its counted outputs.
    pub coins: Vec<GridCoin>,
}

/// The latest read with amounts, as the grid takes it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridRead {
    /// `<R>` by shape number k.
    pub refuges: Vec<String>,
    /// Every receive member of every shape, in the export's order.
    pub wallets: Vec<GridWallet>,
    /// The tip, d(k) and o(k) of the read (SP-7).
    pub epochs: EpochValues,
}

/// The opening path of a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Path {
    /// F comes from an epoch date (also on a tie).
    Date,
    /// F comes from a wait.
    Wait,
}

/// A cell's tag (GR-5.4): one at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag {
    Empty,
    OpenToHeir,
    MoveSoon,
    RefreshSoon,
    Funded,
}

/// The first coins of a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct First {
    /// F, the smallest opening height.
    pub f: u64,
    /// L = F - blocks.
    pub l: i64,
    /// The slot of a wallet that holds a first coin.
    pub slot: usize,
    /// The opening path.
    pub path: Path,
}

/// A calendar cell's date and placement height (GR-2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Calendar {
    /// `<DATE>` as mr printed it.
    pub date: String,
    /// Hp, the placement height.
    pub hp: i64,
}

/// What a refuge's epoch axis is (GR-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    /// Epoch dates are block heights (or the refuge has none).
    Blocks,
    /// Wallet (k, 0) has a time-lock epoch date.
    TimeLock,
    /// Every part of wallet (k, 0)'s label ends ` any time`.
    NoLock,
}

/// One cell (k, e).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    pub k: usize,
    pub e: u64,
    /// Every counted output of every wallet of the cell, in satoshis.
    pub amount: u64,
    /// Of which with 0 confirmations.
    pub unconfirmed: u64,
    /// The sum of the variant wallets' (slot above 0) counted outputs.
    pub variant_amount: u64,
    /// The variant wallets holding coins.
    pub variant_count: usize,
    pub funded: bool,
    /// The cell's first coins; none for an empty cell, a calendar cell or no opening.
    pub first: Option<First>,
    /// The SP-2 kind; none when d(k) is refused.
    pub kind: Option<Kind>,
    /// The epoch date H of wallet (k, e).
    pub epoch_date: Option<i64>,
    pub calendar: Option<Calendar>,
    /// A cell with no opening (GR-5.4).
    pub no_opening: bool,
    pub tag: Option<Tag>,
    /// The opening height of a coin confirmed in the next block (`<NEW WHEN>`, GR-2), by wallet (k, e).
    pub new_opening: Option<u64>,
}

impl Cell {
    /// Due: L at most 0 (GR-2).
    pub fn due(&self) -> bool {
        self.first.is_some_and(|f| f.l <= 0)
    }

    /// Soon: 0 < L < S (GR-2).
    pub fn soon(&self) -> bool {
        self.first.is_some_and(|f| f.l > 0 && f.l < lead_blocks())
    }
}

/// S = `Lead::from_days(180).blocks`, mr's own conversion of the 180-day lead (GR-21 item 1).
pub fn lead_blocks() -> i64 {
    mr_codec::eval::Lead::from_days(crate::epoch::LEAD_DAYS).blocks
}

/// One refuge's row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub k: usize,
    pub name: String,
    pub axis: Axis,
    /// Every cell, in epoch order.
    pub cells: Vec<Cell>,
    /// The sum of the row's cell amounts over every epoch (`<ROW TOTAL>`).
    pub total: u64,
}

/// The grid model of one read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grid {
    pub rows: Vec<Row>,
    pub blocks: u64,
    pub mediantime: u64,
}

impl Grid {
    /// The cell (k, e), when the read has a member for it.
    pub fn cell(&self, k: usize, e: u64) -> Option<&Cell> {
        self.rows
            .iter()
            .find(|r| r.k == k)?
            .cells
            .iter()
            .find(|c| c.e == e)
    }

    /// Refuge k's row.
    pub fn row(&self, k: usize) -> Option<&Row> {
        self.rows.iter().find(|r| r.k == k)
    }

    /// Build the model of `read`.
    pub fn build(read: &GridRead) -> Grid {
        let _ = (read, FirstEpoch::None);
        Grid::default()
    }
}
