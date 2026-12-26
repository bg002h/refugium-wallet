//! Reading a check file (spec 6.4): the first failure wins and nothing is marked.

use mr_codec::sitting::kit_files::{self, CheckFile, CopyKind, KitFileError, SeedHammer};
use refugium_words::kits as words;

use super::people::Person;
use super::record::KitsRecord;
use super::states::State;

/// A check file that passed every test but the code.
pub struct CheckFound {
    /// The person.
    pub person: usize,
    /// What the file says.
    pub file: CheckFile,
    /// Its bytes; the code is worked out only to compare.
    bytes: Vec<u8>,
}

impl std::fmt::Debug for CheckFound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CheckFound")
            .field("person", &self.person)
            .field("file", &self.file)
            .finish_non_exhaustive()
    }
}

/// Why a check file is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckRefusal {
    /// The reader's (KP-27a).
    Reader {
        /// The line.
        line: usize,
        /// The reason.
        reason: String,
    },
    /// Another set or card, or a seed this Refugium does not have (KP-27).
    NotThisRefugium,
    /// The kit is gone, old, given or packed (KP-97).
    Closed {
        /// The seed's letter.
        letter: char,
        /// The person's name.
        name: String,
        /// S1 to S4.
        state: State,
        /// The coins have moved: this Refugium makes no more kits (KP-98).
        moved: bool,
    },
    /// A request this program did not save, or a changed one (KP-28).
    UnknownRequest,
    /// The seat is used up for this request (KP-29).
    Used {
        /// The seed's letter.
        letter: char,
        /// The day.
        day: String,
    },
}

/// The reason of another version (spec 6.4).
const OTHER_VERSION: &str = words::IT_WAS_WRITTEN_FOR_A_DIFFERENT_VERSION;

impl CheckRefusal {
    /// The refusal's text.
    pub fn text(&self) -> String {
        match self {
            CheckRefusal::Reader { line, reason } => words::KP_27A
                .replace("<n>", &line.to_string())
                .replace("<reason>", reason),
            CheckRefusal::NotThisRefugium => words::KP_27.to_owned(),
            CheckRefusal::Closed {
                letter,
                name,
                state,
                moved,
            } => format!(
                "{} {}",
                words::KP_97,
                if *moved {
                    words::EXTRA_PLATE_OLD_KIT
                } else {
                    words::KP_93
                }
            )
            .replace("<L>", &letter.to_string())
            .replace("<name>", name)
            .replace(
                "<gone, an old kit, given or packed>",
                match state {
                    State::Gone => "gone",
                    State::OldKit => words::AN_OLD_KIT,
                    State::Given => "given",
                    _ => "packed",
                },
            ),
            CheckRefusal::UnknownRequest => words::KP_28.to_owned(),
            CheckRefusal::Used { letter, day } => words::KP_29
                .replace("<L>", &letter.to_string())
                .replace("<day>", day),
        }
    }
}

/// Read `bytes` against the record and the people; `states` stands beside `people`.
pub fn read(
    bytes: &[u8],
    set: &str,
    card: &str,
    record: &KitsRecord,
    people: &[Person],
    states: &[State],
) -> Result<CheckFound, CheckRefusal> {
    let file = kit_files::read_check(bytes).map_err(|e| match e {
        KitFileError::Version(_) => CheckRefusal::Reader {
            line: 1,
            reason: OTHER_VERSION.to_owned(),
        },
        KitFileError::Line(e) => CheckRefusal::Reader {
            line: e.line,
            reason: e.reason,
        },
    })?;
    if file.set != set || file.card != card {
        return Err(CheckRefusal::NotThisRefugium);
    }
    let person = people
        .iter()
        .position(|p| {
            p.seeds
                .iter()
                .any(|s| s.letter == file.letter && s.seat() == file.seat)
        })
        .ok_or(CheckRefusal::NotThisRefugium)?;
    if let (Some(p), Some(s)) = (
        people.get(person),
        states.get(person).filter(|s| s.closed()),
    ) {
        return Err(CheckRefusal::Closed {
            letter: file.letter,
            name: p.name.clone(),
            state: *s,
            moved: record.moved.is_some(),
        });
    }
    let request = record
        .requests
        .iter()
        .find(|r| r.id == file.request)
        .ok_or(CheckRefusal::UnknownRequest)?;
    if let Some(used) = request.used.iter().find(|u| u.seat == file.seat) {
        return Err(CheckRefusal::Used {
            letter: file.letter,
            day: used.day.clone(),
        });
    }
    if request.sha256 != file.request_sha256 {
        return Err(CheckRefusal::UnknownRequest);
    }
    Ok(CheckFound {
        person,
        file,
        bytes: bytes.to_vec(),
    })
}

/// A check code as it is compared: without capitals, spaces and the dash.
fn form(code: &str) -> String {
    code.chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .flat_map(char::to_lowercase)
        .collect()
}

impl CheckFound {
    /// The check code, once `typed` agrees with it; `None` is KP-31.
    pub fn agrees(&self, typed: &str) -> Option<String> {
        let code = kit_files::check_code(&self.bytes);
        (form(&code) == form(typed)).then_some(code)
    }

    /// KP-30 for the person `name`.
    pub fn says(&self, name: &str) -> String {
        words::KP_30
            .replace("<L>", &self.file.letter.to_string())
            .replace("<name>", name)
            .replace(
                "<steel, paper or your own copy>",
                match self.file.copy {
                    CopyKind::Steel => "steel",
                    CopyKind::Paper => "paper",
                    CopyKind::Have => words::YOUR_OWN_COPY,
                },
            )
    }

    /// KP-32, and KP-33 when the SeedHammer was not erased.
    pub fn done(&self, name: &str) -> Vec<String> {
        let mut out = vec![
            words::KP_32
                .replace("<L>", &self.file.letter.to_string())
                .replace("<name>", name),
        ];
        if self.file.seedhammer == SeedHammer::Left {
            out.push(words::KP_33.to_owned());
        }
        out
    }
}
