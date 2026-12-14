//! A seed typed one key at a time (a keyboard-wedge scanner) or pasted whole
//! into a guarded field: the field stays refused, with its warning, until
//! Enter or focus loss; a public-record scan field also refuses a SeedQR in
//! digits or hex. SECRET ids moh-arch-wedge-seed-warning-erased and
//! moh-triage-seedqr-digits-never-refused.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::rc::Rc;

use common::has_label;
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
    let hex32 = "0123456789abcdef0123456789abcdef".to_owned();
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
