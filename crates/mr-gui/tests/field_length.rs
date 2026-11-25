//! The length rule (UI §4.6.1 "No field takes an over-long value"; the
//! mr-gui monkey finding F2): every guarded field refuses and clears a text
//! longer than its class takes, says so, and leaves the clipboard alone; the
//! seed rule still wins on a text both refuse. On Slint's testing backend,
//! through the real fields: the parts' own window for the rule, the app's
//! window for which class each field is.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::rc::Rc;

use common::has_label;
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use i_slint_core::platform::Clipboard as Which;
use mr_gui::clipboard::Clipboard;
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{AppWindow, CreateBridge, RestoreBridge, RoundPartsWindow, ShellBridge};
use refugium_node::fake::ScriptedCore;
use refugium_view::create::menu;
use refugium_view::fixtures;
use refugium_view::route::Route as ViewRoute;
use slint::ComponentHandle;
use slint::platform::{Key, WindowEvent};

/// The rule's texts, verbatim, one per class.
const NAME_TEXT: &str = "This is longer than this field takes: at most 200 characters. \
The field was cleared; nothing of it was kept.";
const LINE_TEXT: &str = "This is longer than this field takes: at most 4,096 characters. \
The field was cleared; nothing of it was kept.";
const BLOCK_TEXT: &str = "This is longer than this field takes: at most 16,384 characters. \
The field was cleared; nothing of it was kept.";
/// §4.6.1's seed-rule text, verbatim.
const SEED_RULE: &str = "This looks like seed words. Refugium Wallet never takes cold seeds here. If these are the words of one of your cold seeds, treat that seed as exposed: before any deposit, make a new seed for its seat; if the Refugium holds coins, plan a move (Recovery manual).";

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

fn init() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_no_event_loop);
}

fn parts_window() -> RoundPartsWindow {
    init();
    let w = RoundPartsWindow::new().unwrap();
    w.window().set_size(slint::LogicalSize::new(900.0, 700.0));
    mr_gui::round_fields::install(&w, Rc::new(PlatformClipboard));
    w.show().unwrap();
    w
}

/// Ctrl+V, as a user pastes.
fn paste(w: &slint::Window) {
    w.dispatch_event(WindowEvent::KeyPressed {
        text: Key::Control.into(),
    });
    w.dispatch_event(WindowEvent::KeyPressed { text: "v".into() });
    w.dispatch_event(WindowEvent::KeyReleased { text: "v".into() });
    w.dispatch_event(WindowEvent::KeyReleased {
        text: Key::Control.into(),
    });
}

/// The app's window over a scripted Core (never started), on `route`.
fn app_on(route: ViewRoute) -> AppWindow {
    init();
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    let sc = ScriptedCore::new();
    std::mem::forget(shell::install_round(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    ));
    app.show().unwrap();
    app.global::<ShellBridge>()
        .invoke_navigate(shell::to_ui(route));
    app
}

fn fields(app: &AppWindow, label: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(app, label)
        .filter(|e| e.accessible_role() == Some(AccessibleRole::TextInput))
        .collect()
}

/// Type `text` into the `nth` field labelled `label` (one edit, as a paste
/// that replaces the field's text), and return what the field then holds.
fn edit(app: &AppWindow, label: &str, nth: usize, text: &str) -> String {
    let f = fields(app, label);
    let e = f
        .get(nth)
        .unwrap_or_else(|| panic!("no field {label:?} number {nth}: {} found", f.len()));
    e.set_accessible_value(text.to_owned());
    e.accessible_value().unwrap_or_default().to_string()
}

/// How many times the window shows `text`.
fn shown(app: &AppWindow, text: &str) -> usize {
    ElementHandle::find_by_accessible_label(app, text).count()
}

/// A field takes exactly `max` characters and refuses one more, with `text`
/// shown once more than before (under this field).
fn takes_at_most(app: &AppWindow, label: &str, nth: usize, max: usize, unit: &str, text: &str) {
    let before = shown(app, text);
    let at = unit.repeat(max);
    assert_eq!(
        edit(app, label, nth, &at).chars().count(),
        max,
        "{label:?} number {nth} keeps {max} characters"
    );
    assert_eq!(shown(app, text), before, "no refusal at the limit");
    let over = unit.repeat(max + 1);
    assert_eq!(
        edit(app, label, nth, &over),
        "",
        "{label:?} number {nth} clears {} characters",
        max + 1
    );
    assert_eq!(
        shown(app, text),
        before + 1,
        "{label:?} number {nth}: the rule's text is shown under it"
    );
}

/// Create's owner-heir example through step 2 (UI §8.3), ready for step 3.
fn owner_heir_step_2(b: &CreateBridge) {
    b.invoke_choose_preset("owner-heir".into());
    assert!(b.invoke_open_step(2));
    let a = slint::Model::row_data(&b.get_rows(), 0).unwrap().id;
    b.invoke_tick_row_role(a, common::role_index("creator"), true);
    b.invoke_set_name(a, "Ann".into());
    b.invoke_toggle_row_letter(a, common::role_index("creator"), "B".into());
    let h = slint::Model::row_data(&b.get_rows(), 1).unwrap().id;
    b.invoke_tick_row_role(h, common::role_index("heir"), true);
    b.invoke_set_name(h, "Ben".into());
    b.invoke_toggle_row_letter(h, common::role_index("heir"), "P".into());
    b.invoke_choose_seed(0, "B".into());
    b.invoke_choose_seed(1, "P".into());
}

#[test]
fn length_rule_refuses_and_clears_a_long_paste_and_keeps_the_clipboard() {
    let w = parts_window();
    // At the limit: kept.
    let at = "a".repeat(4_096);
    PlatformClipboard.set_text(&at);
    paste(w.window());
    assert_eq!(w.get_field_text().chars().count(), 4_096);
    assert!(!has_label(&w, LINE_TEXT));
    // One more character pasted: refused, cleared, the text shown, and the
    // clipboard still holds the paste (not a secret).
    PlatformClipboard.set_text("b");
    paste(w.window());
    assert_eq!(w.get_field_text(), "", "the field is cleared");
    assert!(has_label(&w, LINE_TEXT), "the rule's text is shown");
    assert_eq!(PlatformClipboard.text().as_deref(), Some("b"));
    // A 100,000-character paste into the empty field: the same.
    let long = "1".repeat(100_000);
    PlatformClipboard.set_text(&long);
    paste(w.window());
    assert_eq!(w.get_field_text(), "");
    assert!(has_label(&w, LINE_TEXT));
    assert_eq!(PlatformClipboard.text().map(|t| t.len()), Some(100_000));
}

#[test]
fn length_rule_counts_characters_not_bytes() {
    let w = parts_window();
    // 4,096 two-byte characters (8,192 bytes): kept.
    PlatformClipboard.set_text(&"é".repeat(4_096));
    paste(w.window());
    assert_eq!(w.get_field_text().chars().count(), 4_096);
    assert!(!has_label(&w, LINE_TEXT));
}

#[test]
fn length_rule_seed_rule_wins_on_a_text_both_refuse() {
    let w = parts_window();
    let text = format!("bacon bacon bacon bacon bacon bacon {}", "a".repeat(5_000));
    PlatformClipboard.set_text(&text);
    paste(w.window());
    assert_eq!(w.get_field_text(), "");
    assert!(
        has_label(&w, SEED_RULE),
        "the seed rule's text, not the length rule's"
    );
    assert!(!has_label(&w, LINE_TEXT));
    assert!(
        PlatformClipboard.text().is_none_or(|t| t.is_empty()),
        "the seed rule still clears the clipboard"
    );
}

#[test]
fn length_rule_create_names_take_200() {
    let app = app_on(ViewRoute::CreateSetup);
    let b = app.global::<CreateBridge>();
    b.invoke_choose_preset("owner-heir".into());
    assert!(b.invoke_open_step(2));
    assert_eq!(
        fields(&app, "Name").len(),
        2,
        "two participants' Name fields"
    );
    for nth in 0..2 {
        takes_at_most(&app, "Name", nth, 200, "a", NAME_TEXT);
        let row = slint::Model::row_data(&b.get_rows(), nth).unwrap();
        assert_eq!(row.name, "", "the refused name does not reach the model");
    }
}

#[test]
fn length_rule_build_my_own_person_name_takes_200() {
    let app = app_on(ViewRoute::CreateSetup);
    let b = app.global::<CreateBridge>();
    b.invoke_choose_preset(menu::BMO_CARD.into());
    assert!(b.invoke_open_step(2));
    if fields(&app, "Name").is_empty() {
        b.invoke_add_person();
    }
    takes_at_most(&app, "Name", 0, 200, "a", NAME_TEXT);
}

#[test]
fn length_rule_refuge_name_takes_200() {
    let app = app_on(ViewRoute::CreateSetup);
    let b = app.global::<CreateBridge>();
    b.invoke_choose_preset(menu::BMO_CARD.into());
    assert!(b.invoke_open_step(3));
    b.invoke_add_refuge(0);
    takes_at_most(&app, "Refuge name", 0, 200, "a", NAME_TEXT);
}

#[test]
fn length_rule_restore_card_takes_a_whole_card_and_refuses_past_16384() {
    let app = app_on(ViewRoute::Restore);
    let r = app.global::<RestoreBridge>();
    assert!(r.invoke_open_step(2));
    // The longest card (UI §4.6.1): 64 strings of 96 characters, groups of
    // 4, one per line: 7,679 characters, kept whole.
    let string = format!("mr1q {}", vec!["qqqq"; 23].join(" "));
    assert_eq!(string.chars().count(), 119);
    let card = vec![string; 64].join("\n");
    assert_eq!(card.chars().count(), 7_679);
    assert_eq!(edit(&app, "Refugium plate strings", 0, &card), card);
    assert!(!has_label(&app, BLOCK_TEXT));
    takes_at_most(&app, "Refugium plate strings", 0, 16_384, "q", BLOCK_TEXT);
    // A one-line field of the same step is a Line.
    takes_at_most(
        &app,
        "Refugium digest (in your kit notes: 'card digest')",
        0,
        4_096,
        "0",
        LINE_TEXT,
    );
}

#[test]
fn length_rule_restore_plate_is_a_block() {
    let app = app_on(ViewRoute::Restore);
    let r = app.global::<RestoreBridge>();
    assert!(r.invoke_open_step(2));
    assert!(r.invoke_open_step(3));
    if slint::Model::row_count(&r.get_plates()) == 0 {
        r.invoke_add_plate();
    }
    takes_at_most(&app, "Key plate", 0, 16_384, "q", BLOCK_TEXT);
}

#[test]
fn length_rule_create_key_field_is_a_block() {
    let app = app_on(ViewRoute::CreateSetup);
    let b = app.global::<CreateBridge>();
    owner_heir_step_2(&b);
    assert!(b.invoke_open_step(3));
    let seat = slint::Model::row_data(&b.get_seats(), 0).unwrap();
    // The field's spoken label when it has one (GuardedField `spoken`).
    let label = if seat.key_spoken.is_empty() {
        seat.key_label
    } else {
        seat.key_spoken
    }
    .to_string();
    takes_at_most(&app, &label, 0, 16_384, "q", BLOCK_TEXT);
}

#[test]
fn length_rule_counts_scalar_values_not_utf16_units_or_graphemes() {
    // 4,096 emoji: 4,096 scalar values (8,192 UTF-16 units): kept.
    let w = parts_window();
    PlatformClipboard.set_text(&"\u{1F600}".repeat(4_096));
    paste(w.window());
    assert_eq!(w.get_field_text().chars().count(), 4_096);
    assert!(
        !has_label(&w, LINE_TEXT),
        "4,096 emoji are within the limit"
    );
    // 2,049 letters each with a combining mark: 2,049 graphemes but 4,098
    // scalar values: refused and cleared.
    let w = parts_window();
    PlatformClipboard.set_text(&"e\u{301}".repeat(2_049));
    paste(w.window());
    assert_eq!(
        w.get_field_text(),
        "",
        "4,098 scalar values are over the limit"
    );
    assert!(has_label(&w, LINE_TEXT));
}
