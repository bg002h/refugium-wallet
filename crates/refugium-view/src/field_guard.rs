//! The one input guard every field of this round uses (plan lane D23,
//! D23-1): UI spec §4.6.1 "No other field takes a seed" and §12.1 "What
//! each field accepts" (the whitespace rule).
//!
//! The seed rule: a field refuses and clears text holding a run of 6 or more
//! BIP-39 words (the English list, any case, words split on whitespace:
//! ruling PMD-7r), or a string with the prefix `ms1` (either case, as
//! BIP-93 writes it), whatever the checksum, and says what already happened
//! ([`SEED_RULE_TEXT`]). It runs on the field's whole text, so a run split
//! over a multi-line field's lines is refused too. The GUI's field (in
//! `mr-gui`) also clears the clipboard after a refused paste.
//!
//! The whitespace rule: before anything reaches mr, each value has every run
//! of spaces, tabs and line breaks replaced by one space and is trimmed
//! ([`value`]); on a field of one value per line (Card strings), each line
//! is a value ([`line_values`]).

use mr_codec::seeds::SeedLanguage;

/// §4.6.1: the seed rule's text, verbatim.
pub const SEED_RULE_TEXT: &str = "This looks like seed words. Refugium never takes cold seeds \
here. If these are the words of one of your cold seeds, treat that seed as exposed: before any \
deposit, make a new seed for its seat; if the setup holds coins, plan a move (Recovery manual).";

/// The fewest consecutive list words the rule refuses.
pub const SEED_RUN: usize = 6;

/// The prefix of a codex32 (ms1) string.
const MS1: &str = "ms1";

/// Why a text was refused: the seed rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeedRefused;

impl SeedRefused {
    /// The rule's text.
    pub fn text(self) -> &'static str {
        SEED_RULE_TEXT
    }
}

/// Whether `token` is a word of the BIP-39 English list, in any case (the
/// list is lower-case ASCII and sorted).
fn is_list_word(token: &str) -> bool {
    let lower = token.to_lowercase();
    SeedLanguage::English
        .words()
        .binary_search(&lower.as_str())
        .is_ok()
}

fn has_ms1_prefix(token: &str) -> bool {
    token
        .get(..MS1.len())
        .is_some_and(|p| p.eq_ignore_ascii_case(MS1))
}

/// The seed rule on a field's whole text: `Err` when it holds a run of
/// [`SEED_RUN`] or more English list words, or a token beginning `ms1`.
pub fn check(text: &str) -> Result<(), SeedRefused> {
    let mut run = 0;
    for token in text.split_whitespace() {
        if has_ms1_prefix(token) {
            return Err(SeedRefused);
        }
        if is_list_word(token) {
            run += 1;
            if run >= SEED_RUN {
                return Err(SeedRefused);
            }
        } else {
            run = 0;
        }
    }
    Ok(())
}

fn is_rule_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r')
}

/// The whitespace rule on one value: every run of spaces, tabs and line
/// breaks becomes one space, and the ends are trimmed.
pub fn value(raw: &str) -> String {
    raw.split(is_rule_space)
        .filter(|piece| !piece.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A field of one value per line: each line (`\n`, `\r\n` or `\r`) is a
/// value, under the whitespace rule.
pub fn line_values(raw: &str) -> Vec<String> {
    raw.replace("\r\n", "\n")
        .split(['\n', '\r'])
        .map(value)
        .collect()
}

/// A field's text under the seed rule: what the field holds, and the rule's
/// text after a refusal (until the next edit).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GuardedText {
    text: String,
    refusal: Option<&'static str>,
}

impl GuardedText {
    /// The holder edited the field to `raw`: kept as typed, or refused and
    /// cleared. Returns whether it was refused.
    pub fn edit(&mut self, raw: &str) -> bool {
        match check(raw) {
            Ok(()) => {
                self.text = raw.to_owned();
                self.refusal = None;
                false
            }
            Err(r) => {
                self.text.clear();
                self.refusal = Some(r.text());
                true
            }
        }
    }

    /// What the field holds.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The rule's text, after the latest edit was refused.
    pub fn refusal(&self) -> Option<&'static str> {
        self.refusal
    }
}
