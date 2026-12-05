//! Edge indicators (Brian 2026-12-04): epochs stay in time order, so an epoch whose
//! coins carry a warning (Refresh soon, Move soon, Open to heir) can lie off screen in
//! a presentation that scrolls, pages or clips. The indicator names the soonest such
//! epoch on the side where it lies and counts the others; pressing it brings that epoch
//! into view. Pure: the columns and the visible range come in, the indicators come out.

/// One epoch column (or cell) as the indicator sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    /// "Epoch XII".
    pub title: String,
    /// The warning, if the column's coins have one.
    pub warn: Option<Warn>,
}

/// A column's warning: when the earliest heir path opens and what to say of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Warn {
    /// Blocks from the tip to the earliest deadline (at most 0 once past due); the
    /// soonest warning has the smallest.
    pub left: i64,
    /// "Heir 1 alone can spend in 18,998 blocks (118 to 147 days)".
    pub text: String,
}

/// The side of the visible range an indicator sits on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Earlier epochs.
    Left,
    /// Later epochs.
    Right,
}

/// One edge indicator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edge {
    /// Its side.
    pub side: Side,
    /// The index of the soonest warned column hidden on that side.
    pub index: usize,
    /// The words: "Epoch XII → Heir 1 alone can spend in ... (and 2 more)".
    pub text: String,
    /// How many warned columns are hidden on that side.
    pub count: usize,
}

/// The indicators for the columns outside `first..=last` (the visible range, by
/// index). A side with no hidden warned column has none.
pub fn edges(cols: &[Column], first: usize, last: usize) -> (Option<Edge>, Option<Edge>) {
    edges_where(cols, |i| {
        if i < first {
            Some(Side::Left)
        } else if i > last {
            Some(Side::Right)
        } else {
            None
        }
    })
}

/// The indicators when `hidden(i)` says which side column `i` is hidden on (None when
/// it shows): for a presentation whose visible set is not a run of indexes (a grid whose
/// cells sit at their own places).
pub fn edges_where(
    cols: &[Column],
    hidden: impl Fn(usize) -> Option<Side>,
) -> (Option<Edge>, Option<Edge>) {
    let side = |side: Side| -> Option<Edge> {
        let mut best: Option<(usize, i64)> = None;
        let mut count = 0;
        for (i, c) in cols.iter().enumerate() {
            let Some(w) = c.warn.as_ref() else { continue };
            if hidden(i) != Some(side) {
                continue;
            }
            count += 1;
            // Earlier wins a tie, so the order of the epochs decides.
            if best.is_none_or(|(_, l)| w.left < l) {
                best = Some((i, w.left));
            }
        }
        let (index, _) = best?;
        let (title, text) = cols
            .get(index)
            .and_then(|c| c.warn.as_ref().map(|w| (c.title.as_str(), w.text.as_str())))?;
        Some(Edge {
            side,
            index,
            text: super::texts::edge_text(side, title, text, count - 1),
            count,
        })
    };
    (side(Side::Left), side(Side::Right))
}
