//! The round's shared field and panel widgets (plan lane D23, phase D23-1;
//! UI spec §4.6.1 "No other field takes a seed", §4.1.1 "Showing an
//! `Outcome`"), on Slint's testing backend. No round screen exists yet, so
//! these run on the parts' own window, `RoundPartsWindow`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::rc::Rc;

use common::has_label;
use i_slint_core::platform::Clipboard as Which;
use mr_gui::clipboard::Clipboard;
use mr_gui::ui::RoundPartsWindow;
use refugium_view::mr_panel::{LegendContext, Panel};
use slint::ComponentHandle;
use slint::platform::{Key, WindowEvent};

/// §4.6.1's text, verbatim.
const SEED_RULE: &str = "This looks like seed words. Refugium Wallet never takes cold seeds here. If these are the words of one of your cold seeds, treat that seed as exposed: before any deposit, make a new seed for its seat; if the Refugium holds coins, plan a move (Recovery manual).";

/// The testing backend's own clipboard, the one a TextInput's paste reads.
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

fn window() -> RoundPartsWindow {
    i_slint_backend_testing::init_no_event_loop();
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

fn clipboard_empty() -> bool {
    PlatformClipboard.text().is_none_or(|t| t.is_empty())
}

#[test]
fn seed_rule_clears_clipboard_after_paste() {
    let w = window();
    // A paste the rule allows: kept in the field, the clipboard untouched.
    PlatformClipboard.set_text("bacon flag gas slice summer");
    paste(w.window());
    assert_eq!(w.get_field_text(), "bacon flag gas slice summer");
    assert!(!has_label(&w, SEED_RULE));
    assert_eq!(
        PlatformClipboard.text().as_deref(),
        Some("bacon flag gas slice summer")
    );

    // A paste that makes a run of six: refused, cleared, the rule's text
    // shown, and the clipboard left empty.
    PlatformClipboard.set_text(" they\n");
    paste(w.window());
    assert_eq!(w.get_field_text(), "", "the field is cleared");
    assert!(has_label(&w, SEED_RULE), "the rule's text is shown");
    assert!(clipboard_empty(), "the clipboard is left empty");

    // A whole phrase pasted into the empty field: the same.
    PlatformClipboard.set_text("bacon bacon bacon bacon bacon bacon bacon bacon");
    paste(w.window());
    assert_eq!(w.get_field_text(), "");
    assert!(clipboard_empty());
}

/// Added by the implementer (not a planned row): the panel widget's "Copy
/// all" puts the model's `copy_all` text on the clipboard.
#[test]
fn panel_widget_copy_all_to_clipboard() {
    let w = window();
    let panel = Panel::new(
        "set id: c28a084c0fcb06a1\n",
        "",
        "warning: w\nmr: no --keys\n",
    );
    w.set_panel(mr_gui::round_fields::panel_view(
        &panel,
        LegendContext::Default,
    ));
    assert!(has_label(&w, "What mr printed"));
    assert!(has_label(
        &w,
        "`--keys` is the field Plates and key records."
    ));
    common::by_label(&w, "Copy all").invoke_accessible_default_action();
    assert_eq!(
        PlatformClipboard.text().as_deref(),
        Some("set id: c28a084c0fcb06a1\nwarning: w\nmr: no --keys")
    );
}

#[test]
fn gui_private_key_refusal() {
    use crate::restore_behaviour::{HeldClip, RS_04, cx1205_paste_app, script};
    use mr_gui::round_fields::{guard, guard_public_record};
    use refugium_view::field_guard::FieldClass;

    let key = format!("[9a6a2580/270028h/1h/1h]{}", common::keys::tprv());
    for public in [false, true] {
        let clip = HeldClip::default();
        *clip.text.borrow_mut() = Some(key.clone());
        let r = if public {
            guard_public_record(&key, FieldClass::Block, false, &clip)
        } else {
            guard(&key, FieldClass::Line, &clip)
        };
        assert!(!r.accepted, "public {public}: accepted");
        assert!(r.text.is_empty(), "public {public}: the text");
        assert!(r.message == RS_04, "public {public}: RS-04 alone");
        assert!(r.latch, "public {public}: latch");
        assert!(
            clip.text.borrow().is_none(),
            "public {public}: the clipboard"
        );
    }

    // Paste in Restore's scan panel.
    let sc = script();
    let clip = HeldClip::default();
    let (app, _installed) = cx1205_paste_app(&sc, &clip);
    let b = app.global::<mr_gui::ui::RestoreBridge>();
    *clip.text.borrow_mut() = Some(key);
    b.invoke_paste_public_kit();
    assert!(b.get_scan_error());
    assert!(b.get_scan_feedback() == RS_04, "the scan panel's status");
    assert!(clip.text.borrow().is_none(), "the clipboard");
}

#[test]
fn public_record_over_the_byte_cap_is_cleared_before_inspection() {
    use crate::restore_behaviour::HeldClip;
    use mr_gui::round_fields::guard_public_record;
    use refugium_view::{field_guard::FieldClass, restore::MAX_SCAN_BYTES};
    let clip = HeldClip::default();
    let pasted = "z".repeat(MAX_SCAN_BYTES + 1);
    *clip.text.borrow_mut() = Some(pasted.clone());
    let edit = guard_public_record(&pasted, FieldClass::Block, false, &clip);
    assert!(!edit.accepted && edit.text.is_empty() && edit.latch);
    assert!(clip.text.borrow().is_none());
    let short = "z".repeat(16_384);
    assert!(guard_public_record(&short, FieldClass::Block, false, &clip).accepted);
}

/// The kind of a field, not the shape of its text, decides about folder names: only a field that
/// asks for a file takes them, and every such field on the screens says so.
#[test]
fn only_a_field_for_a_file_takes_words_over_folder_names() {
    use crate::restore_behaviour::HeldClip;
    use mr_gui::round_fields::guard;
    use refugium_view::field_guard::FieldClass;
    let path = "/media/ann/USB Stick/family gift/save again/home work.dat";
    let class = |n: i32| mr_gui::round_fields::class_of(n);
    for (n, taken) in [(0, false), (1, false), (2, false), (3, true)] {
        let r = guard(path, class(n), &HeldClip::default());
        assert_eq!(r.accepted, taken, "class {n}");
    }
    assert_eq!(class(3), FieldClass::Path);
    let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../mr-gui-ui/ui");
    let mut fields = Vec::new();
    let mut dirs = vec![ui];
    while let Some(dir) = dirs.pop() {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                dirs.push(p);
            } else if p.extension().is_some_and(|x| x == "slint") {
                let text = std::fs::read_to_string(&p).unwrap();
                let name = p.file_stem().unwrap().to_str().unwrap().to_owned();
                let n = text.matches("holds-path: true;").count();
                if n > 0 {
                    fields.push((name, n));
                }
            }
        }
    }
    fields.sort();
    let want = [
        ("action", 1),
        ("create", 2),
        ("kits", 1),
        ("node", 1),
        ("policy", 1),
        ("save_dialog", 2),
        ("send", 1),
    ];
    assert_eq!(
        fields
            .iter()
            .map(|(n, c)| (n.as_str(), *c))
            .collect::<Vec<_>>(),
        want
    );
}
