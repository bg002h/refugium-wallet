//! The payload plans `kit-write` reads (spec 6.2): one person's cards, split at cards.

use std::path::{Path, PathBuf};

use refugium_words::kits as words;

use super::people::KitCard;
use super::request::{WriteError, put};
use crate::create::kits::TileKind;
use crate::create::late::{EngraveRow, payload_digest, plan_text};

/// The most codes of one payload the program passes.
pub const MAX_CODES: usize = 255;
/// The most bytes of one payload the program passes: the codes joined by one line feed.
pub const MAX_BYTES: usize = 32_734;

/// One plan file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanFile {
    /// Its name.
    pub name: String,
    /// Its text.
    pub text: String,
    /// The Payload Digest (KP-22).
    pub digest: String,
    /// Its number, 1-based.
    pub x: usize,
    /// The number of files.
    pub y: usize,
    /// The places, in the kit's list, of its cards.
    pub cards: std::ops::Range<usize>,
}

/// Cut the kit's list into payloads at cards, by each card's place. `None` when one card alone
/// breaks a limit.
pub fn split(
    cards: &[KitCard],
    max_codes: usize,
    max_bytes: usize,
) -> Option<Vec<std::ops::Range<usize>>> {
    let size = |c: &KitCard| {
        (
            c.strings.len(),
            c.strings.iter().map(|s| s.len() + 1).sum::<usize>(),
        )
    };
    let mut out = Vec::new();
    let (mut from, mut codes, mut bytes) = (0, 0, 0);
    for (i, c) in cards.iter().enumerate() {
        let (n, b) = size(c);
        if n > max_codes || b.saturating_sub(1) > max_bytes {
            return None;
        }
        if codes + n > max_codes || (bytes + b).saturating_sub(1) > max_bytes {
            out.push(from..i);
            (from, codes, bytes) = (i, 0, 0);
        }
        codes += n;
        bytes += b;
    }
    if from < cards.len() {
        out.push(from..cards.len());
    }
    Some(out)
}

fn row(c: &KitCard) -> EngraveRow {
    let (kind, kind_word) = match c.seat {
        None => (TileKind::Card, "mr1"),
        Some(_) => (TileKind::Key, "mk1"),
    };
    EngraveRow {
        kit: 0,
        string: c.strings.join(""),
        title: kind_word.to_owned(),
        kind,
        mark: String::new(),
        label: false,
        strings: c.strings.clone(),
        md1: false,
        payload: 0,
        payload_count: 0,
        kind_word,
        handshake: String::new(),
        string_titles: Vec::new(),
        card_no: 0,
        of: 0,
    }
}

/// The plan files of one person (`<name>` is [`super::people::Person::file_name`]). `Err` is the
/// text of a plan that cannot be written.
pub fn plans(
    set: &str,
    name: &str,
    cards: &[KitCard],
    max_codes: usize,
    max_bytes: usize,
) -> Result<Vec<PlanFile>, String> {
    let parts = split(cards, max_codes, max_bytes).ok_or_else(|| words::KP_99.to_owned())?;
    let y = parts.len();
    parts
        .into_iter()
        .enumerate()
        .map(|(i, range)| {
            let x = i + 1;
            let part = cards.get(range.clone()).unwrap_or_default();
            let rows: Vec<EngraveRow> = part.iter().map(row).collect();
            let text = plan_text(set, x, y, &rows.iter().collect::<Vec<_>>())?;
            let records: Vec<String> = part.iter().flat_map(|c| c.strings.clone()).collect();
            Ok(PlanFile {
                name: format!(
                    "refugium-kit-{}-{name}-{x}.txt",
                    set.get(..8).unwrap_or(set)
                ),
                text,
                digest: payload_digest(&records),
                x,
                y,
                cards: range,
            })
        })
        .collect()
}

/// The printed list's name ([Print <name>'s cards and keys instead]).
pub fn print_file_name(set: &str, name: &str) -> String {
    format!(
        "refugium-kit-print-{}-{name}.txt",
        set.get(..8).unwrap_or(set)
    )
}

/// The printed list (spec 6.2): a title, then each card's title and one code per line.
/// `titles` stand beside `cards`: what each card is.
pub fn print_text(set: &str, name: &str, cards: &[KitCard], titles: &[String]) -> String {
    let mut out = format!(
        "{name}: cards and keys, Refugium {}\n",
        set.get(..8).unwrap_or(set)
    );
    for (i, (c, title)) in cards.iter().zip(titles).enumerate() {
        out.push_str(&format!("\nCARD {}/{}: {title}\n", i + 1, cards.len()));
        for s in &c.strings {
            out.push_str(s);
            out.push('\n');
        }
    }
    out
}

/// The page file's name (the writer is the wallet restore page's).
pub fn page_file_name(set: &str, name: &str) -> String {
    format!(
        "refugium-kit-page-{name}-{}.html",
        set.get(..8).unwrap_or(set)
    )
}

/// Write the plan files into `dir`. A file that holds other contents is never overwritten, and
/// then nothing is written.
pub fn write(dir: &Path, files: &[PlanFile]) -> Result<Vec<PathBuf>, WriteError> {
    let mut todo = Vec::new();
    for f in files {
        if super::request::holds_seed(&f.text) {
            return Err(WriteError::Secret);
        }
        let path = dir.join(&f.name);
        match std::fs::read(&path) {
            Ok(old) if old == f.text.as_bytes() => {}
            Ok(_) => return Err(WriteError::Exists(path)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => todo.push((path, f)),
            Err(e) => return Err(WriteError::Io(e)),
        }
    }
    for (path, f) in todo {
        put(&path, &f.text)?;
    }
    Ok(files.iter().map(|f| dir.join(&f.name)).collect())
}
