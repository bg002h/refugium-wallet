//! The far heir date's note on Start and under an own path (FIX_pq_protect_v0_1 W1 to W3).

use super::menu::path::{NbMode, Path, PathId, parse_date};
use super::{CreateModel, menu};
use crate::dashboard::format::{Dating, when};
use refugium_words::create as words;

/// mr's far-lock distance: five years at 11 minutes a block.
pub const FAR_BLOCKS: u64 = 239_073;
/// The same for a date: mr's 157,788,000 seconds.
pub const FAR_SECONDS: u64 = 157_788_000;
/// The nearest date suggested, and where "nobody can move" starts: two epochs.
pub const NEAR_BLOCKS: u64 = 105_120;
/// The same for a date.
pub const NEAR_SECONDS: u64 = 730 * 86_400;
const EPOCH: u64 = 52_560;
const PRESET: u64 = 1_260_000;

/// The answer to Start's note.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DateAnswer {
    /// Not answered.
    #[default]
    Unasked,
    /// The presets' own date stays.
    Keep,
    /// The date taken, given to each preset added later.
    Take(u32),
}

/// One note with its two buttons.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DateNote {
    /// The path it is about; `None` on Start.
    pub path: Option<PathId>,
    /// The two sentences groups.
    pub text: [String; 2],
    /// The button that takes the nearer date.
    pub take: String,
    /// The button that keeps the date.
    pub keep: String,
}

/// The preset date to suggest at a tip: the presets' own date less whole epochs, the
/// earliest that is still two epochs away.
pub fn suggested(tip: u64) -> Option<u32> {
    let room = PRESET.checked_sub(tip + NEAR_BLOCKS)?;
    u32::try_from(PRESET - room / EPOCH * EPOCH).ok()
}

impl CreateModel {
    fn deadline_paths(&self) -> impl Iterator<Item = &Path> {
        self.plane
            .refuges
            .iter()
            .flat_map(|r| &r.paths)
            .filter(|p| p.catalog_deadline)
    }

    fn settled(&self) -> bool {
        self.minted().is_some() || self.retained_offline_approval().is_some()
    }

    /// Start's note, while a preset's date is far and nobody has answered.
    pub fn start_date_note(&self, dating: Dating) -> Option<DateNote> {
        let Dating::Live(t) = dating else {
            return None;
        };
        if self.heir_date != DateAnswer::Unasked || self.settled() {
            return None;
        }
        let tip = u64::try_from(t.height).ok()?;
        let at = self
            .deadline_paths()
            .filter_map(|p| p.after_value(0, 0))
            .find(|h| *h >= tip + FAR_BLOCKS)?;
        let near = suggested(tip)?;
        Some(DateNote {
            path: None,
            text: [
                words::heir_date_far(when(at as i64, dating)),
                if self.plane.refuges.iter().any(|r| {
                    r.paths.iter().any(|p| p.catalog_deadline) && super::locked::locked(r, self.now)
                }) {
                    words::LW_68.replace("{when}", &when(i64::from(near), dating))
                } else {
                    words::heir_date_nearer(when(i64::from(near), dating))
                },
            ],
            take: words::use_block(menu::path::commas(u64::from(near))),
            keep: words::keep_block(menu::path::commas(at)),
        })
    }

    /// Answer Start's note.
    pub fn answer_start_date(&mut self, dating: Dating, take: bool) {
        let Some(tip) = dating
            .tip()
            .filter(|_| self.start_date_note(dating).is_some())
        else {
            return;
        };
        let near = suggested(u64::try_from(tip.height).unwrap_or(0));
        match near.filter(|_| take) {
            Some(near) => {
                for p in self
                    .plane
                    .refuges
                    .iter_mut()
                    .flat_map(|r| &mut r.paths)
                    .filter(|p| p.catalog_deadline)
                {
                    let _ = p.apply_catalog_value(near);
                }
                self.heir_date = DateAnswer::Take(near);
                self.plane_changed();
            }
            None => self.heir_date = DateAnswer::Keep,
        }
    }

    /// Start's list line of a preset whose heir date is not the card's.
    pub fn start_date_line(&self, r: menu::RefugeId, dating: Dating) -> Option<String> {
        let h = self
            .plane
            .refuges
            .iter()
            .find(|x| x.id == r)?
            .paths
            .iter()
            .find(|p| p.catalog_deadline)?
            .after_value(0, 0)
            .filter(|h| *h != PRESET)?;
        Some(words::heir_from(when(h as i64, dating)))
    }

    /// The note under an own path whose Not before is far.
    pub fn path_date_note(&self, p: PathId) -> Option<DateNote> {
        let r = self.plane.refuge_of(p)?;
        if self.refuge_is_preset(r)
            || self.settled()
            || self.editor == Some(p)
            || self.dates_answered.contains(&p)
            || self
                .plane
                .refuges
                .iter()
                .any(|x| x.id == r && menu::checks::nobody_can_move(x, self.now).is_some())
        {
            return None;
        }
        let j = self.paths(r).iter().position(|x| *x == p)? + 1;
        let path = self.plane.path(p)?;
        let phrase = path.nb_phrase_of(self.now)?;
        let far = distance(path, self.now)?;
        let near = menu::path::commas(NEAR_BLOCKS);
        let (nearer, take, keep) = match path.nb_mode {
            NbMode::Blocks if far >= FAR_BLOCKS => (
                words::after_mint_2(&near, "blocks"),
                words::use_blocks(&near),
                words::keep_blocks(menu::path::commas(far)),
            ),
            NbMode::Date if far >= FAR_SECONDS => {
                let near = near_date(self.now)?;
                (
                    format!("{near} (UTC)"),
                    words::use_date(&near),
                    words::keep_date(&path.nb),
                )
            }
            _ => return None,
        };
        Some(DateNote {
            path: Some(p),
            text: [
                words::path_date_far(j, phrase),
                if self.locked_warning(r).is_some() {
                    words::LW_25.replace("{phrase}", &nearer)
                } else {
                    words::path_date_nearer(nearer)
                },
            ],
            take,
            keep,
        })
    }

    /// Answer a path's note.
    pub fn answer_path_date(&mut self, p: PathId, take: bool) {
        if self.path_date_note(p).is_none() {
            return;
        }
        self.dates_answered.push(p);
        if !take {
            return;
        }
        let near = near_date(self.now);
        if let Some(path) = self.plane.path_mut(p) {
            path.nb = match path.nb_mode {
                NbMode::Blocks => NEAR_BLOCKS.to_string(),
                NbMode::Date => near.unwrap_or_default(),
            };
        }
        self.plane_changed();
    }
}

/// Today plus 730 days.
fn near_date(now: u64) -> Option<String> {
    let t = i64::try_from(now + NEAR_SECONDS).ok()?;
    // not words: a chrono format.
    Some(
        chrono::DateTime::from_timestamp(t, 0)?
            .format("%Y-%m-%d")
            .to_string(),
    )
}

/// How far off a counted Not before is, in its own unit (blocks after Mint, or seconds).
pub(super) fn distance(p: &Path, now: u64) -> Option<u64> {
    match p.nb_counts(now)? {
        NbMode::Blocks => p.after_value(0, now),
        NbMode::Date => u64::try_from(parse_date(&p.nb)? * 86_400)
            .ok()?
            .checked_sub(now),
    }
}
