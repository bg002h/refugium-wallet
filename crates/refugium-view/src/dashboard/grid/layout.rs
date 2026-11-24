//! The grid's time line as numbers (GR-3, GR-5.1, GR-5.5, GR-13.1): the window's left edge, the
//! scale, ticks, cell placement, leaders, rail marks and the footer's epoch cells. No pixels are
//! drawn here; the screen draws these numbers.

use super::texts::{fill, t};
use super::{Cell, Grid, Row, Tag};
use crate::balance::{FirstEpoch, sbtc};
use crate::dashboard::format::block;

/// One cell pitch in px (GR-3.4).
pub const PITCH: f64 = 131.0;
/// A cell's width in px (GR-5.1).
pub const CELL_W: f64 = 124.0;

/// What a rail mark is (GR-5.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkKind {
    /// The amber X: Open to heir, Move soon, Refresh soon.
    X,
    /// The ice dot: Funded.
    IceDot,
    /// The dim dot: an empty date cell at its date.
    DimDot,
    /// The dashed dot: where a deposit made now would open.
    DashedDot,
}

/// A mark on the row rail.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub kind: MarkKind,
    /// Its x in px from the window's left edge.
    pub x: f64,
}

/// One drawn cell's place.
#[derive(Clone, Debug, PartialEq)]
pub struct CellLayout {
    pub k: usize,
    pub e: u64,
    /// The x of its ideal centre (GR-5.1), px from the left edge.
    pub ideal_x: f64,
    /// Its left edge after the placement rule.
    pub x: f64,
    pub mark: Option<Mark>,
    /// A leader joins the cell's top centre to its mark.
    pub leader: bool,
}

/// A tick on the axis row.
#[derive(Clone, Debug, PartialEq)]
pub struct Tick {
    /// Its number, 1 for the first tick after the tip.
    pub n: u32,
    pub x: f64,
    /// "+n yr" on the multiples of the thinning step.
    pub label: Option<String>,
}

/// A footer epoch cell (GR-13.1).
#[derive(Clone, Debug, PartialEq)]
pub struct FooterCell {
    pub e: u64,
    pub x: f64,
    pub width: f64,
    pub sum: u64,
    /// The sum of this epoch's Open to heir cells; shown when any cell is Open to heir.
    pub open_sum: Option<u64>,
}

/// The grid's numbers for one read and one window choice.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    /// The window's left edge, a block height.
    pub edge: f64,
    /// The scale's P, in blocks.
    pub p: i64,
    /// px per block.
    pub scale: f64,
    /// The tick spacing in px.
    pub tau: f64,
    /// The label thinning step k.
    pub step: u32,
    /// The today line's x; none when the tip lies left of the edge.
    pub tip_x: Option<f64>,
    /// How many epoch indices lie before the default window.
    pub earlier: usize,
    /// T-GR-03, T-GR-27 or T-GR-05; none when nothing lies earlier.
    pub earlier_button: Option<String>,
    /// T-GR-02 or T-GR-04.
    pub subtitle: String,
    /// T-GR-07 and T-GR-08; none when the today line is not drawn.
    pub today: Option<(String, String)>,
    /// T-GR-10.
    pub total_chip: String,
    pub cells: Vec<CellLayout>,
    /// The track's extent in px: 16 px past the rightmost cell.
    pub extent: f64,
    /// The larger of the extent and the footer's cells' total.
    pub scroll_width: f64,
    pub ticks: Vec<Tick>,
    pub footer: Vec<FooterCell>,
}

impl Layout {
    /// The placed cell (k, e), when it is drawn.
    pub fn cell(&self, k: usize, e: u64) -> Option<&CellLayout> {
        self.cells.iter().find(|c| c.k == k && c.e == e)
    }

    /// The epochs drawn in row k, in order.
    pub fn drawn(&self, k: usize) -> Vec<u64> {
        self.cells
            .iter()
            .filter(|c| c.k == k)
            .map(|c| c.e)
            .collect()
    }
}

/// The label thinning step k for tick spacing `tau` px (GR-3.4).
pub fn tick_step(tau: f64) -> u32 {
    [1u32, 2, 5, 10, 20, 50]
        .into_iter()
        .find(|k| f64::from(*k) * tau >= 68.0)
        .unwrap_or(50)
}

/// Ticks are drawn at least across the track of a 960 px window (GR-14.4).
pub const TRACK_MIN: f64 = 644.0;
/// The ticks' fixed spacing in blocks (GR-3.4).
pub const TICK_BLOCKS: f64 = 52_560.0;
/// The window's left edge before the first funded epoch, in pitches (GR-3.3).
const EDGE_PITCHES: f64 = 0.875;
/// The default P when no refuge has a delta.
const DEFAULT_P: i64 = 52_560;
/// The half of a cell (centred on its ideal x).
const HALF: f64 = 62.0;
/// The least gap between two cells of a row: 7 px, the gap a yearly row keeps at one pitch
/// (GR-21 item 3). GR-5.1's "plus 8 px" would push every cell of a yearly row 1 px off its date
/// and cascade (decided in the build, logged in the report).
const MIN_GAP: f64 = 7.0;
/// The track's room past the rightmost cell.
const TRACK_PAD: f64 = 16.0;

fn date_h(c: &Cell) -> Option<f64> {
    c.epoch_date
        .map(|h| h as f64)
        .or_else(|| c.calendar.as_ref().map(|c| c.hp as f64))
}

impl Grid {
    /// The layout of the read; `show_earlier` is T-GR-03 pressed.
    pub fn layout(&self, show_earlier: bool) -> Layout {
        let tip = self.blocks as f64;
        let p = self
            .rows
            .iter()
            .filter_map(|r| r.delta)
            .filter(|d| *d > 0)
            .min()
            .unwrap_or(DEFAULT_P);
        let scale = PITCH / p as f64;
        let tau = PITCH * TICK_BLOCKS / p as f64;
        let step = tick_step(tau);
        // The window's left edge.
        let funded: Vec<f64> = self
            .rows
            .iter()
            .flat_map(|r| r.cells.iter())
            .filter(|c| c.funded)
            .map(|c| {
                c.calendar
                    .as_ref()
                    .map(|c| c.hp as f64)
                    .or_else(|| c.first.map(|f| f.f as f64))
                    .unwrap_or(tip)
            })
            .collect();
        let any_funded = !funded.is_empty();
        let first = funded.iter().copied().fold(f64::INFINITY, f64::min);
        let edge0 = if any_funded { first } else { tip } - EDGE_PITCHES * p as f64;
        // The epochs each row draws: to X + 1, never past its last member.
        let range: Vec<(usize, u64)> = self
            .rows
            .iter()
            .map(|r| {
                let d = match r.d {
                    FirstEpoch::Epoch(x) => x,
                    _ => 0,
                };
                let last = r
                    .cells
                    .iter()
                    .filter(|c| c.funded)
                    .map(|c| c.e)
                    .max()
                    .unwrap_or(0);
                (r.k, d.max(last) + 1)
            })
            .collect();
        let allowed = |r: &Row| -> Vec<Cell> {
            let upto = range.iter().find(|(k, _)| *k == r.k).map_or(0, |(_, u)| *u);
            r.cells.iter().filter(|c| c.e <= upto).cloned().collect()
        };
        let mut earlier_set: Vec<u64> = vec![];
        for r in &self.rows {
            for c in allowed(r) {
                if date_h(&c).is_some_and(|h| h < edge0) {
                    earlier_set.push(c.e);
                }
            }
        }
        earlier_set.sort_unstable();
        earlier_set.dedup();
        let earlier = earlier_set.len();
        let edge = if show_earlier {
            // Q24: 0.875 pitch before Origin's date, the default start's rule, so Origin's tag and
            // amount are not clipped.
            self.rows
                .iter()
                .filter_map(|r| r.cells.iter().find(|c| c.e == 0).and_then(date_h))
                .map(|h| h - EDGE_PITCHES * p as f64)
                .fold(edge0, f64::min)
        } else {
            edge0
        };
        let tip_x = (tip >= edge).then_some((tip - edge) * scale);
        // Placement.
        let mut cells = vec![];
        for r in &self.rows {
            let mut prev_ideal = EDGE_PITCHES * PITCH - PITCH;
            let mut prev_right = f64::NEG_INFINITY;
            for c in allowed(r)
                .into_iter()
                .filter(|c| date_h(c).is_none_or(|h| h >= edge))
            {
                let n = c
                    .reading
                    .as_ref()
                    .and_then(|r| r.wait_blocks)
                    .map(|n| n as f64);
                let unconfirmed_only = c.funded && c.first.is_none() && c.unconfirmed == c.amount;
                let ideal_h = date_h(&c)
                    .or_else(|| c.first.map(|f| f.f as f64))
                    .or_else(|| {
                        (unconfirmed_only || (!c.funded && !c.no_opening))
                            .then(|| n.map(|n| tip + n))
                            .flatten()
                    });
                let ideal_x = ideal_h.map_or(prev_ideal + PITCH, |h| (h - edge) * scale);
                let x = (ideal_x - HALF).max(prev_right + MIN_GAP);
                prev_ideal = ideal_x;
                prev_right = x + CELL_W;
                let mark = mark_of(r, &c, tip, edge, scale);
                let leader = mark.as_ref().is_some_and(|m| (x + HALF - m.x).abs() > 1.0);
                cells.push(CellLayout {
                    k: r.k,
                    e: c.e,
                    ideal_x,
                    x,
                    mark,
                    leader,
                });
            }
        }
        let extent = cells
            .iter()
            .map(|c| c.x + CELL_W)
            .fold(None, |m: Option<f64>, v| Some(m.map_or(v, |m| m.max(v))))
            .map_or(0.0, |r| r + TRACK_PAD);
        // The footer's epoch cells.
        let mut epochs: Vec<u64> = cells.iter().map(|c| c.e).collect();
        epochs.sort_unstable();
        epochs.dedup();
        let footer: Vec<FooterCell> = epochs
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let at: Vec<&Cell> = self
                    .rows
                    .iter()
                    .filter_map(|r| r.cells.iter().find(|c| c.e == *e))
                    .collect();
                let open: Vec<&&Cell> = at
                    .iter()
                    .filter(|c| c.tag == Some(Tag::OpenToHeir))
                    .collect();
                FooterCell {
                    e: *e,
                    x: i as f64 * PITCH,
                    width: PITCH,
                    sum: at.iter().fold(0u64, |t, c| t.saturating_add(c.amount)),
                    open_sum: (!open.is_empty())
                        .then(|| open.iter().fold(0u64, |t, c| t.saturating_add(c.amount))),
                }
            })
            .collect();
        let footer_total = footer.len() as f64 * PITCH;
        let reach = extent.max(TRACK_MIN);
        let mut ticks = vec![];
        for n in 1u32..=400 {
            let x = (tip + f64::from(n) * TICK_BLOCKS - edge) * scale;
            if x > reach {
                break;
            }
            if x < 0.0 {
                continue;
            }
            ticks.push(Tick {
                n,
                x,
                label: (n % step == 0).then(|| fill("T-GR-09", &[("<TICK>", &n.to_string())])),
            });
        }
        let total: u64 = self
            .rows
            .iter()
            .fold(0u64, |t, r| t.saturating_add(r.total));
        Layout {
            edge,
            p,
            scale,
            tau,
            step,
            tip_x,
            earlier,
            earlier_button: match (earlier, show_earlier) {
                (0, _) => None,
                (_, true) => Some(t("T-GR-05").to_owned()),
                (1, false) => Some(t("T-GR-27").to_owned()),
                (n, false) => Some(fill("T-GR-03", &[("<N EARLIER>", &n.to_string())])),
            },
            subtitle: t(if any_funded { "T-GR-02" } else { "T-GR-04" }).to_owned(),
            today: tip_x.map(|_| {
                (
                    t("T-GR-07").to_owned(),
                    fill(
                        "T-GR-08",
                        &[(
                            "<TIP>",
                            &block(i64::try_from(self.blocks).unwrap_or(i64::MAX)),
                        )],
                    ),
                )
            }),
            total_chip: fill("T-GR-10", &[("<TOTAL>", &sbtc(total))]),
            cells,
            extent,
            scroll_width: extent.max(footer_total),
            ticks,
            footer,
        }
    }
}

/// The rail mark of a cell (GR-5.5).
fn mark_of(r: &Row, c: &Cell, tip: f64, edge: f64, scale: f64) -> Option<Mark> {
    if r.refused || c.kind.is_none() || c.calendar.is_some() || c.no_opening {
        return None;
    }
    let x = |h: f64| (h - edge) * scale;
    let reading = c.reading.as_ref()?;
    if c.funded {
        let f = c.first?;
        let kind = match c.tag? {
            Tag::OpenToHeir | Tag::MoveSoon | Tag::RefreshSoon => MarkKind::X,
            Tag::Funded => MarkKind::IceDot,
            Tag::Empty => return None,
        };
        return Some(Mark {
            kind,
            x: x(f.f as f64),
        });
    }
    if !reading.is_wait {
        return Some(Mark {
            kind: MarkKind::DimDot,
            x: x(c.epoch_date? as f64),
        });
    }
    if r.d == FirstEpoch::Epoch(c.e) {
        let n = reading.wait_blocks? as f64;
        let h = c.epoch_date.map_or(tip + n, |h| (tip + n).min(h as f64));
        return Some(Mark {
            kind: MarkKind::DashedDot,
            x: x(h),
        });
    }
    None
}
