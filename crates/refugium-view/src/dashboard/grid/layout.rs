//! The grid's time line as numbers (GR-3, GR-5.1, GR-5.5, GR-13.1): the window's left edge, the
//! scale, ticks, cell placement, leaders, rail marks and the footer's epoch cells. No pixels are
//! drawn here; the screen draws these numbers.

use super::Grid;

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
pub fn tick_step(_tau: f64) -> u32 {
    0
}

impl Grid {
    /// The layout of the read; `show_earlier` is T-GR-03 pressed.
    pub fn layout(&self, _show_earlier: bool) -> Layout {
        Layout::default()
    }
}
