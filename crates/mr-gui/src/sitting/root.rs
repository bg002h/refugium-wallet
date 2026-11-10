//! The Sitting's root cores (S4-6 to S4-9): each takes the sitting directory
//! as `dir: &Path`, reads and writes only the four files of `files.rs`, and
//! hands mr-codec the contents in memory.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;

use mr_codec::app::common::Failure;
use mr_codec::app::io::ScriptedIo;
use mr_codec::app::root::{
    ask_root_passphrase, mask_of_letters, plate_letters_line, screen_fingerprint_line,
};
use mr_codec::root::{Source, root_from_draws};
use mr_codec::seeds::{Seed, SeedLanguage};
use zeroize::Zeroizing;

use super::files::{self, FileError, Part};
use super::texts;

/// The letters part's ticks: `letters[0]` is B ... `letters[14]` is P.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LetterTicks {
    /// B to P.
    pub letters: [bool; 15],
    /// The box S4-T4.
    pub none: bool,
}

/// A part's refusal line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The line shown under the part.
    pub line: String,
    /// The screen clears the part's field(s).
    pub clear: bool,
}

/// The passphrase part's accepted result.
pub struct Asked {
    /// The passphrase.
    pub passphrase: Zeroizing<String>,
    /// S4-T13's line, given when the passphrase is not empty.
    pub t13: Option<String>,
}

/// What the root core returned.
pub enum RootOutcome {
    /// The root was made and its words written.
    Made(RootMade),
    /// A refusal under the passphrase part.
    Refused(Refusal),
    /// The core's inputs were edited meanwhile; nothing was written.
    Dropped,
}

/// The root core's result.
pub struct RootMade {
    /// The screen-only fingerprint line.
    pub fingerprint: String,
}

/// A file error as a refusal line (S4-T25's or S4-T27's form), keeping the fields.
fn file_refusal(e: &FileError) -> Refusal {
    Refusal {
        line: e.to_string(),
        clear: false,
    }
}

/// A refusal from mr-codec: its message without mr's `mr: ` prefix.
fn failure_refusal(e: impl Into<Failure>, clear: bool) -> Refusal {
    Refusal {
        line: e.into().message,
        clear,
    }
}

/// The letters part's Next.
///
/// Nothing ticked is S4-T6 and No letter with a letter is S4-T7 (nothing is
/// written); otherwise `in/root-1.letters` is written and the mask returned.
/// A write failure is S4-T25 and deletes the draws file and every later one.
pub fn letters_next(dir: &Path, ticks: &LetterTicks) -> Result<u16, Refusal> {
    let any = ticks.letters.iter().any(|t| *t);
    let refuse = |line: &str| Refusal {
        line: line.to_string(),
        clear: false,
    };
    if !any && !ticks.none {
        return Err(refuse(texts::T6));
    }
    if any && ticks.none {
        return Err(refuse(texts::T7));
    }
    let items: Vec<String> = (0..15u8)
        .filter(|i| ticks.letters[usize::from(*i)])
        .map(|i| char::from(b'B' + i).to_string())
        .collect();
    let mask = mask_of_letters(&items);
    if let Err(e) = files::write_part(dir, Part::Letters, &files::letters_text(mask)) {
        files::delete_from(dir, Part::Draws);
        return Err(file_refusal(&e));
    }
    Ok(mask)
}

/// The draws part's Next (the screen's write): `in/root-1.draws` holds the
/// text as typed, then LF if it does not end in one. A write failure is S4-T25
/// and deletes the passphrase file and every later one.
pub fn draws_next(dir: &Path, draws: &str) -> Result<(), Refusal> {
    let mut text = Zeroizing::new(draws.to_owned());
    if !text.ends_with('\n') {
        text.push('\n');
    }
    files::write_part(dir, Part::Draws, &text).map_err(|e| {
        files::delete_from(dir, Part::Passphrase);
        file_refusal(&e)
    })
}

/// The draws part's core (worker): the letters and draws files go through
/// `root_from_draws`. Any refusal, a read failure included, deletes the draws
/// file and every later one; only `RootDrawsNotMixed` and `RootPublished`
/// clear the draws field.
pub fn draws_core(dir: &Path, source: Source) -> Result<(), Refusal> {
    let refuse = |r: Refusal| {
        files::delete_from(dir, Part::Draws);
        r
    };
    let mask = read_mask(dir).map_err(|e| refuse(file_refusal(&e)))?;
    let draws = files::read_part(dir, Part::Draws).map_err(|e| refuse(file_refusal(&e)))?;
    match root_from_draws(source, &draws, mask) {
        Ok(_) => Ok(()),
        Err(e) => {
            let clear = matches!(
                e,
                mr_codec::Error::RootDrawsNotMixed | mr_codec::Error::RootPublished(_)
            );
            Err(refuse(failure_refusal(e, clear)))
        }
    }
}

/// The letters file's mask, or S4-T27's form with the reason "not a list of letters".
fn read_mask(dir: &Path) -> Result<u16, FileError> {
    let text = files::read_part(dir, Part::Letters)?;
    files::letters_mask(&text).map_err(|e| FileError::Read {
        path: Part::Letters.path(dir),
        reason: e.to_string(),
    })
}

/// The passphrase part's Next (UI thread): `ask_root_passphrase` over a
/// scripted `Io` holding the two fields. A mismatch is S4-R9 (both fields
/// cleared; the passphrase file and the words are deleted); a match writes
/// `in/root-1.passphrase` (a write failure is S4-T25 and deletes the words).
pub fn passphrase_next(dir: &Path, first: &str, again: &str) -> Result<Asked, Refusal> {
    let mut lines = texts::X3.lines();
    let (q1, q2) = (
        lines.next().unwrap_or_default(),
        lines.next().unwrap_or_default(),
    );
    let script = Zeroizing::new(format!("{first}\n{again}\n"));
    let mut io = ScriptedIo::new(&script);
    let passphrase = match ask_root_passphrase(&mut io, 1, q1, q2) {
        Ok(p) => p,
        Err(f) => {
            files::delete_from(dir, Part::Passphrase);
            return Err(Refusal {
                line: f.message,
                clear: true,
            });
        }
    };
    // What the library said at once after the two questions is S4-T13's line.
    let asked = format!("{q1} \n{q2} \n");
    let t13 = io
        .stderr()
        .strip_prefix(asked.as_str())
        .map(|rest| rest.trim_end_matches('\n'))
        .filter(|rest| !rest.is_empty())
        .map(str::to_owned);
    let text = Zeroizing::new(format!("{}\n", &*passphrase));
    if let Err(e) = files::write_part(dir, Part::Passphrase, &text) {
        files::delete_from(dir, Part::Words);
        return Err(file_refusal(&e));
    }
    Ok(Asked { passphrase, t13 })
}

/// The root core (worker): reads the three input files, makes the entropy
/// again, and writes `out/root-1.words`. A read failure is S4-T27 and deletes
/// the passphrase file and the words. `still_current()` is asked after the
/// words are made and immediately before the write; false is `Dropped` and
/// nothing is written. A words write failure is S4-T25 and deletes the words.
pub fn root_core(dir: &Path, source: Source, still_current: &dyn Fn() -> bool) -> RootOutcome {
    let refuse = |r: Refusal| {
        files::delete_from(dir, Part::Passphrase);
        RootOutcome::Refused(r)
    };
    let mask = match read_mask(dir) {
        Ok(m) => m,
        Err(e) => return refuse(file_refusal(&e)),
    };
    let draws = match files::read_part(dir, Part::Draws) {
        Ok(d) => d,
        Err(e) => return refuse(file_refusal(&e)),
    };
    let pass_file = match files::read_part(dir, Part::Passphrase) {
        Ok(p) => p,
        Err(e) => return refuse(file_refusal(&e)),
    };
    // The passphrase file holds the passphrase, then one LF.
    let passphrase = Zeroizing::new(
        pass_file
            .strip_suffix('\n')
            .unwrap_or(pass_file.as_str())
            .to_owned(),
    );
    let entropy = match root_from_draws(source, &draws, mask) {
        Ok(e) => e,
        Err(e) => return refuse(failure_refusal(e, false)),
    };
    let fingerprint = match screen_fingerprint_line(&entropy, &passphrase) {
        Ok(l) => l,
        Err(e) => return refuse(failure_refusal(e, false)),
    };
    let words = match Seed::from_entropy(SeedLanguage::English, &entropy[..], "") {
        Ok(s) => s.words_text(),
        Err(e) => return refuse(failure_refusal(e, false)),
    };
    if !still_current() {
        return RootOutcome::Dropped;
    }
    let text = Zeroizing::new(format!("{}\n", &*words));
    if let Err(e) = files::write_part(dir, Part::Words, &text) {
        files::delete_from(dir, Part::Words);
        return RootOutcome::Refused(file_refusal(&e));
    }
    RootOutcome::Made(RootMade { fingerprint })
}

/// What the words view shows (S4-10).
pub struct WordsView {
    /// The words, in order, without numbers.
    pub words: Zeroizing<Vec<String>>,
    /// The G14 line, `plate_letters_line` of the letters file's mask.
    pub plate_line: String,
}

/// Read `out/root-1.words` and the letters file for the words view. The `Err`
/// is S4-T27's line.
pub fn words_view(dir: &Path) -> Result<WordsView, String> {
    let mask = read_mask(dir).map_err(|e| e.to_string())?;
    let text = files::read_part(dir, Part::Words).map_err(|e| e.to_string())?;
    let words: Zeroizing<Vec<String>> =
        Zeroizing::new(text.split_whitespace().map(str::to_owned).collect());
    if words.len() != 24 {
        return Err(FileError::Read {
            path: Part::Words.path(dir),
            reason: texts::NOT_WORDS.to_owned(),
        }
        .to_string());
    }
    Ok(WordsView {
        words,
        plate_line: plate_letters_line(mask),
    })
}
