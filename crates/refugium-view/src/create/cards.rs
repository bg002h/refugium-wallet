//! Step 1's preset cards (UI §8.3 "Step 1's cards" [D24-E22]; PROVISIONAL
//! P-7) and the dating their heir lines take (R-9).

use refugium_node::node::Node;

use crate::dashboard::format::Dating;

/// One preset card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresetCard {
    /// mr's preset name.
    pub name: &'static str,
    /// The card's title.
    pub title: String,
    /// The blurb (hint role).
    pub blurb: &'static str,
    /// One line per spending path.
    pub lines: Vec<CardLine>,
    /// `3of5-2heirs`' heir-1 line.
    pub heir_note: Option<String>,
    /// mr's description (`TEMPLATE_PRESETS`' third field).
    pub description: &'static str,
    /// The card's accessible description ([D24-E33 (7)]).
    pub spoken: String,
}

/// One spending path's line on a card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardLine {
    /// The line's text.
    pub text: String,
    /// An heir's line (`heir` dot), else the owner's or the quorum's (`ice`).
    pub heir: bool,
}

/// Preset `name`'s card, dated by `dating`.
pub fn preset_card(_name: &str, _dating: Dating) -> Option<PresetCard> {
    None
}

/// The dating step 1 and step 2 use (R-9).
pub fn dating(_node: &Node) -> Dating {
    Dating::Unknown
}
