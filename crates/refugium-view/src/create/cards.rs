//! Step 1's preset cards (UI §8.3 "Step 1's cards" [D24-E22]; PROVISIONAL
//! P-7) and the dating their heir lines take (R-9).

use mr_codec::app::create::TEMPLATE_PRESETS;
use refugium_node::node::Node;

use super::seats::{deadline_text, heir1_wait_text};
use super::texts::{CARD_BLURBS, CARD_LINES, CARD_TITLES, HEIR1_NOTE, TAPROOT_SUFFIX};
use crate::dashboard::format::{Dating, Tip};
use crate::wizard::texts::fill;

/// The `wsh` presets, in the order of the `CARD_*` texts.
const WSH: [&str; 3] = ["owner-heir", "2of3-heir", "3of5-2heirs"];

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
    /// mr's description (`TEMPLATE_PRESETS`' third field): no longer shown
    /// on the card [D24-E20].
    pub description: &'static str,
    /// The card's accessible description: the blurb, each line and the
    /// heir-1 line, joined by line breaks ([D24-E33 (7), D24-E20]; mr's
    /// description is under step 1's details, P-7b).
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
pub fn preset_card(name: &str, dating: Dating) -> Option<PresetCard> {
    let (n, _, description) = TEMPLATE_PRESETS.iter().find(|(n, _, _)| *n == name)?;
    let base = n.strip_suffix("-tr").unwrap_or(n);
    let i = WSH.iter().position(|w| *w == base)?;
    let d = deadline_text(dating);
    let w = heir1_wait_text();
    let title = if base == *n {
        CARD_TITLES[i].to_owned()
    } else {
        format!("{}{TAPROOT_SUFFIX}", CARD_TITLES[i])
    };
    let lines: Vec<CardLine> = CARD_LINES[i]
        .iter()
        .enumerate()
        .map(|(k, t)| CardLine {
            text: fill(t, &[("<D>", &d), ("<W>", &w)]),
            heir: k > 0,
        })
        .collect();
    let heir_note = (base == "3of5-2heirs").then(|| fill(HEIR1_NOTE, &[("<W>", &w)]));
    let mut spoken = vec![CARD_BLURBS[i].to_owned()];
    spoken.extend(lines.iter().map(|l| l.text.clone()));
    spoken.extend(heir_note.clone());
    Some(PresetCard {
        name: n,
        title,
        blurb: CARD_BLURBS[i],
        lines,
        heir_note,
        description,
        spoken: spoken.join("\n"),
    })
}

/// The dating step 1 and step 2 use (R-9).
pub fn dating(node: &Node) -> Dating {
    node.session_tip().map_or(Dating::Unknown, dating_at)
}

/// The dating at a tip: a node's, or the one the approval asks for without a node.
pub fn dating_at(t: refugium_node::node::Tip) -> Dating {
    Dating::Live(Tip {
        height: i64::try_from(t.blocks).unwrap_or(i64::MAX),
        time: i64::try_from(t.mediantime).unwrap_or(i64::MAX),
    })
}

/// One card of step 1 (S4-1): a preset or Build my own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step1Card {
    /// mr's preset name, or [`super::menu::BMO_CARD`].
    pub name: &'static str,
    /// The card's title.
    pub title: String,
    /// The blurb (hint role); empty on the Build my own card.
    pub blurb: &'static str,
    /// The card's lines.
    pub lines: Vec<CardLine>,
    /// `3of5-2heirs`' heir-1 line.
    pub heir_note: Option<String>,
    /// The card's accessible description.
    pub spoken: String,
    /// Chosen.
    pub selected: bool,
    /// Why this card cannot add a refuge now (RF-S1 at 8 refuges, or a preset that cannot be
    /// chosen); `None` when it can.
    pub disabled: Option<&'static str>,
    /// The reason the card shows, greyed: its preset cannot be chosen. It shows also on a
    /// card already added by a saved draft, which can still be removed.
    pub note: Option<&'static str>,
}

/// The Build my own card (S4-1): its two lines, no blurb, no Details.
pub fn build_my_own_card(selected: bool) -> Step1Card {
    let lines: Vec<CardLine> = super::menu::BMO_CARD_LINES
        .iter()
        .map(|t| CardLine {
            text: (*t).to_owned(),
            heir: false,
        })
        .collect();
    let spoken = super::menu::BMO_CARD_LINES.join("\n");
    Step1Card {
        name: super::menu::BMO_CARD,
        title: super::menu::BMO_CARD_TITLE.to_owned(),
        blurb: "",
        lines,
        heir_note: None,
        spoken,
        selected,
        disabled: None,
        note: None,
    }
}
