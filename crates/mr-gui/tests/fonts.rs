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

use std::collections::BTreeSet;
use std::path::Path;

use i_slint_core::item_rendering::HasFont;
use i_slint_core::items::{ComplexText, ItemRc, SimpleText, TextInput};
use i_slint_core::window::WindowInner;
use skrifa::raw::TableProvider;
use skrifa::{FontRef, MetadataProvider, string::StringId};

struct Face {
    file: String,
    family: String,
    weight: i32,
    chars: BTreeSet<char>,
}

fn faces() -> Vec<Face> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/fonts");
    let mut v = Vec::new();
    for e in std::fs::read_dir(&dir).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_none_or(|x| x != "ttf") {
            continue;
        }
        let data = std::fs::read(&p).unwrap();
        let font = FontRef::new(&data).unwrap();
        let name = |id| {
            font.localized_strings(id)
                .english_or_first()
                .map(|s| s.chars().collect::<String>())
        };
        let family = name(StringId::TYPOGRAPHIC_FAMILY_NAME)
            .or_else(|| name(StringId::FAMILY_NAME))
            .unwrap();
        let weight = i32::from(font.os2().unwrap().us_weight_class());
        let chars = font
            .charmap()
            .mappings()
            .filter_map(|(c, _)| char::from_u32(c))
            .collect();
        v.push(Face {
            file: p.file_name().unwrap().to_string_lossy().into_owned(),
            family,
            weight,
            chars,
        });
    }
    assert!(
        v.len() >= 7,
        "the app's faces: {:?}",
        v.iter().map(|f| &f.file).collect::<Vec<_>>()
    );
    v
}

/// The face the request gets among the app's own: the family's nearest weight.
fn face_for<'a>(faces: &'a [Face], family: &str, weight: i32) -> Option<&'a Face> {
    faces
        .iter()
        .filter(|f| f.family.eq_ignore_ascii_case(family))
        .min_by_key(|f| (f.weight - weight).abs())
}

/// (text, family, weight) of every text item in the window's tree.
fn texts(window: &slint::Window) -> Vec<(String, Option<String>, Option<i32>)> {
    let root = ItemRc::new_root(WindowInner::from_pub(window).component());
    let mut out = Vec::new();
    let mut visit = |item: &ItemRc| {
        let found = if let Some(t) = item.downcast::<SimpleText>() {
            let t = t.as_pin_ref();
            Some((t.text(), t.font_request(item)))
        } else if let Some(t) = item.downcast::<ComplexText>() {
            let t = t.as_pin_ref();
            Some((t.text(), t.font_request(item)))
        } else if let Some(t) = item.downcast::<TextInput>() {
            let t = t.as_pin_ref();
            Some((t.text(), t.font_request(item)))
        } else {
            None
        };
        if let Some((text, req)) = found
            && !text.is_empty()
        {
            out.push((
                text.to_string(),
                req.family.map(|f| f.to_string()),
                req.weight,
            ));
        }
        std::ops::ControlFlow::<()>::Continue(())
    };
    root.visit_descendants(&mut visit);
    out
}

/// Characters that never need a glyph of their own.
fn needs_glyph(c: char) -> bool {
    !c.is_control() && !matches!(c, '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{FEFF}')
}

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
