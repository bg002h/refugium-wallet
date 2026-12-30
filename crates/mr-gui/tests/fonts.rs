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
use std::path::Path;

use common::{face_for, faces, needs_glyph, texts};
use skrifa::FontRef;
use skrifa::raw::TableProvider;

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

/// OFL clause 3: the app's IBM Plex files are modified versions, so no name of
/// a font in `ui/fonts` may carry the reserved name "Plex": not the file's
/// name, and no `name` table entry except copyright (0), trademark (7),
/// description (10), licence (13) and licence URL (14), which state the origin.
#[test]
fn no_font_file_carries_a_reserved_name() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../mr-gui-ui/ui/fonts");
    let mut failures = Vec::new();
    let mut files = 0usize;
    for e in std::fs::read_dir(&dir).unwrap() {
        let p = e.unwrap().path();
        if p.extension()
            .and_then(|x| x.to_str())
            .is_none_or(|x| !x.eq_ignore_ascii_case("ttf") && !x.eq_ignore_ascii_case("otf"))
        {
            continue;
        }
        files += 1;
        let file = p.file_name().unwrap().to_string_lossy().into_owned();
        if file.to_ascii_lowercase().contains("plex") {
            failures.push(format!("{file}: the file name"));
        }
        let data = std::fs::read(&p).unwrap();
        let font = FontRef::new(&data).unwrap();
        let names = font.name().unwrap();
        for record in names.name_record() {
            let id = record.name_id().to_u16();
            if [0, 7, 10, 13, 14].contains(&id) {
                continue;
            }
            let value: String = record
                .string(names.string_data())
                .unwrap()
                .chars()
                .collect();
            if value.to_ascii_lowercase().contains("plex") {
                failures.push(format!("{file}: name id {id} is {value:?}"));
            }
        }
    }
    assert!(files >= 7, "only {files} font files read");
    assert!(
        failures.is_empty(),
        "a reserved font name (OFL clause 3):\n{}",
        failures.join("\n")
    );
}

/// The check itself: a character no shipped face has, and a family the app
/// does not ship, are both caught.
#[test]
fn the_check_catches_a_missing_glyph_and_an_unknown_family() {
    let faces = faces();
    let body = face_for(&faces, "Refugium Sans", 400).unwrap();
    assert!(body.chars.contains(&'A'));
    assert!(
        !body.chars.contains(&'\u{4E2D}'),
        "Refugium Sans has no CJK"
    );
    assert!(face_for(&faces, "DejaVu Sans", 400).is_none());
    // Cinzel is caps-and-small-caps display type: whatever it maps, the check
    // reads it from the face, not from an assumption.
    let display = face_for(&faces, "Cinzel", 700).unwrap();
    assert_eq!(display.weight, 700);
}
