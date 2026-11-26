//! Reading another program's exit status under the constellation exit codes
//! (mnemonic-engrave `design/SPEC_constellation_exit_codes.md` §3, R11, R12,
//! ruling 8).
//!
//! The numbers are mr-codec's `app::exit_codes` (mr-codec keeps its copy of
//! mnemonic-io-lib's constants for good, decision 4), so this crate carries
//! no second copy; the unit test pins them to the spec's §3 table.
//!
//! A status is decoded only when the program speaks the bit codes: its root
//! `--help` ends with [`LEGEND`] (whitespace normalised). Codes 1 to 63 are
//! decoded bit by bit and each bit is named; a whole number is never keyed on
//! but 0, 64, 101 and 130. Anything else outside 0 to 125 ended abnormally.

use mr_codec::app::exit_codes::{
    INTERNAL, INVALID, IO, NO, OK, REFUSED, REPAIRED, STOPPED, UNVERIFIED, USAGE,
};

pub use mr_codec::app::exit_codes::LEGEND;

/// The six bits, in order, each with the legend's words for it.
pub const BIT_NAMES: [(u8, &str); 6] = [
    (NO, "a check said no"),
    (INVALID, "an input is invalid"),
    (UNVERIFIED, "verify the result before trusting it"),
    (REFUSED, "refused"),
    (REPAIRED, "a correction was applied"),
    (IO, "a file, device or helper failed"),
];

/// Which codes a program speaks, read from its root `--help` (ruling 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    /// The exact legend is the help's last text: the bit codes.
    Bits,
    /// No paragraph begins `Exit status:`: the codes before the scheme.
    Legacy,
    /// Anything else (a legend that differs, or is not last; a help that
    /// failed): the status is shown as a bare number.
    Undecoded,
}

impl Scheme {
    /// The scheme a root `--help` text declares.
    pub fn of_help(help: &str) -> Scheme {
        let norm = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
        if norm(help).ends_with(&norm(LEGEND)) {
            Scheme::Bits
        } else if help
            .lines()
            .any(|l| l.trim_start().starts_with("Exit status:"))
        {
            Scheme::Undecoded
        } else {
            Scheme::Legacy
        }
    }
}

/// How a status reads (R12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// 0: done, every check passed.
    Done,
    /// 1 to 63: the names of the bits set, in [`BIT_NAMES`]' order.
    Bits(Vec<&'static str>),
    /// 64: bad command line, nothing ran.
    Usage,
    /// 101: internal error.
    Internal,
    /// 130: stopped by the operator.
    Stopped,
    /// Anything else (a code from 65 to 125 but 101, or one from 128 up but
    /// 130, or a negative one): ended abnormally.
    Abnormal,
}

impl Reading {
    /// The reading of `code`.
    pub fn of(code: i32) -> Reading {
        match u8::try_from(code) {
            Ok(OK) => Reading::Done,
            Ok(c @ 1..=63) => Reading::Bits(
                BIT_NAMES
                    .iter()
                    .filter(|(b, _)| c & b != 0)
                    .map(|(_, n)| *n)
                    .collect(),
            ),
            Ok(USAGE) => Reading::Usage,
            Ok(INTERNAL) => Reading::Internal,
            Ok(STOPPED) => Reading::Stopped,
            _ => Reading::Abnormal,
        }
    }

    /// The words shown for it.
    pub fn text(&self) -> String {
        match self {
            Reading::Done => "done, every check passed".to_owned(),
            Reading::Bits(names) => names.join("; "),
            Reading::Usage => "bad command line, nothing ran".to_owned(),
            Reading::Internal => "internal error".to_owned(),
            Reading::Stopped => "stopped by the operator".to_owned(),
            Reading::Abnormal => "ended abnormally".to_owned(),
        }
    }

    /// Whether it is shown in amber rather than green or red: a correction
    /// applied and nothing else (16 alone; R12, ruling 8, open in §2b). The
    /// code cannot tell a verified correction from one verifiable only when
    /// the rest of a set is read, so 16 is never shown as plain success.
    pub fn amber(&self) -> bool {
        matches!(self, Reading::Bits(n) if n.as_slice() == [BIT_NAMES[4].1])
    }
}

/// `exit status <n>`, with the decoded words after it when `scheme` is the bit
/// codes: `exit status 34 (an input is invalid; a file, device or helper
/// failed)`. Otherwise the bare number.
pub fn describe(code: i32, scheme: Scheme) -> String {
    match scheme {
        Scheme::Bits => format!("exit status {code} ({})", Reading::of(code).text()),
        Scheme::Legacy | Scheme::Undecoded => format!("exit status {code}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The numbers are the exit-code spec's §3 table.
    #[test]
    fn exit_codes_pinned_to_the_spec() {
        assert_eq!(
            (OK, NO, INVALID, UNVERIFIED, REFUSED, REPAIRED, IO),
            (0, 1, 2, 4, 8, 16, 32)
        );
        assert_eq!((USAGE, INTERNAL, STOPPED), (64, 101, 130));
        assert_eq!(
            LEGEND,
            "Exit status: 0 = done, every check passed. 64 = bad command line, nothing ran. \
             101 = internal error. 130 = stopped by the operator. Other codes from 128 up = \
             killed by a signal. Otherwise the sum (1 to 63) of: 1 a check said no; 2 an input \
             is invalid; 4 verify the result before trusting it; 8 refused (network mismatch, \
             secret on the command line, unsafe output); 16 a correction was applied; 32 a \
             file, device or helper failed."
        );
    }

    #[test]
    fn bits_are_decoded_and_named() {
        assert_eq!(Reading::of(0), Reading::Done);
        assert_eq!(
            Reading::of(34).text(),
            "an input is invalid; a file, device or helper failed"
        );
        assert_eq!(
            Reading::of(22).text(),
            "an input is invalid; verify the result before trusting it; a correction was applied"
        );
        assert_eq!(
            Reading::of(20).text(),
            "verify the result before trusting it; a correction was applied"
        );
        assert_eq!(
            Reading::of(63),
            Reading::Bits(BIT_NAMES.map(|(_, n)| n).to_vec())
        );
        assert_eq!(Reading::of(64), Reading::Usage);
        assert_eq!(Reading::of(101), Reading::Internal);
        assert_eq!(Reading::of(130), Reading::Stopped);
        for c in [65, 100, 102, 125, 129, 143, 255, 256, -1] {
            assert_eq!(Reading::of(c), Reading::Abnormal, "{c}");
        }
    }

    #[test]
    fn sixteen_alone_is_amber() {
        assert!(Reading::of(16).amber());
        for c in [0, 1, 2, 4, 17, 20, 22, 48, 64, 101, 130] {
            assert!(!Reading::of(c).amber(), "{c}");
        }
    }

    #[test]
    fn scheme_is_read_from_the_help_legend() {
        let wrapped = format!("Usage: x [OPTIONS]\n\n{}\n", LEGEND.replace(". ", ".\n  "));
        assert_eq!(Scheme::of_help(&wrapped), Scheme::Bits);
        assert_eq!(Scheme::of_help("Usage: x\n  -h  help\n"), Scheme::Legacy);
        // A legend that differs by a word, or is not last: undecoded.
        let drifted = format!("{}\n", LEGEND.replace("refused", "declined"));
        assert_eq!(Scheme::of_help(&drifted), Scheme::Undecoded);
        let not_last = format!("{LEGEND}\n\nMore text.\n");
        assert_eq!(Scheme::of_help(&not_last), Scheme::Undecoded);
        assert_eq!(Scheme::of_help(""), Scheme::Legacy);
    }

    #[test]
    fn describe_names_bits_only_under_the_bit_scheme() {
        assert_eq!(
            describe(34, Scheme::Bits),
            "exit status 34 (an input is invalid; a file, device or helper failed)"
        );
        assert_eq!(
            describe(143, Scheme::Bits),
            "exit status 143 (ended abnormally)"
        );
        assert_eq!(
            describe(130, Scheme::Bits),
            "exit status 130 (stopped by the operator)"
        );
        assert_eq!(describe(2, Scheme::Legacy), "exit status 2");
        assert_eq!(describe(2, Scheme::Undecoded), "exit status 2");
    }
}
