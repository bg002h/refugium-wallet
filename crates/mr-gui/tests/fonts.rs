//! Addendum G-18, "the run fails if any fallback face is used" (REVIEW R1 I10).
//!
//! Every screen the screenshot harness renders (shell, dashboard, wizard, the
//! message window) is walked as rendered: for each text item, its resolved font
//! request (its own `font-family`/`font-weight`, or the window's defaults,
//! through Slint's `HasFont::font_request`) is matched to one of the app's own
//! faces in `ui/fonts`, and every character of its text must be in THAT face's
//! cmap. A family the app does not ship, no family at all (the system default),
//! or a character the chosen face lacks would make the font system substitute
//! another face, so each fails.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::collections::BTreeSet;

use common::{face_for, faces, needs_glyph, texts};

#[test]
fn every_text_is_drawn_from_its_own_face() {
    let faces = faces();
    let mut failures = BTreeSet::new();
    let mut checked = 0usize;
    mr_gui::screenshot::render_all_with(1.0, |shot, window| {
        for (text, family, weight) in texts(window) {
            checked += 1;
            let Some(family) = family else {
                failures.insert(format!(
                    "{shot}: {text:?} has no font family (system default)"
                ));
                continue;
            };
            let weight = weight.unwrap_or(400);
            let Some(face) = face_for(&faces, &family, weight) else {
                failures.insert(format!(
                    "{shot}: {text:?} asks for {family:?}, which the app does not ship"
                ));
                continue;
            };
            let missing: BTreeSet<char> = text
                .chars()
                .filter(|c| needs_glyph(*c) && !face.chars.contains(c))
                .collect();
            if !missing.is_empty() {
                failures.insert(format!(
                    "{shot}: {text:?} in {} lacks {missing:?}",
                    face.file
                ));
            }
        }
    })
    .unwrap();
    assert!(checked > 200, "only {checked} text items walked");
    assert!(
        failures.is_empty(),
        "fallback faces would be used (G-18):\n{}",
        failures.into_iter().collect::<Vec<_>>().join("\n")
    );
}

/// The check itself: a character no shipped face has, and a family the app
/// does not ship, are both caught.
#[test]
fn the_check_catches_a_missing_glyph_and_an_unknown_family() {
    let faces = faces();
    let body = face_for(&faces, "IBM Plex Sans", 400).unwrap();
    assert!(body.chars.contains(&'A'));
    assert!(!body.chars.contains(&'\u{4E2D}'), "Plex Sans has no CJK");
    assert!(face_for(&faces, "DejaVu Sans", 400).is_none());
    // Cinzel is caps-and-small-caps display type: whatever it maps, the check
    // reads it from the face, not from an assumption.
    let display = face_for(&faces, "Cinzel", 700).unwrap();
    assert_eq!(display.weight, 700);
}
