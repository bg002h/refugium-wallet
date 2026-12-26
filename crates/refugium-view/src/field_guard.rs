//! The one input guard every field of this round uses (plan lane D23,
//! D23-1): UI spec §4.6.1 "No other field takes a seed" and §12.1 "What
//! each field accepts" (the whitespace rule).
//!
//! The seed rule: a field refuses and clears text holding a run of 6 or more
//! BIP-39 words (the English list, any case), or a word with the prefix
//! `ms1` (either case, as BIP-93 writes it), whatever the checksum. Words:
//! the text splits on whitespace (ruling PMD-7r), then on `,` `;` `:` `=` `|`
//! and, for list words, on the characters of [`JOINTS`] (in a path only within
//! one folder or file name), and each word loses the punctuation around it
//! (`"bacon",` is `bacon`); a list number (including `(1)`, `[2]`, `#3`, `4-`, `5 -`) neither counts nor
//! breaks a run. Other standalone punctuation breaks it
//! (architect-secmn-stops-rw-1206 E6). A refusal clears the field and says what already happened
//! ([`SEED_RULE_TEXT`]). It runs on the field's whole text, so a run split
//! over a multi-line field's lines is refused too. The GUI's field (in
//! `mr-gui`) also clears the clipboard after a refused paste.
//!
//! The GUI's field stays refused after a seed refusal (it drops every edit
//! and keeps the text of [`SEED_RULE_TEXT`]) until Enter or focus loss, and
//! applies the rule again to the whole value at Enter: a keyboard-wedge
//! scanner types one key per edit. A field that scans public records also
//! refuses a SeedQR in digits or hex ([`check_public_record`]).
//!
//! The length rule: a field refuses and clears a text longer than its class
//! takes ([`FieldClass::max_chars`]), with [`too_long_text`]. It runs after
//! the seed rule, which wins on a text both refuse. It leaves the clipboard
//! alone: an over-long text is not a secret.
//!
//! The whitespace rule: before anything reaches mr, each value has every run
//! of spaces, tabs and line breaks replaced by one space and is trimmed
//! ([`value`]); on a field of one value per line (Card strings), each line
//! is a value ([`line_values`]).

use miniscript::bitcoin::base58;
use mr_codec::seeds::SeedLanguage;
use zeroize::Zeroizing;

use crate::create::menu::path::commas;

/// §4.6.1: the seed rule's text, verbatim.
pub const SEED_RULE_TEXT: &str = refugium_words::variants::SEED_RULE_TEXT;

/// The line a public-record scan field shows, before [`SEED_RULE_TEXT`], when
/// it refuses a seed backup (architect-moh-spec-r1-1213 point 5).
pub const SEED_BACKUP_LINE: &str = refugium_words::variants::SEED_BACKUP_LINE;

/// The fewest consecutive list words the rule refuses.
pub const SEED_RUN: usize = 6;

/// The prefix of a codex32 (ms1) string.
const MS1: &str = "ms1";

/// The length rule's classes (UI §4.6.1 "No field takes an over-long value").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldClass {
    /// A one-line field that holds a name: a participant's or a refuge's.
    Name,
    /// Any other one-line field.
    Line,
    /// A multi-line field: Card strings, a plate, a key record.
    Block,
    /// A password or passphrase field (mr-gui monkey F2).
    Password,
}

impl FieldClass {
    /// The most characters (Unicode scalar values) a field of this class
    /// holds. Every number of the rule is here.
    ///
    /// - Name: 200. No format bounds a name; the longest refuge name mr
    ///   takes is 40 (`SPEC_w14s2_s4_create.md`), and 200 keeps one grapheme
    ///   cluster under parley 0.11.1's 256-character cap.
    /// - Line: 4,096, Linux's PATH_MAX: the longest one-line value is a
    ///   file path ("Save to", "Open from", "Cookie file").
    /// - Block: 16,384, over twice the longest card: 64 mr1 strings of 96
    ///   characters, written in groups of 4, one per line (7,679).
    /// - Password: 100, the cap of a SeedHammer passphrase (BIP-39 sets
    ///   none).
    pub const fn max_chars(self) -> usize {
        match self {
            FieldClass::Name => 200,
            FieldClass::Line => 4_096,
            FieldClass::Block => 16_384,
            FieldClass::Password => 100,
        }
    }
}

/// The length rule's text, for a field of at most `max` characters.
pub fn too_long_text(max: usize) -> String {
    refugium_words::variants::this_is_longer_than_this_field(commas(max as u64))
}

/// Why a text was refused by the length rule: its class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TooLong(pub FieldClass);

impl TooLong {
    /// The rule's text.
    pub fn text(self) -> String {
        too_long_text(self.0.max_chars())
    }
}

/// The length rule on a field's whole text: `Err` when it holds more than
/// `class` takes.
pub fn check_length(text: &str, class: FieldClass) -> Result<(), TooLong> {
    match text.chars().nth(class.max_chars()) {
        Some(_) => Err(TooLong(class)),
        None => Ok(()),
    }
}

/// Why a text was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// The seed rule.
    Seed,
    /// RS-04: the text holds a private key.
    PrivateKey,
}

impl Refused {
    /// The rule's text.
    pub fn text(self) -> &'static str {
        match self {
            Refused::Seed => SEED_RULE_TEXT,
            Refused::PrivateKey => refugium_words::variants::PRIVATE_KEY_TEXT,
        }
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

/// The rules every field keeps, on its whole text: the seed rule first, then
/// RS-04 (no private key).
pub fn check(text: &str) -> Result<(), Refused> {
    check_seed(text)?;
    check_private_key(text)
}

/// The seed rule: `Err` when the text holds a run of [`SEED_RUN`] or more
/// English list words, or a token beginning `ms1`.
fn check_seed(text: &str) -> Result<(), Refused> {
    let ms1 = || text.split_whitespace().flat_map(tokens).any(has_ms1_prefix);
    if holds_run(text, SEED_RUN) || formatted_seed(text) || ms1() {
        return Err(Refused::Seed);
    }
    Ok(())
}

/// The words of the shortest seed phrase.
const PHRASE: usize = 12;

/// Whether the text holds as many list words in a row as a whole phrase has. For text the
/// program wrote itself, where [`SEED_RUN`] words in a row can be a sentence.
pub(crate) fn holds_phrase(text: &str) -> bool {
    holds_run(text, PHRASE)
}

/// The words of one whitespace piece, without a list number or punctuation around them.
fn tokens(piece: &str) -> impl Iterator<Item = &str> {
    piece
        .split([',', ';', ':', '=', '|'])
        .map(|part| after_list_number(part).trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|token| !token.is_empty())
}

/// Whether the text holds `least` English list words in a row.
fn holds_run(text: &str, least: usize) -> bool {
    let mut run = 0;
    let mut after_number = false;
    for piece in text.split_whitespace() {
        // A spaced list marker like "3 - gas" includes the dash.
        let list_dash = after_number && piece == "-";
        after_number = piece.bytes().all(|b| b.is_ascii_digit());
        if list_dash {
            continue;
        }
        if !piece.chars().any(char::is_alphanumeric) {
            run = 0;
            continue;
        }
        for token in tokens(piece) {
            run = if is_list_word(token) { run + 1 } else { 0 };
            if run >= least {
                return true;
            }
        }
    }
    false
}

/// The characters that can stand between the words of one piece in [`formatted_seed`].
const JOINTS: [char; 15] = [
    '|', '\u{ff5c}', '.', '+', '_', '-', '\u{2013}', '\u{2014}', '(', ')', ',', ';', ':', '=', '/',
];

/// The list words of `piece` between [`JOINTS`], added to `run`; whether it reached
/// [`SEED_RUN`]. A bare digit stays with its word, and a seat such as `@3` is no list number.
fn joined_run(piece: &str, run: &mut usize) -> bool {
    piece.split(JOINTS).any(|part| {
        let word = match part.strip_prefix('#') {
            Some(rest) => rest.trim_start_matches(|c: char| c.is_ascii_digit()),
            None => after_list_number(part),
        }
        .trim_matches(|c: char| !c.is_alphanumeric());
        if !word.is_empty() {
            *run = if is_list_word(word) { *run + 1 } else { 0 };
        }
        *run >= SEED_RUN
    })
}

/// Whether the text is one path from a root, a home, a drive or a share.
fn is_path(text: &str) -> bool {
    let b = text.as_bytes();
    let drive = b.first().is_some_and(u8::is_ascii_alphabetic)
        && b.get(1) == Some(&b':')
        && matches!(b.get(2), Some(b'/' | b'\\'));
    !text.contains(['\n', '\r'])
        && (drive
            || ["/", "~/", "./", "../", "\\\\", "file://"]
                .iter()
                .any(|r| text.starts_with(r)))
}

/// Numbered printouts and words with separators between them, beside [`holds_run`].
fn formatted_seed(text: &str) -> bool {
    let text = text.trim();
    let mut run = 0;
    if is_path(text) {
        // Each folder and file name alone, and the names that are one word each in a row: words
        // of neighbouring folder names are no phrase, and a folder name can hold a space.
        let mut single = 0;
        return text.split(['/', '\\']).map(str::trim).any(|name| {
            run = 0;
            single = match name {
                "" => single,
                _ if is_list_word(name) => single + 1,
                _ => 0,
            };
            single >= SEED_RUN || name.split_whitespace().any(|p| joined_run(p, &mut run))
        });
    }
    let mut marker = false;
    for piece in text.split_whitespace() {
        if marker
            && matches!(
                piece,
                "-" | "--" | "\u{2013}" | "\u{2014}" | "." | ":" | ")"
            )
        {
            marker = false;
            continue;
        }
        let number = piece
            .trim_start_matches(['(', '#'])
            .trim_end_matches(['.', ')', '/', ':']);
        marker = !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit());
        if marker || matches!(piece, "|" | "/" | "\u{ff5c}") {
            continue;
        }
        if !piece.chars().any(char::is_alphanumeric) {
            run = 0;
        } else if joined_run(piece, &mut run) {
            return true;
        }
    }
    false
}

/// How an extended private key begins (SLIP-132), in either case.
// not words: the beginnings a key is matched by, never shown
const PRIVATE_KEY_BEGINNINGS: [&str; 6] = ["xprv", "tprv", "yprv", "zprv", "uprv", "vprv"];

/// A run of letters and digits this long that begins so holds part of a key;
/// a shorter one holds nothing of it, so a name such as "xprv notes" stays.
const PRIVATE_KEY_RUN: usize = 20;

/// The characters of an extended key.
const EXTENDED_KEY_CHARS: usize = 111;

/// The characters of a WIF key, uncompressed and compressed, each with the
/// first characters its version byte (0x80 or 0xEF) can give.
const WIF_FORMS: [(usize, &[u8]); 2] = [(51, b"59"), (52, b"KLc")];

/// RS-04: `Err` when the text holds a private key, by either rule below.
pub(crate) fn check_private_key(text: &str) -> Result<(), Refused> {
    if has_private_key_beginning(text) || holds_checked_private_key(text) {
        return Err(Refused::PrivateKey);
    }
    Ok(())
}

/// Rule 1: a run of ASCII letters and digits, of [`PRIVATE_KEY_RUN`] or more,
/// begins as an extended private key does (whole, cut short or mistyped).
fn has_private_key_beginning(text: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|run| run.len() >= PRIVATE_KEY_RUN)
        .any(|run| {
            PRIVATE_KEY_BEGINNINGS
                .iter()
                .any(|b| run[..b.len()].eq_ignore_ascii_case(b))
        })
}

/// Rule 2: with all but ASCII letters and digits taken out (so that spaces,
/// line ends and the like inside a key do not hide it), some characters in a
/// row check as base58check and are a WIF key or an extended private key,
/// under whatever version bytes.
pub(crate) fn holds_checked_private_key(text: &str) -> bool {
    // Sized first, so it never grows into a new block and frees a copy.
    let mut joined = Zeroizing::new(String::with_capacity(text.len()));
    joined.extend(text.chars().filter(char::is_ascii_alphanumeric));
    (0..joined.len()).any(|at| {
        let rest = &joined[at..];
        is_wif_at_start(rest) || is_extended_private_key_at_start(rest)
    })
}

/// The bytes of `chars`, when they check as base58check.
fn base58_checked(chars: &str) -> Option<Zeroizing<Vec<u8>>> {
    let base58_alphabet = |b: u8| b.is_ascii_alphanumeric() && !b"0OIl".contains(&b);
    if !chars.bytes().all(base58_alphabet) {
        return None;
    }
    base58::decode_check(chars).ok().map(Zeroizing::new)
}

/// A WIF key: the version 0x80 or 0xEF, then 32 bytes of key, then for a
/// compressed one the byte 1.
fn is_wif_at_start(rest: &str) -> bool {
    WIF_FORMS.iter().any(|&(len, first)| {
        rest.get(..len)
            .filter(|c| first.contains(&c.as_bytes()[0]))
            .and_then(base58_checked)
            .is_some_and(|d| {
                matches!(d[0], 0x80 | 0xef) && (d.len() == 33 || (d.len() == 34 && d[33] == 1))
            })
    })
}

/// An extended key of 78 bytes whose 46th, before the key itself, is 0: a
/// private key (a public one has 2 or 3 there).
fn is_extended_private_key_at_start(rest: &str) -> bool {
    rest.get(..EXTENDED_KEY_CHARS)
        .and_then(base58_checked)
        .is_some_and(|d| d.len() == 78 && d[45] == 0)
}

/// The seed rule for a field that takes public records (Restore's scan field
/// and its steps 2 to 4 entry fields): [`check`], and also `Err` when a
/// whitespace piece is a SeedQR's digits ([`is_seedqr_piece`]), when the text
/// holds a control character other than a tab or a line end (a binary QR read
/// as text), and, at Enter (`at_enter`), when every word is a list word (a
/// word-list QR with one word per line: a scanner ends each line with Enter).
/// No public record takes any of these forms (a card digest is 16 hex
/// digits). Other fields keep [`check`] alone: a txid or block hash is 64 hex
/// digits and a height is digits.
pub fn check_public_record(text: &str, at_enter: bool) -> Result<(), Refused> {
    check_seed(text)?;
    if text.split_whitespace().any(is_seedqr_piece)
        || text.chars().any(|c| c.is_control() && !is_rule_space(c))
        || (at_enter && only_list_words(text))
    {
        return Err(Refused::Seed);
    }
    check_private_key(text)
}

/// 48 or 96 decimal digits (a Standard SeedQR), or 32 or 64 hex digits (a
/// CompactSeedQR from a hex-mode reader); not 32 hex digits whose two halves
/// are equal (one card digest scanned twice).
fn is_seedqr_piece(piece: &str) -> bool {
    let digits = piece.bytes().all(|b| b.is_ascii_digit());
    let hex = piece.bytes().all(|b| b.is_ascii_hexdigit());
    (digits && matches!(piece.len(), 48 | 96))
        || (hex && piece.len() == 64)
        || (hex && piece.len() == 32 && !piece[..16].eq_ignore_ascii_case(&piece[16..]))
}

/// Whether the text has a word and every word is a list word (words as
/// [`check`] splits them; a list's number is not a word).
fn only_list_words(text: &str) -> bool {
    let mut any = false;
    for piece in text.split_whitespace() {
        for part in piece.split([',', ';', ':', '=', '|']) {
            let token = after_list_number(part).trim_matches(|c: char| !c.is_alphanumeric());
            if token.is_empty() {
                continue;
            }
            if !is_list_word(token) {
                return false;
            }
            any = true;
        }
    }
    any
}

/// What a public-record scan field shows after a refusal: the line, then the
/// seed rule's text.
pub fn public_record_refusal_text() -> String {
    format!("{SEED_BACKUP_LINE} {SEED_RULE_TEXT}")
}

/// Skip list markers at the start of each word, including in `1.bacon,2.flag`.
/// Leave seat references (`@3`) and numbers embedded in other words intact.
fn after_list_number(piece: &str) -> &str {
    let digits = piece.strip_prefix(['(', '[', '#']).unwrap_or(piece);
    let rest = digits.trim_start_matches(|c: char| c.is_ascii_digit());
    if rest.len() == digits.len() {
        return piece;
    }
    if piece.starts_with('(') {
        return rest.strip_prefix(')').unwrap_or(piece);
    }
    if piece.starts_with('[') {
        return rest.strip_prefix(']').unwrap_or(piece);
    }
    if rest.is_empty() {
        return rest;
    }
    rest.strip_prefix(['.', ')', '-']).unwrap_or(piece)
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

#[test]
fn key_prefix_needs_twenty_alphanumeric_characters() {
    for prefix in PRIVATE_KEY_BEGINNINGS {
        let short = format!("{prefix}{}", "A".repeat(15));
        assert!(check_private_key(&short).is_ok());
        assert!(check_private_key(&format!("{short}A")).is_err());
    }
}
