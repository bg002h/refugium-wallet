//! Step 1's "What changes" picture (Before / Same wallet or New wallet / After, boards D5,
//! SynthConfirm, DarkRefresh) and its Details table. Pure: drawn from the facts the action
//! already holds, plus an ESTIMATE of the network fee (the typed rate x the estimated size;
//! Brian 2026-11-21): the exact fee is step 2's.

use crate::balance::sbtc;
use crate::dashboard::format::{self, Dating, Tip, epoch_numeral, epoch_title};
use crate::dashboard::grid::lead_blocks;
use crate::epoch::Kind;
use crate::wallet::label::{Passed, Reading, date_can_come_first, read_label};

use super::ActionKind;

/// Blocks in a month as the ring counts them (52,560 blocks are 12 months).
pub const MONTH_BLOCKS: u64 = 4380;
/// The Details table's heading.
pub const DETAILS_HEADING: &str = refugium_words::variants::DETAILS;
/// Refresh's middle-box kicker (board SynthConfirm): the coins stay in this wallet.
pub const SAME_WALLET: &str = refugium_words::variants::SAME_WALLET;
/// The Before caption of coins that are open to the heirs now.
pub const OPEN_NOW: &str = "Open to your heirs now";
/// The Before caption of a wait that is nearly over.
pub const NEARLY_OVER: &str = "Wait nearly over";
/// The fee rows' value while the estimate is not known (no valid rate typed yet).
pub const FEE_LATER: &str = refugium_words::variants::FEE_LATER;

/// A tile of the picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TileView {
    /// A wait ring (else a calendar page).
    pub ring: bool,
    /// Amber (open or soon), else ice.
    pub amber: bool,
    /// The ring's filled arc in thousandths of a turn; `None` draws no arc.
    pub arc: Option<u32>,
    /// The ring's months left, or the calendar's numeral.
    pub big: String,
    /// "of N months left" (a ring).
    pub small: String,
    /// Origin's calendar page draws the shield instead of a numeral.
    pub shield: bool,
    /// An open ring's solid centre dot, as the wallet's open ring draws it (Q14): an amber ring
    /// with no arc and no figure.
    pub dot: bool,
}

/// The time line under the picture (Refresh with a running wait).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimeLine {
    /// "now ends about Feb 2036".
    pub now_ends: String,
    /// "will end about Feb 2037".
    pub will_end: String,
}

/// The picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PictureView {
    /// "Before, oldest coins" or "Before, in Origin".
    pub before_head: String,
    /// The Before tile.
    pub before: TileView,
    /// Under it.
    pub before_caption: String,
    /// "Same wallet" (Refresh) or "Into" (Move forward and the move-in).
    pub into_head: &'static str,
    /// The refuge's name.
    pub into_refuge: String,
    /// "Origin", "Epoch I".
    pub into_epoch: String,
    /// "0.35 BTC" or "1.20 + 0.05 BTC".
    pub into_amount: String,
    /// Confirmed inputs and what reaches the new epoch after its estimated fee.
    /// Present only for Move forward.
    pub transfer: Option<(String, String)>,
    /// "After, every coin" or "After, in Epoch II".
    pub after_head: String,
    /// The After tile.
    pub after: TileView,
    /// Under it.
    pub after_caption: String,
    /// The time line, when a wait is running.
    pub time_line: Option<TimeLine>,
}

/// One row of the Details table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetailRow {
    /// The left cell.
    pub label: String,
    /// The right cell; lines are joined by a newline.
    pub value: String,
}

/// What the picture and the table are drawn from.
pub struct Facts<'a> {
    /// The action.
    pub kind: ActionKind,
    /// The wallet's epoch.
    pub e: u64,
    /// The target epoch.
    pub t: u64,
    /// The refuge's name.
    pub refuge: &'a str,
    /// The source wallet's receive label.
    pub src_label: &'a str,
    /// The target wallet's receive label, when it has one.
    pub tgt_label: Option<&'a str>,
    /// The source epoch's kind.
    pub src_kind: Option<Kind>,
    /// The tip height.
    pub blocks: u64,
    /// The tip's median time.
    pub mediantime: u64,
    /// The confirmed coins' sum.
    pub confirmed: u64,
    /// How many confirmed coins.
    pub deposits: usize,
    /// The unconfirmed coins' sum.
    pub unconfirmed: u64,
    /// The oldest confirmed coin's confirmations.
    pub oldest: Option<u64>,
    /// The target wallet's coins already there (Move forward).
    pub target_existing: u64,
    /// The estimated network fee in satoshis; `None` before a valid rate is typed.
    pub fee: Option<u64>,
}

/// The months a wait of `wait` blocks is drawn as (the ring's M).
pub fn months(blocks: u64) -> u64 {
    ((blocks + MONTH_BLOCKS / 2) / MONTH_BLOCKS).max(1)
}

fn tip(f: &Facts) -> Dating {
    Dating::Live(Tip {
        height: i64::try_from(f.blocks).unwrap_or(i64::MAX),
        time: i64::try_from(f.mediantime).unwrap_or(i64::MAX),
    })
}

fn about(h: u64, f: &Facts) -> Option<String> {
    format::about_when(i64::try_from(h).ok()?, tip(f))
}

/// The clause that names the date a wait wallet's coins may open on instead, without the leading
/// comma, by the kind of floor (canvas C3d item 4, architect ruling G3-A2): a height floor reads
/// "or on <E>'s date if that comes first" (the board's text; `e` is the epoch's title), a calendar
/// floor "or on <E>'s date, <D>, if that comes first", both "or at block N or on D, if either
/// comes first"; the calendar date is never dropped. A height date equal to the opening `h`
/// already shown is left out; `None` when nothing is left (W-E7, W-E8). Both kinds with the block
/// date dropped as the opening shown stay as before, "or on D if that comes first" (ruling 2's
/// table "Both: unchanged"; SPEC_screens_plan.md:606).
fn date_clause(r: &Reading, h: u64, e: &str) -> Option<String> {
    let block = r
        .epoch_date
        .filter(|d| u64::try_from(*d).ok() != Some(h))
        .map(format::block);
    match (block, &r.calendar_date) {
        (Some(b), Some(c)) => Some(refugium_words::variants::or_at_or_on_if_either(&b, c)),
        (Some(_), None) => Some(refugium_words::variants::or_on_s_date_if_that(e)),
        // Both kinds, the block date is the opening shown: unchanged (ruling 2 "Both").
        (None, Some(c)) if r.epoch_date.is_some() => {
            Some(refugium_words::variants::or_on_if_that_comes_first(c))
        }
        (None, Some(c)) => Some(refugium_words::variants::or_on_s_date_if_that_2(e, c)),
        (None, None) => None,
    }
}

/// The new coin can first confirm in the next block. Its wait starts there.
fn new_wait_end(f: &Facts, wait: u64) -> u64 {
    f.blocks + 1 + wait
}

/// The time line under Refresh's picture (board SynthConfirm): "now ends <DATE>" the oldest coins'
/// opening while a wait runs, "ended <DATE>" (coordinator wording 2026-11-25) when they are open
/// already, and "will end <DATE>" the new wait. An ended wait can have a date here even
/// when Details has no corresponding date outside an Open epoch;
/// `None` when the new wait has no height to give or a date cannot be told.
fn time_line(
    r: &Reading,
    f: &Facts,
    wait: u64,
    open: Option<u64>,
    new_open: Option<u64>,
) -> Option<TimeLine> {
    let src_open = r.independent_path_open(f.blocks, f.mediantime);
    let now_ends = match open {
        Some(h) => refugium_words::variants::now_ends_2(&about(h, f)?),
        None if src_open => format!("ended {}", about(u64::try_from(r.epoch_date?).ok()?, f)?),
        None => format!("ended {}", about(open_now(r, f)?, f)?),
    };
    let will = new_open.or_else(|| src_open.then(|| new_wait_end(f, wait)))?;
    Some(TimeLine {
        now_ends,
        will_end: refugium_words::variants::will_end_2(&about(will, f)?),
    })
}

/// The ring's centre for `left` blocks of a `wait`-block wait (canvas Q12): "<n>" and
/// "of <M> months left", n = months left rounded up, 1 to M. One helper for both rings.
pub fn ring_centre(left: u64, wait: u64) -> (String, String) {
    let of = months(wait);
    (
        left.div_ceil(MONTH_BLOCKS).clamp(1, of).to_string(),
        refugium_words::variants::of_months_left(of),
    )
}

/// The ring of a wait still running or full again.
fn ring(left: u64, of: u64, arc: Option<u32>, amber: bool) -> TileView {
    // No arc: the open ring, an empty amber ring with the wallet's centre dot, no figure (Q12, Q14, Q15).
    let open = arc.is_none();
    TileView {
        ring: true,
        amber,
        arc,
        big: if open {
            String::new()
        } else {
            left.to_string()
        },
        small: if open {
            String::new()
        } else {
            refugium_words::variants::of_months_left_2(of)
        },
        shield: false,
        dot: open,
    }
}

fn calendar(e: u64, amber: bool) -> TileView {
    TileView {
        ring: false,
        amber,
        arc: None,
        big: epoch_numeral(e),
        small: String::new(),
        shield: e == 0,
        dot: false,
    }
}

/// The coins' opening height now (`None`: no confirmed coin or no height answer).
fn open_now(r: &Reading, f: &Facts) -> Option<u64> {
    let confirmation = f.blocks.saturating_add(1).saturating_sub(f.oldest?);
    one_opening(r, f, confirmation)
}

/// The opening height of a coin first confirmed at `confirmation`; none when an heir's date still
/// ahead can open it sooner (the caption then gives every condition).
fn one_opening(r: &Reading, f: &Facts, confirmation: u64) -> Option<u64> {
    let passed = Passed::own_day(f.mediantime).at_tip(f.blocks, f.mediantime);
    if r.date_before_height(confirmation, (f.blocks, f.mediantime), passed)
        .is_some()
    {
        return None;
    }
    r.coin_open_height_reached(confirmation, passed)
}

/// The Before tile and caption of a wait wallet's coins.
fn before_wait(r: &Reading, f: &Facts) -> Option<(TileView, String, Option<u64>)> {
    let n = r.wait_blocks?;
    let open = open_now(r, f);
    if r.independent_path_open(f.blocks, f.mediantime) || open.is_some_and(|h| h <= f.blocks) {
        return Some((ring(0, months(n), None, true), OPEN_NOW.to_owned(), None));
    }
    let Some(h) = open else {
        return Some((calendar(f.e, false), r.spending_conditions(), None));
    };
    let l = h - f.blocks;
    // A Not-before height later than the wait sets the opening (W-F8): the ring counts to it, so
    // its length is the longer of the wait and the time left, as the caption's blocks are.
    let full = n.max(l);
    let of = if l > n {
        months(full).max(l.div_ceil(MONTH_BLOCKS))
    } else {
        months(n)
    };
    let amber = i64::try_from(l).unwrap_or(i64::MAX) < lead_blocks();
    let caption = if amber {
        NEARLY_OVER.to_owned()
    } else {
        let mut s = format!("Opens in {}", wait_in(l).unwrap_or_default());
        if let Some(d) = r
            .calendar_date
            .as_ref()
            .filter(|d| date_can_come_first(d, h, (f.blocks, f.mediantime)))
        {
            s.push_str(", ");
            s.push_str(&refugium_words::variants::or_on_if_that_comes_first(d));
        }
        s
    };
    let arc = Some(
        u32::try_from((u128::from(l) * 1000 / u128::from(full.max(1))).min(1000)).unwrap_or(1000),
    );
    Some((
        ring(l.div_ceil(MONTH_BLOCKS).clamp(1, of), of, arc, amber),
        caption,
        open,
    ))
}

/// A wait of `blocks` as "N blocks (A to B days)"; `None` for no wait.
fn wait_in(blocks: u64) -> Option<String> {
    (blocks >= 1).then(|| format::wait_text(u32::try_from(blocks).unwrap_or(u32::MAX)))
}

/// The After line of a wallet read `r` whose coins start a full wait now, and its open height
/// (none when the coins are open now or the label gives no height).
fn after_line(r: &Reading, f: &Facts, e: u64) -> (String, Option<u64>) {
    if r.independent_path_open(f.blocks, f.mediantime) {
        return (OPEN_NOW.to_owned(), None);
    }
    let Some(h) = one_opening(r, f, f.blocks.saturating_add(1)) else {
        return (r.spending_conditions(), None);
    };
    let Some(wait) = wait_in(h.saturating_sub(f.blocks)) else {
        return (OPEN_NOW.to_owned(), None);
    };
    let mut s = refugium_words::variants::opens_to_your_heirs_at(format::block(h as i64));
    if let Some(a) = about(h, f) {
        s.push_str(&format!(", {a}"));
    }
    s.push_str(&refugium_words::variants::in_2(&wait));
    if let Some(c) = date_clause(r, h, &epoch_title(e)) {
        s.push_str(&format!(", {c}"));
    }
    (s, Some(h))
}

/// The After tile, its caption and its open height for coins that start a full wait now. The
/// ring is drawn from the open height as the Before ring is: a proven open path is an
/// amber ring of 0, a height inside the wait is the months to it, and only no bounding height
/// draws the full ice ring.
fn after_tile(
    r: &Reading,
    f: &Facts,
    e: u64,
    of: u64,
    wait: u64,
) -> (TileView, String, Option<u64>) {
    let (caption, open) = after_line(r, f, e);
    if caption == OPEN_NOW {
        return (ring(0, of, None, true), OPEN_NOW.to_owned(), None);
    }
    let l = open.map_or(0, |h| h.saturating_sub(f.blocks));
    if l >= 1 && l <= wait {
        let arc = u32::try_from((u128::from(l) * 1000 / u128::from(wait.max(1))).min(1000))
            .unwrap_or(1000);
        let amber = i64::try_from(l).unwrap_or(i64::MAX) < lead_blocks();
        let tile = ring(l.div_ceil(MONTH_BLOCKS).clamp(1, of), of, Some(arc), amber);
        return (tile, caption, open);
    }
    // Past the wait (a Not-before height later than it, W-F8): a full ring of the months to it.
    // (a coin confirmed in the next block opens wait + 1 blocks from now: not past the wait.)
    let of = if l > wait.saturating_add(1) {
        months(l).max(l.div_ceil(MONTH_BLOCKS))
    } else {
        of
    };
    (ring(of, of, Some(1000), false), caption, open)
}

fn amount_pair(existing: u64, moved: u64) -> String {
    if existing == 0 {
        sbtc(moved)
    } else {
        format!("{} + {}", format::amount(existing), sbtc(moved))
    }
}

/// Keep exact calendar readings distinct from the estimate for a block height.
fn date_caption(r: &Reading, dating: Dating) -> String {
    let mut caption = r.epoch_date.map_or_else(String::new, |h| {
        let mut value = refugium_words::variants::opens_to_your_heirs_at_2(format::block(h));
        if let Some(a) = format::about_when(h, dating) {
            value.push_str(&format!(", {a}"));
        }
        value
    });
    if let Some(date) = &r.calendar_date {
        if !caption.is_empty() {
            caption.push('\n');
        }
        caption.push_str(&refugium_words::variants::calendar_date_2(date));
    }
    caption
}

/// The After tile and caption of a coin moved into the target wallet `f.t`, read from its label:
/// a wait wallet's coins start a full wait now; a date wallet shows its date.
fn target_after(f: &Facts, e: u64) -> (TileView, String) {
    let rt = f.tgt_label.and_then(read_label);
    match &rt {
        Some(rt) if rt.wait_blocks.is_some() => {
            let wait = rt.wait_blocks.unwrap_or(MONTH_BLOCKS);
            let (tile, caption, _) = after_tile(rt, f, e, months(wait), wait);
            (tile, caption)
        }
        Some(rt) => (calendar(f.t, false), date_caption(rt, tip(f))),
        None => (calendar(f.t, false), String::new()),
    }
}

/// The amber or ice calendar page of epoch `e` (the move-in's After tile when the moved coins'
/// opening cannot be told).
pub(crate) fn calendar_tile(e: u64, amber: bool) -> TileView {
    calendar(e, amber)
}

/// The picture; `None` when the wallet's label gives no wait to draw (a date wallet).
pub fn picture(f: &Facts) -> Option<PictureView> {
    let r = read_label(f.src_label)?;
    match f.kind {
        ActionKind::Refresh => {
            let (before, before_caption, open) = before_wait(&r, f)?;
            let wait = r.wait_blocks?;
            let of = months(wait);
            let (after, after_caption, new_open) = after_tile(&r, f, f.e, of, wait);
            let time_line = time_line(&r, f, wait, open, new_open);
            Some(PictureView {
                before_head: refugium_words::variants::BEFORE_OLDEST_COINS.to_owned(),
                before,
                before_caption,
                into_head: SAME_WALLET,
                into_refuge: f.refuge.to_owned(),
                into_epoch: epoch_title(f.e),
                into_amount: sbtc(f.confirmed),
                transfer: None,
                after_head: refugium_words::variants::AFTER_EVERY_COIN.to_owned(),
                after,
                after_caption,
                time_line,
            })
        }
        ActionKind::MoveIn { slot } => {
            // V's own reading alone decides the Before (`src_kind` is none): a no-wait variant
            // is open now, any other variant with no wait shows the built Move's date.
            let (before, before_caption) = if crate::variants::no_wait(&r) {
                (calendar(f.e, true), OPEN_NOW.to_owned())
            } else {
                match before_wait(&r, f) {
                    Some((t, c, _)) => (t, c),
                    None => (calendar(f.e, false), date_caption(&r, Dating::Unknown)),
                }
            };
            let (after, after_caption) = target_after(f, f.e);
            Some(PictureView {
                before_head: refugium_words::variants::before_in(crate::variants::vshort(slot)),
                before,
                before_caption,
                into_head: crate::variants::INTO_HEAD,
                into_refuge: crate::variants::INTO_REFUGE.to_owned(),
                into_epoch: epoch_title(f.e),
                into_amount: amount_pair(f.target_existing, f.confirmed),
                transfer: None,
                after_head: crate::variants::AFTER_HEAD.to_owned(),
                after,
                after_caption,
                time_line: None,
            })
        }
        ActionKind::Move => {
            let src_open = r.independent_path_open(f.blocks, f.mediantime);
            let (before, before_caption) = match before_wait(&r, f) {
                Some((t, c, _)) => (t, c),
                None if src_open => (calendar(f.e, true), OPEN_NOW.to_owned()),
                None => (calendar(f.e, false), date_caption(&r, tip(f))),
            };
            let (after, after_caption) = target_after(f, f.t);
            Some(PictureView {
                before_head: refugium_words::variants::before_in_2(epoch_title(f.e)),
                before,
                before_caption,
                into_head: refugium_words::variants::INTO,
                into_refuge: f.refuge.to_owned(),
                into_epoch: epoch_title(f.t),
                into_amount: amount_pair(f.target_existing, f.confirmed),
                transfer: Some((sbtc(f.confirmed), amount_less_fee(f))),
                after_head: refugium_words::variants::after_in(epoch_title(f.t)),
                after,
                after_caption,
                time_line: None,
            })
        }
    }
}

fn amount_less_fee(f: &Facts) -> String {
    f.fee.map_or_else(
        || refugium_words::variants::minus_the_network_fee(sbtc(f.confirmed)),
        |v| refugium_words::variants::minus_about(sbtc(f.confirmed), sbtc(v)),
    )
}

fn fee_rows(f: &Facts, label: String) -> [DetailRow; 2] {
    let fee = f
        .fee
        .map_or_else(|| FEE_LATER.to_owned(), |v| format!("about {}", sbtc(v)));
    [
        DetailRow {
            label: refugium_words::variants::NETWORK_FEE_PAID_FROM_THESE_COINS.to_owned(),
            value: fee,
        },
        DetailRow {
            label,
            value: amount_less_fee(f),
        },
    ]
}

fn row(label: &str, value: String) -> DetailRow {
    DetailRow {
        label: label.to_owned(),
        value,
    }
}

/// The Details row of the coins' opening.
const OPENS_ROW: &str = "Opens to your heirs";

/// Where somebody else can spend the coins' wallet now, the After caption and the opening's row
/// name who the wait is for ([`crate::wallet::others`]).
pub(crate) fn name_the_wait(
    f: &Facts,
    roles_known: bool,
    picture: Option<&mut PictureView>,
    details: &mut [DetailRow],
) {
    use crate::wallet::who::named;
    let label = match f.kind {
        ActionKind::Refresh => Some(f.src_label),
        ActionKind::Move | ActionKind::MoveIn { .. } => f.tgt_label,
    };
    let Some(label) = label else { return };
    let Some(o) = crate::wallet::others(label, roles_known) else {
        return;
    };
    let passed = Passed::own_day(f.mediantime).at_tip(f.blocks, f.mediantime);
    let who = o.first(f.blocks.saturating_add(1), passed);
    if let Some(p) = picture {
        p.after_caption = named(&p.after_caption, &who);
    }
    for row in details.iter_mut().filter(|r| r.label == OPENS_ROW) {
        row.label = named(&row.label, &who);
    }
}

/// Whether the After `line` gives every condition of a wait wallet that also has an heir's own block:
/// that block alone would name the coins' opening too late.
fn conditions_only(r: &Reading, line: &str, open: Option<u64>) -> bool {
    open.is_none() && line != OPEN_NOW && r.is_wait && r.epoch_date.is_some()
}

/// The Details table.
pub fn details(f: &Facts) -> Vec<DetailRow> {
    let deposits = if f.deposits == 1 {
        refugium_words::variants::W_1_DEPOSIT.to_owned()
    } else {
        format!("{} deposits", f.deposits)
    };
    let mut rows = Vec::new();
    match f.kind {
        ActionKind::Refresh => {
            rows.push(row(
                &refugium_words::variants::coins_refreshed(&deposits),
                sbtc(f.confirmed),
            ));
            let [fee, stays] =
                fee_rows(f, refugium_words::variants::STAYS_IN_THIS_WALLET.to_owned());
            rows.extend([fee, stays]);
            if let Some(r) = read_label(f.src_label) {
                let (_, open) = after_line(&r, f, f.e);
                if r.independent_path_open(f.blocks, f.mediantime) {
                    // Canvas Q15 (board R5 f2 Details): the heirs can spend now, and the
                    // refresh does not change that.
                    if let Some(wait) = r.wait_blocks {
                        let h = new_wait_end(f, wait);
                        rows.push(row(
                            "Their new wait ends",
                            match about(h, f) {
                                Some(a) => format!("{}, {a}", format::block(h as i64)),
                                None => format::block(h as i64),
                            },
                        ));
                    }
                    if let Some(d) = r.epoch_date.and_then(|d| u64::try_from(d).ok()) {
                        // A height ahead has not opened anything: the path is open by the
                        // label's calendar date, so the row names that.
                        let value = match (&r.calendar_date, about(d, f)) {
                            (Some(date), _) if d > f.blocks => {
                                refugium_words::variants::now_opened_on(epoch_title(f.e), date)
                            }
                            (_, Some(a)) => refugium_words::variants::now_opened_at(
                                epoch_title(f.e),
                                format::block(d as i64),
                                &a,
                            ),
                            (_, None) => refugium_words::variants::now_opened_at_2(
                                epoch_title(f.e),
                                format::block(d as i64),
                            ),
                        };
                        rows.push(row("Your heirs can spend them", value));
                    }
                }
                if let Some(h) = open.filter(|_| !r.independent_path_open(f.blocks, f.mediantime)) {
                    let mut lines = vec![match about(h, f) {
                        Some(a) => format!("{a} · {}", format::block(h as i64)),
                        None => format::block(h as i64),
                    }];
                    lines.push(refugium_words::variants::from_now(
                        wait_in(h.saturating_sub(f.blocks)).unwrap_or_default(),
                    ));
                    if let Some(c) = date_clause(&r, h, &epoch_title(f.e)) {
                        lines.push(c);
                    } else if let Some(l) = lines.last_mut() {
                        *l = l.trim_end_matches(',').to_owned();
                    }
                    rows.push(row(OPENS_ROW, lines.join("\n")));
                }
            }
            if f.deposits >= 2 {
                rows.push(row(
                    "Deposits",
                    refugium_words::variants::your_deposits_become_1_with_one(f.deposits),
                ));
            }
        }
        ActionKind::MoveIn { slot } => {
            let vr = read_label(f.src_label);
            rows.push(row(
                &format!(
                    "{}{}",
                    crate::variants::MOVED_LABEL,
                    crate::variants::vname(slot, vr.as_ref())
                ),
                sbtc(f.confirmed),
            ));
            let [fee, arrives] = fee_rows(f, crate::variants::ARRIVES_LABEL.to_owned());
            rows.extend([fee, arrives]);
            if let Some(rt) = f.tgt_label.and_then(read_label) {
                let (line, open) = after_line(&rt, f, f.e);
                let h = open.or_else(|| u64::try_from(rt.epoch_date?).ok());
                let k4 = crate::variants::opening_of(Some(&rt), rt.coin_open_height(f.blocks + 1))
                    == crate::variants::Opening::K4;
                // Open by an heir's date while another heir's own block is ahead: that block opens nothing.
                let opened = rt.calendar_date.as_ref().filter(|_| {
                    rt.independent_path_open(f.blocks, f.mediantime)
                        && h.is_some_and(|h| h > f.blocks)
                });
                if !k4 && conditions_only(&rt, &line, open) {
                    rows.push(row(OPENS_ROW, line));
                } else if let (Some(date), false) = (opened, k4) {
                    rows.push(row(
                        "Your heirs can spend them",
                        refugium_words::variants::now_opened_on(epoch_title(f.e), date),
                    ));
                } else if let (Some(h), false) = (h, k4) {
                    let mut value = match about(h, f) {
                        Some(a) => format!("{} · {a}", format::block(h as i64)),
                        None => format::block(h as i64),
                    };
                    if let Some(c) = open.and_then(|_| date_clause(&rt, h, &epoch_title(f.e))) {
                        value.push_str(&format!(",\n{c}"));
                    }
                    let label = if rt.wait_blocks.is_some() {
                        crate::variants::NEW_WAIT_LABEL
                    } else {
                        OPENS_ROW
                    };
                    rows.push(row(label, value));
                }
            }
        }
        ActionKind::Move => {
            rows.push(row(
                &refugium_words::variants::coins_moved_from(epoch_title(f.e)),
                sbtc(f.confirmed),
            ));
            let [fee, arrives] =
                fee_rows(f, refugium_words::variants::arrives_in(epoch_title(f.t)));
            rows.extend([fee, arrives]);
            if let Some(rt) = f.tgt_label.and_then(read_label) {
                let (line, open) = after_line(&rt, f, f.t);
                let h = open.or_else(|| u64::try_from(rt.epoch_date?).ok());
                if conditions_only(&rt, &line, open) {
                    rows.push(row(OPENS_ROW, line));
                } else if let Some(h) = h {
                    let mut value = match about(h, f) {
                        Some(a) => format!("{} · {a}", format::block(h as i64)),
                        None => format::block(h as i64),
                    };
                    if let Some(c) = open.and_then(|_| date_clause(&rt, h, &epoch_title(f.t))) {
                        value.push_str(&format!(",\n{c}"));
                    }
                    rows.push(row(OPENS_ROW, value));
                }
            }
            if f.unconfirmed == 0 {
                rows.push(row(
                    &format!("After this, the {} cell", epoch_title(f.e)),
                    if f.src_kind == Some(Kind::Open) {
                        "Empty; the arrival banner clears"
                    } else {
                        refugium_words::variants::EMPTY_2
                    }
                    .to_owned(),
                ));
            }
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Board D5:31 (canvas C3d item 3, G3-A1): the Move forward Details row after the move.
    const EMPTY_ROW: &str = "Empty; the arrival banner clears";

    const LABEL: &str = "member (1, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 52,560 blocks; shape 0 (id 00000000)";

    fn facts(oldest: Option<u64>, fee: Option<u64>) -> Facts<'static> {
        Facts {
            kind: ActionKind::Refresh,
            e: 1,
            t: 1,
            refuge: "Rainy-day refuge",
            src_label: LABEL,
            tgt_label: None,
            src_kind: Some(Kind::TakesDeposits),
            blocks: 1_000_000,
            mediantime: 1_700_000_000,
            confirmed: 15_000_000,
            deposits: 3,
            unconfirmed: 0,
            oldest,
            target_existing: 0,
            fee,
        }
    }

    /// Confirm picture, row 1: the Before ring counts months left (5 of 12 here), is amber and
    /// says "Wait nearly over" when soon, and the fee rows carry the labelled estimate.
    #[test]
    fn confirm_picture_ring_and_fee() {
        // 52,560 - 22,000 = 30,560 blocks left: 7 months of 12, ice, with the opening caption.
        let p = picture(&facts(Some(22_001), Some(1234))).unwrap();
        assert_eq!(p.before.big, "7");
        assert_eq!(p.before.small, "of 12 months left");
        assert!(!p.before.amber);
        assert!(
            p.before_caption.starts_with("Opens in 30,560 blocks"),
            "{}",
            p.before_caption
        );
        // 2,000 blocks left: nearly over, amber.
        let p = picture(&facts(Some(50_561), None)).unwrap();
        assert!(p.before.amber);
        assert_eq!(p.before_caption, NEARLY_OVER);
        assert_eq!(p.before.big, "1");
        let d = details(&facts(Some(22_001), Some(1234)));
        assert_eq!(d[1].value, "about 0.00001234 sBTC");
        assert_eq!(d[2].value, "0.15000000 sBTC minus about 0.00001234 sBTC");
    }

    #[test]
    fn move_picture_keeps_calendar_dates_and_fee_estimate() {
        let mut f = facts(Some(1), Some(1234));
        f.kind = ActionKind::Move;
        f.src_label = "member (1, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 from 2030-12-15; shape 0 (id 00000000)";
        f.tgt_label = Some(
            "member (2, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 from 2031-12-15; shape 0 (id 00000000)",
        );
        let p = picture(&f).unwrap();
        assert_eq!(p.before_caption, "Calendar date · 2030-12-15");
        assert_eq!(p.after_caption, "Calendar date · 2031-12-15");
        assert_eq!(p.transfer.unwrap().1, details(&f)[2].value);
    }

    const DATED: &str = "member (1, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26); shape 0 (id 00000000)";

    /// rw-r5-details-unreached-epoch-height: open by its calendar date while the label's
    /// height is ahead, the row names the date, never the block that has not arrived.
    #[test]
    fn rw_r5_details_names_a_reached_date_not_an_unreached_height() {
        let spend = |label: &str| {
            let mut f = facts(Some(100), None);
            f.src_label = label;
            f.mediantime = 1_763_000_000;
            details(&f)
                .into_iter()
                .find(|r| r.label == "Your heirs can spend them")
                .map(|r| r.value)
        };
        const BOTH: &str = "member (1, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26); @1 from 2025-05-18; shape 0 (id 00000000)";
        assert_eq!(
            spend(BOTH).as_deref(),
            Some("now: Epoch I opened on 2025-05-18")
        );
        let past = BOTH.replace("height 1,260,000", "height 300,000");
        let row = spend(&past).unwrap();
        assert!(
            row.starts_with("now: Epoch I opened at block 300,000"),
            "{row}"
        );
    }

    /// S2 plant c: the After caption and the Details row name the opening block (tip + 1 + wait,
    /// not one less) and add the epoch-date clause only when the label has a date part.
    #[test]
    fn confirm_picture_after_caption_block_and_date_clause() {
        let mut f = facts(Some(22_001), None);
        f.src_label = DATED;
        let p = picture(&f).unwrap();
        // tip 1,000,000: a coin confirmed at 1,000,001 opens 52,560 later.
        assert!(
            p.after_caption.contains("at block 1,052,561"),
            "{}",
            p.after_caption
        );
        assert!(
            p.after_caption
                .ends_with(", or on Epoch I's date if that comes first"),
            "{}",
            p.after_caption
        );
        let d = details(&f);
        let o = d.iter().find(|r| r.label == "Opens to your heirs").unwrap();
        assert!(o.value.contains("block 1,052,561"), "{}", o.value);
        assert!(
            o.value
                .ends_with("or on Epoch I's date if that comes first"),
            "{}",
            o.value
        );
        // No date part in the label: no clause.
        let f = facts(Some(22_001), None);
        let p = picture(&f).unwrap();
        assert!(p.after_caption.contains("at block 1,052,561"));
        assert!(!p.after_caption.contains("date"), "{}", p.after_caption);
        let d = details(&f);
        let o = d.iter().find(|r| r.label == "Opens to your heirs").unwrap();
        assert!(!o.value.contains("date"), "{}", o.value);
        assert!(!o.value.ends_with(','), "{}", o.value);
    }

    /// Canvas C3d item 4 (G3-A2, architect ruling): a calendar-date floor names the epoch's date and
    /// the calendar date, in the After caption and the Details row; the plant that drops the date fails.
    #[test]
    fn c3d_item4_g3_a2_calendar_floor_clause() {
        let cal = "member (1, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2040-01-01; shape 0 (id 00000000)";
        let mut f = facts(Some(22_001), None);
        f.src_label = cal;
        let want = "or on Epoch I's date, 2040-01-01, if that comes first";
        let p = picture(&f).unwrap();
        assert!(p.after_caption.ends_with(want), "{}", p.after_caption);
        let d = details(&f);
        let o = d.iter().find(|r| r.label == "Opens to your heirs").unwrap();
        assert!(o.value.ends_with(want), "{}", o.value);
    }

    /// S2 plant b: the amber boundary is the 180-day lead, and the ring's months round up.
    #[test]
    fn confirm_picture_amber_boundary_and_ring_months() {
        let lead = u64::try_from(lead_blocks()).unwrap();
        // the coins open at tip - c + 1 + 52,560, so blocks left = 52,561 - c.
        let at = |left: u64| picture(&facts(Some(52_561 - left), None)).unwrap();
        let p = at(lead - 1);
        assert!(p.before.amber && p.before_caption == NEARLY_OVER);
        let p = at(lead);
        assert!(!p.before.amber && p.before_caption.starts_with("Opens in"));
        // One block over 6 months left is 7 months; exactly 6 months is 6.
        assert_eq!(at(6 * MONTH_BLOCKS).before.big, "6");
        assert_eq!(at(6 * MONTH_BLOCKS + 1).before.big, "7");
        // The ring's own length rounds to the nearest month (4,380 blocks = 1 month).
        assert_eq!(months(52_560), 12);
        assert_eq!(months(MONTH_BLOCKS / 2 - 1), 1);
        assert_eq!(months(MONTH_BLOCKS * 3 + MONTH_BLOCKS / 2), 4);
        assert_eq!(months(MONTH_BLOCKS * 3 + MONTH_BLOCKS / 2 - 1), 3);
    }

    /// S2 plant d: the Deposits row appears for two or more deposits, never for one.
    #[test]
    fn confirm_picture_deposits_row_only_for_two_or_more() {
        let has = |n: usize| {
            let mut f = facts(Some(22_001), None);
            f.deposits = n;
            details(&f).iter().any(|r| r.label == "Deposits")
        };
        assert!(!has(1));
        assert!(has(2));
    }

    /// S2 plant e: Move forward says the cell empties only when no unconfirmed coins remain.
    #[test]
    fn confirm_picture_move_empty_row_needs_no_unconfirmed() {
        let has = |unconfirmed: u64| {
            let mut f = facts(Some(22_001), None);
            f.kind = ActionKind::Move;
            f.t = 2;
            f.unconfirmed = unconfirmed;
            f.src_kind = Some(Kind::Open);
            details(&f).iter().any(|r| r.value == EMPTY_ROW)
        };
        assert!(has(0));
        assert!(!has(5_000));
    }

    const PAST_H: &str = "member (1, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 300,000 (estimated between 2034-11-27 and 2035-05-26); shape 0 (id 00000000)";
    const PAST_D: &str = "member (1, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2025-05-18; shape 0 (id 00000000)";
    const AHEAD_H: &str = "member (1, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26); shape 0 (id 00000000)";
    const TGT_D: &str = "member (1, 1) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2026-03-01; shape 0 (id 00000000)";

    /// Refresh's After ring is drawn from the coins' open height, not always full: an open
    /// wallet stays open (amber, 0), and an epoch height 10,000 blocks ahead is 3 months, amber.
    #[test]
    fn confirm_picture_after_ring_from_open_height() {
        for past in [PAST_H, PAST_D] {
            let mut f = facts(Some(100), None);
            f.src_label = past;
            f.src_kind = Some(Kind::Open);
            f.mediantime = 1_763_000_000;
            let p = picture(&f).unwrap();
            assert!(
                p.after.amber && p.after.big.is_empty() && p.after.dot,
                "open: {:?} {}",
                p.after,
                p.after_caption
            );
            assert_eq!(p.after_caption, OPEN_NOW);
        }
        let mut f = facts(Some(100), None);
        f.src_label = AHEAD_H;
        f.src_kind = Some(Kind::InsideLead);
        f.blocks = 1_250_000;
        let p = picture(&f).unwrap();
        assert!(
            p.after.amber && p.after.big == "3",
            "inside lead: {:?} {}",
            p.after,
            p.after_caption
        );
    }

    /// Move's Details "Opens to your heirs" row carries the date clause the caption has.
    #[test]
    fn confirm_move_details_open_row_has_date_clause() {
        let mut f = facts(Some(100), None);
        f.kind = ActionKind::Move;
        f.e = 0;
        f.t = 1;
        f.tgt_label = Some(TGT_D);
        let d = details(&f);
        let row = d.iter().find(|r| r.label == "Opens to your heirs").unwrap();
        assert!(row.value.contains("if that comes first"), "{}", row.value);
    }

    /// W-E8: when the opening shown is the date's own block, no "or ... if that comes first" clause.
    #[test]
    fn walke_we8_no_clause_when_shown_is_the_date() {
        let mut f = facts(Some(100), None);
        f.src_label = AHEAD_H;
        f.src_kind = Some(Kind::InsideLead);
        f.blocks = 1_250_000;
        let p = picture(&f).unwrap();
        assert!(
            p.after_caption.contains("block 1,260,000"),
            "{}",
            p.after_caption
        );
        assert!(
            !p.after_caption.contains("if that comes first"),
            "{}",
            p.after_caption
        );
    }

    /// W-E7: Move forward's picture and Details name the date the move changes, by its block.
    #[test]
    fn walke_we7_move_names_the_date() {
        let mut f = facts(Some(100), None);
        f.kind = ActionKind::Move;
        f.e = 0;
        f.t = 1;
        f.src_label = AHEAD_H;
        f.tgt_label = Some(TGT_NEXT);
        let p = picture(&f).unwrap();
        assert!(
            p.after_caption
                .ends_with(", or on Epoch I's date if that comes first"),
            "{}",
            p.after_caption
        );
        let d = details(&f);
        let row = d.iter().find(|r| r.label == "Opens to your heirs").unwrap();
        assert!(
            row.value
                .ends_with("or on Epoch I's date if that comes first"),
            "{}",
            row.value
        );
    }

    /// W-A2-5: a date refuge's Before caption carries the same date estimate as After. (Canvas C3d
    /// item 3, G3-A1: Details carries the board's "arrival banner clears" clause again.)
    #[test]
    fn walka2_5_move_date_forms() {
        let mut f = facts(Some(100), None);
        f.kind = ActionKind::Move;
        f.e = 0;
        f.t = 1;
        f.src_label = DATE_ONLY;
        f.tgt_label = Some(DATE_ONLY_NEXT);
        let p = picture(&f).unwrap();
        assert!(
            p.before_caption.contains(", about "),
            "{}",
            p.before_caption
        );
        let d = details(&f);
        let r = d
            .iter()
            .find(|r| r.label.starts_with("After this, the"))
            .expect("the cell row");
        assert_eq!(r.value, "Empty", "{d:?}");
        assert!(!r.value.contains("banner"), "{d:?}");
    }

    const TGT_NEXT: &str = "member (1, 1) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,312,560 (estimated between 2035-11-27 and 2036-05-26); shape 0 (id 00000000)";
    const DATE_ONLY: &str = "member (1, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26); shape 0 (id 00000000)";
    const DATE_ONLY_NEXT: &str = "member (1, 1) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 from height 1,312,560 (estimated between 2035-11-27 and 2036-05-26); shape 0 (id 00000000)";

    /// W-F8: a wait whose Not-before height is later than the wait: the ring counts to that height
    /// (105,116 blocks left at the walk's values), not to the wait's 15 months.
    #[test]
    fn walkf_wf8_ring_follows_the_floor() {
        let label = "member (1, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 65,535 blocks and from height 1,105,116 (estimated between 2034-11-27 and 2035-05-26); shape 0 (id 00000000)";
        let mut f = facts(Some(1), None);
        f.src_label = label;
        let p = picture(&f).unwrap();
        assert!(
            p.before_caption.starts_with("Opens in 105,116 blocks"),
            "{}",
            p.before_caption
        );
        assert_eq!(
            (p.before.big.as_str(), p.before.small.as_str()),
            ("24", "of 24 months left")
        );
    }

    /// A both-dates wait wallet: the calendar date that comes first stays in the date clause of
    /// the After caption and the Details row, whether or not the block date is the opening shown.
    #[test]
    fn both_dates_clause_names_the_calendar_date() {
        let late = "member (1, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26); @1 from 2024-06-01; shape 0 (id 00000000)";
        let shown = "member (1, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,040,000 (estimated between 2024-07-01 and 2024-10-01); @1 from 2024-03-01; shape 0 (id 00000000)";
        for (l, c) in [(late, "2024-06-01"), (shown, "2024-03-01")] {
            let mut f = facts(Some(100), None);
            f.src_label = l;
            let p = picture(&f).unwrap();
            assert!(p.after_caption.contains(c), "{}", p.after_caption);
            let d = details(&f);
            assert!(d.iter().any(|r| r.value.contains(c)), "{d:?}");
        }
        let mut f = facts(Some(100), None);
        f.src_label = shown;
        let p = picture(&f).unwrap();
        assert!(
            p.after_caption
                .ends_with(", or on 2024-03-01 if that comes first"),
            "{}",
            p.after_caption
        );
    }

    /// W-F8 (review s2 I2b): the After ring follows the Not-before height too: a coin confirmed at
    /// the next block opens at 1,105,116 (105,116 blocks away at the walk's values), so the After
    /// ring counts 24 months of 24, as the Before ring does.
    #[test]
    fn walkf_wf8_after_ring_follows_the_floor() {
        let label = "member (1, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 65,535 blocks and from height 1,105,116 (estimated between 2034-11-27 and 2035-05-26); shape 0 (id 00000000)";
        let mut f = facts(Some(1), None);
        f.src_label = label;
        let p = picture(&f).unwrap();
        assert_eq!(
            (p.after.big.as_str(), p.after.small.as_str()),
            ("24", "of 24 months left")
        );
    }

    /// Canvas Q15 (board R5 f2 Details): an open wallet's Refresh keeps the tiles and adds the
    /// rows "Their new wait ends" (tip + 1 + wait) and "Your heirs can spend them" (the date).
    #[test]
    fn c1_q15_open_refresh_adds_two_details_rows() {
        let mut f = facts(Some(100), None);
        f.src_label = PAST_H;
        f.src_kind = Some(Kind::Open);
        f.mediantime = 1_763_000_000;
        let d = details(&f);
        let new_wait = d
            .iter()
            .find(|r| r.label == "Their new wait ends")
            .expect("new wait row");
        assert!(
            new_wait.value.starts_with("block 1,052,561"),
            "{}",
            new_wait.value
        );
        let now = d
            .iter()
            .find(|r| r.label == "Your heirs can spend them")
            .expect("spend row");
        assert!(
            now.value
                .starts_with("now: Epoch I opened at block 300,000"),
            "{}",
            now.value
        );
        // Not open: the built "Opens to your heirs" row stays and neither new row shows.
        let d = details(&facts(Some(22_001), None));
        assert!(d.iter().any(|r| r.label == "Opens to your heirs"));
        assert!(!d.iter().any(|r| r.label == "Their new wait ends"));
    }

    /// Board SynthConfirm (Brian 2026-11-25): Refresh labels the middle box "Same wallet" (it
    /// stays in this wallet); Move forward keeps "Into" (board D5 draws "Into" there, and no time
    /// line). Supersedes canvas Q16 for Refresh.
    #[test]
    fn confirm_timeline_kicker_per_action() {
        let mut f = facts(Some(22_001), None);
        assert_eq!(picture(&f).unwrap().into_head, "Same wallet");
        f.kind = ActionKind::Move;
        f.t = 2;
        let p = picture(&f).unwrap();
        assert_eq!(p.into_head, "Into");
        assert!(p.time_line.is_none(), "Move forward draws no time line");
    }

    /// The time line's two dates, a wait running: "now ends" the oldest coins' opening, "will end"
    /// the new wait's (tip + 1 + wait), each as the Details rows date them.
    #[test]
    fn confirm_timeline_dates_wait_running() {
        let f = facts(Some(22_001), None);
        let t = picture(&f).unwrap().time_line.expect("a time line");
        assert_eq!(
            t.now_ends,
            format!("now ends {}", about(1_030_560, &f).unwrap())
        );
        assert_eq!(
            t.will_end,
            format!("will end {}", about(1_052_561, &f).unwrap())
        );
    }

    /// The time line when the coins are already open to the heirs: "ended <DATE>" (coordinator
    /// wording 2026-11-25) for the date they opened, then "will end" the new wait's.
    #[test]
    fn confirm_timeline_dates_open() {
        let mut f = facts(Some(100), None);
        f.src_label = PAST_H;
        f.src_kind = Some(Kind::Open);
        let t = picture(&f).unwrap().time_line.expect("a time line");
        assert_eq!(t.now_ends, format!("ended {}", about(300_000, &f).unwrap()));
        assert_eq!(
            t.will_end,
            format!("will end {}", about(1_052_561, &f).unwrap())
        );
        // A wait that ran out while the wallet is not an open epoch: opened at its own height.
        let mut f = facts(Some(60_000), None);
        f.src_kind = Some(Kind::TakesDeposits);
        let t = picture(&f).unwrap().time_line.expect("a time line");
        assert_eq!(
            t.now_ends,
            format!(
                "ended {}",
                about(1_000_000 - 60_000 + 1 + 52_560, &f).unwrap()
            )
        );
    }
}
