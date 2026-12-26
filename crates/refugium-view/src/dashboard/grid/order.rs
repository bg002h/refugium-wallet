//! The grid's row orders (design/SPEC_grid.md GR-9.1, GR-9.7, GR-9.8): Creation order, Your order,
//! Soonest to open and Largest balance, as functions of the model and the stored Your order.

use super::texts::t;
use super::{Grid, Row};

/// The active order of the rows (GR-9.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Order {
    /// T-GR-46: shape order k = 0..K-1, the default.
    #[default]
    Creation,
    /// T-GR-47: the holder's order; before the first move it equals Creation order.
    Yours,
    /// T-GR-48: each refuge's smallest F over its funded cells.
    Soonest,
    /// T-GR-49: by row total, largest first.
    Largest,
}

impl Order {
    /// The name the settings file keeps (GR-21 item 6).
    pub fn key(self) -> &'static str {
        match self {
            Order::Creation => "creation",
            Order::Yours => "yours",
            Order::Soonest => "soonest",
            Order::Largest => "largest",
        }
    }

    /// The order a settings file names; `None` for anything else.
    pub fn parse(s: &str) -> Option<Order> {
        Some(match s {
            "creation" => Order::Creation,
            "yours" => Order::Yours,
            "soonest" => Order::Soonest,
            "largest" => Order::Largest,
            _ => return None,
        })
    }

    /// The order's name in the button and the menu (T-GR-46 to T-GR-49).
    pub fn word(self) -> &'static str {
        t(match self {
            Order::Creation => "T-GR-46",
            Order::Yours => "T-GR-47",
            Order::Soonest => "T-GR-48",
            Order::Largest => "T-GR-49",
        })
    }
}

/// Where a row sorts in Soonest to open: the smallest opening position over its funded cells (a funded
/// calendar cell at its placement height Hp, a due F or an Hp at or before the tip at the tip), then
/// the refuges whose funded cells have none, then the refuges with no coins.
fn soonest_key(row: &Row, tip: i64) -> (u8, i64) {
    let mut best: Option<i64> = None;
    let mut funded = false;
    for c in row.cells.iter().filter(|c| c.funded) {
        funded = true;
        let place = c
            .first
            .map(|f| f.f)
            .or(c.at_latest)
            .map(|f| i64::try_from(f).unwrap_or(i64::MAX))
            .or_else(|| c.calendar.as_ref().map(|k| k.hp));
        // A date ahead of a wait cell's own opening places the row (`Cell::soon_date`).
        let soon = c.soon_date.as_ref().map(|d| d.hp);
        let place = match (place, soon) {
            (Some(p), Some(s)) => Some(p.min(s)),
            (p, s) => p.or(s),
        };
        if let Some(p) = place {
            let p = p.max(tip);
            best = Some(best.map_or(p, |b| b.min(p)));
        }
    }
    match (funded, best) {
        (_, Some(p)) => (0, p),
        (true, None) => (1, 0),
        (false, _) => (2, 0),
    }
}

impl Grid {
    /// The refuge numbers k in the order the rows are shown for `order`; `yours` is the stored Your order.
    /// A refuge `yours` does not list joins its end, an index it lists twice or that no refuge has is
    /// dropped (GR-9.8).
    pub fn order(&self, order: Order, yours: &[usize]) -> Vec<usize> {
        let ks: Vec<usize> = self.rows.iter().map(|r| r.k).collect();
        match order {
            Order::Creation => ks,
            Order::Yours => {
                let mut out: Vec<usize> = vec![];
                for k in yours {
                    if ks.contains(k) && !out.contains(k) {
                        out.push(*k);
                    }
                }
                for k in &ks {
                    if !out.contains(k) {
                        out.push(*k);
                    }
                }
                out
            }
            Order::Soonest => {
                let tip = i64::try_from(self.blocks).unwrap_or(i64::MAX);
                let mut v: Vec<(usize, (u8, i64))> = self
                    .rows
                    .iter()
                    .map(|r| (r.k, soonest_key(r, tip)))
                    .collect();
                v.sort_by_key(|(k, key)| (*key, *k));
                v.into_iter().map(|(k, _)| k).collect()
            }
            Order::Largest => {
                let mut v: Vec<(usize, u64)> = self.rows.iter().map(|r| (r.k, r.total)).collect();
                v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
                v.into_iter().map(|(k, _)| k).collect()
            }
        }
    }
}

/// The active order and Your order, as the screen holds them (GR-9.7).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OrderState {
    /// The active order.
    pub order: Order,
    /// Your order (refuge numbers k).
    pub yours: Vec<usize>,
}

impl OrderState {
    /// The refuge numbers in the order the rows are shown.
    pub fn shown(&self, grid: &Grid) -> Vec<usize> {
        grid.order(self.order, &self.yours)
    }

    /// Choose `order` (a choice from the menu); Your order keeps the stored list.
    pub fn choose(&mut self, order: Order) {
        self.order = order;
    }

    /// Move refuge `k` one place up or down from the rows as they are shown; the active order becomes
    /// Your order, holding the shown order with the move applied (GR-9.7). False at an end or for an
    /// unknown refuge: nothing changes.
    pub fn move_row(&mut self, grid: &Grid, k: usize, down: bool) -> bool {
        let mut rows = self.shown(grid);
        let Some(at) = rows.iter().position(|r| *r == k) else {
            return false;
        };
        let to = if down {
            at + 1
        } else {
            match at.checked_sub(1) {
                Some(t) => t,
                None => return false,
            }
        };
        if to >= rows.len() {
            return false;
        }
        rows.swap(at, to);
        self.yours = rows;
        self.order = Order::Yours;
        true
    }
}

impl OrderState {
    /// Move refuge `k` to the gap `to` (0 = above the first row, K = below the last) of the rows as they are
    /// shown (a drop, GR-9.6); the active order becomes Your order. False when the row would not move.
    pub fn move_to(&mut self, grid: &Grid, k: usize, to: usize) -> bool {
        let mut rows = self.shown(grid);
        let Some(at) = rows.iter().position(|r| *r == k) else {
            return false;
        };
        let to = to.min(rows.len());
        if to == at || to == at + 1 {
            return false;
        }
        rows.remove(at);
        rows.insert(if to > at { to - 1 } else { to }, k);
        self.yours = rows;
        self.order = Order::Yours;
        true
    }
}
