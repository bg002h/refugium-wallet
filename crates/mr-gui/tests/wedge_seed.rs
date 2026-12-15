//! A seed typed one key at a time (a keyboard-wedge scanner) or pasted whole
//! into a guarded field: the field stays refused, with its warning, until
//! Enter or focus loss; a public-record scan field also refuses a SeedQR in
//! digits or hex. SECRET ids moh-arch-wedge-seed-warning-erased and
//! moh-triage-seedqr-digits-never-refused.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::rc::Rc;

use common::has_label;
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use i_slint_core::platform::Clipboard as Which;
use mr_gui::clipboard::Clipboard;
use mr_gui::ui::RoundPartsWindow;
use refugium_view::field_guard::{SEED_BACKUP_LINE, SEED_RULE_TEXT};
use slint::ComponentHandle;
use slint::platform::{Key, WindowEvent};

struct PlatformClipboard;

fn with_platform<R>(f: impl FnOnce(&dyn slint::platform::Platform) -> R) -> R {
    i_slint_core::context::with_global_context(
        || Err(slint::PlatformError::NoPlatform),
        |ctx| f(ctx.platform()),
    )
    .unwrap()
}

impl Clipboard for PlatformClipboard {
    fn text(&self) -> Option<String> {
        with_platform(|p| p.clipboard_text(Which::DefaultClipboard))
    }
    fn set_text(&self, text: &str) {
        with_platform(|p| p.set_clipboard_text(text, Which::DefaultClipboard));
    }
    fn set_text_excluded(&self, text: &str) {
        self.set_text(text);
    }
    fn clear(&self) {
        with_platform(|p| p.set_clipboard_text("", Which::DefaultClipboard));
    }
}

fn window(public_record: bool) -> RoundPartsWindow {
    i_slint_backend_testing::init_no_event_loop();
    let w = RoundPartsWindow::new().unwrap();
    w.window().set_size(slint::LogicalSize::new(900.0, 700.0));
    w.set_public_record(public_record);
    mr_gui::round_fields::install(&w, Rc::new(PlatformClipboard));
    w.show().unwrap();
    w
}

/// Back to a clean field with no warning, on the same window (the testing
/// platform starts once per test): Enter ends a refusal, an accepted key
/// drops the warning.
fn reset(w: &RoundPartsWindow) {
    enter(w);
    type_all(w, "x");
    w.set_field_text("".into());
}

fn key(w: &slint::Window, text: slint::SharedString) {
    w.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    w.dispatch_event(WindowEvent::KeyReleased { text });
}

fn type_all(w: &RoundPartsWindow, s: &str) {
    for c in s.chars() {
        key(w.window(), c.to_string().into());
    }
}

fn paste(w: &RoundPartsWindow, s: &str) {
    PlatformClipboard.set_text(s);
    let win = w.window();
    win.dispatch_event(WindowEvent::KeyPressed {
        text: Key::Control.into(),
    });
    win.dispatch_event(WindowEvent::KeyPressed { text: "v".into() });
    win.dispatch_event(WindowEvent::KeyReleased { text: "v".into() });
    win.dispatch_event(WindowEvent::KeyReleased {
        text: Key::Control.into(),
    });
}

fn enter(w: &RoundPartsWindow) {
    key(w.window(), Key::Return.into());
}

fn public_message() -> String {
    format!("{SEED_BACKUP_LINE} {SEED_RULE_TEXT}")
}

const WORD: &str = "abandon";
const ZERO_ENTROPY_24: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon art";
const MS1: &str = "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw";

fn fifteen_words() -> String {
    let mut s = [WORD; 14].join(" ");
    s.push_str(" address");
    s
}

/// The invariant: the warning shows and the field holds nothing.
fn refused(w: &RoundPartsWindow, message: &str, what: &str) {
    assert_eq!(
        w.get_field_text(),
        "",
        "{what}: the field holds a remainder"
    );
    assert!(has_label(w, message), "{what}: the warning is missing");
}

#[test]
fn wedge_ms1_typed_one_key_at_a_time() {
    let w = window(false);
    type_all(&w, MS1);
    refused(&w, SEED_RULE_TEXT, "ms1");
}

#[test]
fn wedge_15_words_typed_one_key_at_a_time() {
    let w = window(false);
    type_all(&w, &fifteen_words());
    refused(&w, SEED_RULE_TEXT, "15 words");
}

#[test]
fn wedge_24_words_typed_one_key_at_a_time() {
    let w = window(false);
    type_all(&w, ZERO_ENTROPY_24);
    refused(&w, SEED_RULE_TEXT, "24 words");
}

#[test]
fn wedge_seed_pasted_whole_is_refused() {
    let w = window(false);
    for (what, s) in [
        ("ms1", MS1.to_owned()),
        ("15 words", fifteen_words()),
        ("24 words", ZERO_ENTROPY_24.to_owned()),
    ] {
        paste(&w, &s);
        refused(&w, SEED_RULE_TEXT, what);
        reset(&w);
    }
}

#[test]
fn wedge_enter_ends_the_refusal() {
    let w = window(false);
    type_all(&w, MS1);
    refused(&w, SEED_RULE_TEXT, "ms1");
    // The scanner's trailing Enter: the refusal ends, the warning stays.
    enter(&w);
    refused(&w, SEED_RULE_TEXT, "after Enter");
    type_all(&w, "ok");
    assert_eq!(w.get_field_text(), "ok", "the next scan is taken");
    assert!(
        !has_label(&w, SEED_RULE_TEXT),
        "an accepted edit drops the warning"
    );
}

#[test]
fn wedge_enter_applies_the_seed_rule_to_the_whole_value() {
    let w = window(false);
    // A value that reached the field without an edit (set by the page).
    w.set_field_text(MS1.into());
    enter(&w);
    refused(&w, SEED_RULE_TEXT, "Enter on ms1");
}

#[test]
fn wedge_ordinary_field_keeps_digits_and_hex() {
    // Not every field is a public-record field: a block hash or a txid in
    // another field is 64 hex digits, a height is digits.
    let w = window(false);
    let s = "00000000000000000000000000000000000000000000000000000000000000ab";
    paste(&w, s);
    assert_eq!(w.get_field_text(), s);
    assert!(!has_label(&w, SEED_RULE_TEXT));
}

#[test]
fn moh_public_scan_refuses_seed_backups() {
    let digits96 = "0".repeat(94) + "03";
    let digits48 = "0".repeat(46) + "03";
    let hex64 = "00000000000000000000000000000000000000000000000000000000000000AB".to_owned();
    let hex32 = "0123456789abcdeffedcba9876543210".to_owned();
    let cases = [
        ("ms1", MS1.to_owned()),
        ("15 words", fifteen_words()),
        ("24 words", ZERO_ENTROPY_24.to_owned()),
        ("96 digits", digits96),
        ("48 digits", digits48),
        ("64 hex", hex64),
        ("32 hex", hex32),
    ];
    let msg = public_message();
    let w = window(true);
    for (what, s) in &cases {
        type_all(&w, s);
        refused(&w, &msg, &format!("{what} typed one key per edit"));
        enter(&w);
        refused(&w, &msg, &format!("{what} after the trailing Enter"));

        reset(&w);
        assert!(!has_label(&w, &msg), "reset left the warning");

        paste(&w, s);
        refused(&w, &msg, &format!("{what} pasted whole"));
        reset(&w);
    }
    // MOH K2: the page check's field is a public-record field, so every leg above holds for it.
    assert!(w.get_k2_public_record(), "K2's field refuses seed backups");
}

#[test]
fn moh_public_scan_takes_public_records() {
    let w = window(true);
    // A card digest (16 hex digits) and an mr1 start are public records.
    for s in ["0123456789abcdef", "mr1qqqqqqqqqqqqqqqqqqqq"] {
        w.set_field_text("".into());
        type_all(&w, s);
        assert_eq!(w.get_field_text(), s);
        assert!(!has_label(&w, &public_message()));
    }
}

// ---- rw#305 r1 rows (architect-rw305-r1-1213) ----

/// Run the change handlers an event loop runs between events.
fn pump() {
    slint::platform::update_timers_and_animations();
}

fn chord(w: &RoundPartsWindow, mods: &[Key], k: &str) {
    let win = w.window();
    for m in mods {
        win.dispatch_event(WindowEvent::KeyPressed { text: (*m).into() });
    }
    win.dispatch_event(WindowEvent::KeyPressed { text: k.into() });
    win.dispatch_event(WindowEvent::KeyReleased { text: k.into() });
    for m in mods.iter().rev() {
        win.dispatch_event(WindowEvent::KeyReleased { text: (*m).into() });
    }
}

/// s1 I-1: a tab or a line end is not a control character for the rule.
#[test]
fn public_scan_takes_a_record_pasted_with_cr_or_tab() {
    let w = window(true);
    for s in ["mr1qqqqqqqqqqqqqqqqqqqq\r\n", "0123456789abcdef\tmr1qqqq"] {
        paste(&w, s);
        assert!(
            !has_label(&w, &public_message()),
            "{s:?}: the seed-backup card"
        );
        assert_ne!(w.get_field_text(), "", "{s:?}: the field was cleared");
        assert_eq!(
            PlatformClipboard.text().as_deref(),
            Some(s),
            "{s:?}: the clipboard was cleared"
        );
        w.set_field_text("".into());
    }
}

/// s2 I-3: any other control character (a binary QR read as text) is refused.
#[test]
fn public_scan_refuses_a_control_character() {
    let w = window(true);
    paste(&w, "mr1qqqq\u{1}qqqq");
    refused(&w, &public_message(), "a control character");
}

/// s1 I-2: the SeedQR test runs on each whitespace piece.
#[test]
fn public_scan_refuses_a_seedqr_beside_a_record() {
    let w = window(true);
    type_all(&w, "mk1qqqq ");
    type_all(&w, &("0".repeat(46) + "03"));
    refused(&w, &public_message(), "48 digits typed after a record");
    enter(&w);
    assert_eq!(w.get_accepted_count(), 0, "Enter submitted a value");
    enter(&w);
    paste(&w, &format!("mk1qqqq\n{}", "0".repeat(94) + "03"));
    refused(&w, &public_message(), "96 digits pasted after a record");
}

/// s1 M-1: one card digest scanned twice with no Enter is not a seed backup.
#[test]
fn public_scan_takes_one_digest_scanned_twice() {
    let w = window(true);
    let twice = "0123456789abcdef0123456789ABCDEF";
    type_all(&w, twice);
    assert_eq!(w.get_field_text(), twice);
    assert!(!has_label(&w, &public_message()));
}

/// s1 I-4: a word-list QR with one word per line, each line ended by Enter.
#[test]
fn public_scan_refuses_words_one_per_line_at_enter() {
    let w = window(true);
    for i in 1..=12 {
        type_all(&w, &format!("{i}. abandon"));
        enter(&w);
    }
    assert_eq!(
        w.get_accepted_count(),
        0,
        "submitted {:?}",
        w.get_accepted_text()
    );
    refused(&w, &public_message(), "12 words one per line");
    // A record is still taken at Enter.
    enter(&w);
    type_all(&w, "mr1qqqq");
    enter(&w);
    assert_eq!(w.get_accepted_text(), "mr1qqqq|");
}

/// RW-15 R15a (grade-daybreak-rw-1214): at Enter, a public-record field of
/// list words only is refused whatever list numbers or `|` separate them; the
/// same words typed without Enter stay (fewer than 6 words).
#[test]
fn public_scan_refuses_numbered_and_piped_words_at_enter() {
    let msg = public_message();
    let w = window(true);
    let mut taken = Vec::new();
    for s in [
        "1.bacon,2.flag,3.gas",
        "(1) bacon",
        "bacon|flag|gas",
        "(1) bacon (2) flag (3) gas",
    ] {
        type_all(&w, s);
        assert_eq!(w.get_field_text(), s, "{s}: typed, no Enter");
        let before = w.get_accepted_count();
        enter(&w);
        if w.get_accepted_count() != before
            || !w.get_field_text().is_empty()
            || !has_label(&w, &msg)
        {
            taken.push(s);
        }
        reset(&w);
    }
    assert!(taken.is_empty(), "taken at Enter: {taken:?}");
}

/// s1 I-3 (option a): Ctrl+Z, Ctrl+Shift+Z and Ctrl+Y do nothing in a
/// guarded field, so a refusal's stale undo item is never reached.
#[test]
fn guarded_field_takes_no_undo_or_redo() {
    let w = window(false);
    paste(&w, MS1);
    pump();
    chord(&w, &[Key::Control], "z");
    pump();
    assert_eq!(w.get_field_text(), "", "undo after a refused paste");
    enter(&w);
    type_all(&w, MS1);
    pump();
    chord(&w, &[Key::Control], "z");
    pump();
    assert_eq!(w.get_field_text(), "", "undo after a latched scan");
    enter(&w);
    pump();
    type_all(&w, "abc");
    pump();
    chord(&w, &[Key::Control], "z");
    chord(&w, &[Key::Control], "z");
    chord(&w, &[Key::Control, Key::Shift], "Z");
    chord(&w, &[Key::Control], "y");
    pump();
    assert_eq!(w.get_field_text(), "abc", "undo or redo changed the field");
}

/// s2 I-1 and s1 M-3: neither a latched Enter nor a second Enter (a CR+LF
/// suffix) submits; the next value does.
#[test]
fn latched_enter_submits_nothing() {
    let w = window(false);
    type_all(&w, MS1);
    enter(&w);
    enter(&w);
    assert_eq!(
        w.get_accepted_count(),
        0,
        "submitted {:?}",
        w.get_accepted_text()
    );
    type_all(&w, "ok");
    enter(&w);
    assert_eq!(w.get_accepted_text(), "ok|");
}

/// s2 M-1: focus loss ends the latch.
#[test]
fn focus_loss_ends_the_latch() {
    let w = window(false);
    type_all(&w, "ms1");
    refused(&w, SEED_RULE_TEXT, "ms1");
    key(w.window(), Key::Tab.into());
    key(w.window(), Key::Backtab.into());
    type_all(&w, "ok");
    assert_eq!(w.get_field_text(), "ok", "the latch outlived focus loss");
}

/// s1 M-2: a too-long paste while latched keeps the seed warning.
#[test]
fn paste_while_latched_keeps_the_warning() {
    let w = window(false);
    type_all(&w, "ms1");
    paste(&w, &"x".repeat(5000));
    assert_eq!(w.get_field_text(), "");
    assert!(
        has_label(&w, SEED_RULE_TEXT),
        "the seed warning was replaced"
    );
}

/// s1 I-5: a multi-line public-record field keeps the multi-line length class.
#[test]
fn public_record_block_field_keeps_its_length_class() {
    let w = window(true);
    w.set_multi_line(true);
    let card = ["mr1q qqqq qqqq qqqq"; 300].join("\n");
    paste(&w, &card);
    assert_eq!(
        w.get_field_text().len(),
        card.len(),
        "a long card was refused"
    );
}

/// A refusal at Enter drops the keys up to the next Enter, as an edit's does
/// (the next lines of a word-per-line QR).
#[test]
fn enter_refusal_drops_keys_until_the_next_enter() {
    let w = window(true);
    type_all(&w, "abandon");
    enter(&w);
    refused(&w, &public_message(), "one list word at Enter");
    type_all(&w, "2. abandon");
    refused(&w, &public_message(), "the next line");
    enter(&w);
    type_all(&w, "mr1qqqq");
    assert_eq!(w.get_field_text(), "mr1qqqq");
}

/// s2 I-2 (Decision 2): an edit that reaches an unfocused field (through
/// its accessible value, as the screen tour sets one) refuses and does not
/// latch.
#[test]
fn unfocused_field_does_not_latch() {
    let w = window(false);
    let f2 = ElementHandle::find_by_accessible_label(&w, "Second field")
        .find(|e| e.accessible_role() == Some(AccessibleRole::TextInput))
        .unwrap();
    f2.set_accessible_value(MS1);
    assert_eq!(w.get_field2_text(), "");
    f2.set_accessible_value("ok");
    assert_eq!(w.get_field2_text(), "ok", "an unfocused field latched");
}
