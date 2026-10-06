//! The one-line records a child writes to the launcher over its stdout pipe
//! (addendum G-4, G-5a). A record holds no payload, secret or wallet value: the
//! first-frame signal, or the version and the source file and line of a panic.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::io::Write;

const FIRST_FRAME: &str = "refugium-first-frame";
const PANIC: &str = "refugium-panic";

/// A record from a child.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Record {
    /// The child's first frame reached the screen (as far as G-4 can tell).
    FirstFrame,
    /// The child panicked: its version and `file:line`.
    Panic {
        /// The child's version.
        version: String,
        /// `file:line` of the panic, or `unknown`.
        location: String,
    },
}

impl Record {
    /// The record as one line, without the newline.
    pub fn encode(&self) -> String {
        match self {
            Record::FirstFrame => FIRST_FRAME.to_owned(),
            Record::Panic { version, location } => {
                format!("{PANIC} {} {}", one_token(version), one_line(location))
            }
        }
    }

    /// Parse one line; anything else a child prints is ignored.
    pub fn decode(line: &str) -> Option<Record> {
        let line = line.trim_end_matches(['\r', '\n']);
        if line == FIRST_FRAME {
            return Some(Record::FirstFrame);
        }
        let rest = line.strip_prefix(PANIC)?.strip_prefix(' ')?;
        let (version, location) = rest.split_once(' ')?;
        Some(Record::Panic {
            version: version.to_owned(),
            location: location.to_owned(),
        })
    }
}

fn one_token(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_whitespace() { '_' } else { c })
        .collect()
}

fn one_line(s: &str) -> String {
    s.chars()
        .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
        .collect()
}

/// Write a record to stdout (the launcher's pipe) and flush it.
pub fn send(record: &Record) {
    let mut out = std::io::stdout().lock();
    // A closed pipe means the launcher is gone; nothing useful can be done.
    let _ = writeln!(out, "{}", record.encode());
    let _ = out.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for r in [
            Record::FirstFrame,
            Record::Panic {
                version: "0.1.0-dev".into(),
                location: "crates/a b.rs:12".into(),
            },
        ] {
            assert_eq!(Record::decode(&r.encode()), Some(r));
        }
        assert_eq!(Record::decode("hello"), None);
        assert_eq!(Record::decode("refugium-panic"), None);
    }

    #[test]
    fn newlines_cannot_forge_a_second_record() {
        let r = Record::Panic {
            version: "v 1".into(),
            location: "x\nrefugium-first-frame".into(),
        };
        let enc = r.encode();
        assert!(!enc.contains('\n'));
        assert_eq!(enc.lines().count(), 1);
    }
}
