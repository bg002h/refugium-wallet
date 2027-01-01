//! The round's shared field and panel (plan lane D23, D23-1): binds
//! refugium-view's input guard ([`field_guard`]) and panel model
//! ([`mr_panel`]) to the Slint parts in `ui/round/parts.slint`. Every rule
//! is in refugium-view; this module converts and forwards, and clears the
//! clipboard after a refused paste (UI §4.6.1).
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;
use std::rc::Rc;

use refugium_view::field_guard::{self, FieldClass, Refused};
use refugium_view::mr_panel::{self, LegendContext, Mark, Panel};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::clipboard::Clipboard;
use crate::round_timers::ClipboardClear;
use crate::ui::{FieldEdit, PanelLine, PanelView, RoundBridge};

thread_local! {
    /// What a "Copy" button put on a clipboard last, and that clipboard.
    static LAST_COPY: RefCell<Option<(Rc<dyn Clipboard>, String)>> = const { RefCell::new(None) };
}

fn keep_last_copy(clipboard: &Rc<dyn Clipboard>, text: &str) {
    LAST_COPY.with(|l| *l.borrow_mut() = Some((clipboard.clone(), text.to_owned())));
}

/// The app ends (SPEC_no_trace 4.8): empty the clipboard when it still holds exactly the text a
/// "Copy" button put there last. Another text stays, and with nothing copied nothing is touched.
pub fn clear_last_copy() {
    let last = LAST_COPY.with(|l| l.borrow_mut().take());
    if let Some((clipboard, text)) = last
        && clipboard.text().as_deref() == Some(text.as_str())
    {
        clipboard.clear();
    }
}

/// Install the guard, "Copy all" and Receive's "Copy" (excluded from
/// clipboard history, cleared after 60 seconds: §12.2, §8 step 9) on a
/// window's `RoundBridge`, with this clipboard. Installing again replaces
/// all three (a test installs its own clipboard after the shell's). `shell::install` installs it on the app's
/// window; with no guard installed a field refuses every edit (`FieldEdit`'s
/// default fails closed).
pub fn install<C>(window: &C, clipboard: Rc<dyn Clipboard>)
where
    C: ComponentHandle,
    for<'a> RoundBridge<'a>: slint::Global<'a, C>,
{
    let bridge = window.global::<RoundBridge>();
    let c = clipboard.clone();
    bridge.on_guard(move |text, class| guard(&text, class_of(class), c.as_ref()));
    let c = clipboard.clone();
    bridge.on_guard_public(move |text, class, at_enter| {
        guard_public_record(&text, class_of(class), at_enter, c.as_ref())
    });
    bridge.on_guard_secret(|text| guard_secret(&text));
    let c = clipboard.clone();
    bridge.on_copy(move |text| {
        c.set_text(&text);
        keep_last_copy(&c, &text);
    });
    let clear = ClipboardClear::default();
    bridge.on_copy_excluded(move |text| {
        clipboard.set_text_excluded(&text);
        keep_last_copy(&clipboard, &text);
        clear.start(clipboard.clone(), text.to_string());
    });
}

/// `GuardedField`'s class number (`ui/round/parts.slint`): 1 a name, 2 a
/// multi-line field, 3 a file's path, anything else a one-line value.
pub fn class_of(n: i32) -> FieldClass {
    match n {
        1 => FieldClass::Name,
        2 => FieldClass::Block,
        3 => FieldClass::Path,
        _ => FieldClass::Line,
    }
}

fn accepted_or_long(text: &str, class: FieldClass) -> FieldEdit {
    match field_guard::check_length(text, class) {
        Ok(()) => FieldEdit {
            accepted: true,
            text: text.into(),
            message: SharedString::new(),
            latch: false,
        },
        Err(long) => FieldEdit {
            accepted: false,
            text: SharedString::new(),
            message: long.text().into(),
            latch: false,
        },
    }
}

/// The seed rule, RS-04, then the length rule, on one edit. A refused text is
/// cleared; after the seed rule or RS-04 refused it, when the clipboard holds text the
/// edit put into the field (a paste), the clipboard is left empty.
pub fn guard(text: &str, class: FieldClass, clipboard: &dyn Clipboard) -> FieldEdit {
    let checked = match class {
        FieldClass::Path => field_guard::check_path(text),
        _ => field_guard::check(text),
    };
    match checked {
        Ok(()) => accepted_or_long(text, class),
        Err(r) => {
            if pasted_from(text, clipboard) {
                clipboard.clear();
            }
            FieldEdit {
                accepted: false,
                text: SharedString::new(),
                message: r.text().into(),
                latch: true,
            }
        }
    }
}

/// [`guard`] for a field that takes public records: the seed rule also
/// refuses a seed backup in a SeedQR form, and at Enter (`at_enter`) a value
/// of list words only ([`field_guard::check_public_record`]), with the
/// seed-backup line before the rule's text. The length rule is the field's
/// class's.
pub fn guard_public_record(
    text: &str,
    class: FieldClass,
    at_enter: bool,
    clipboard: &dyn Clipboard,
) -> FieldEdit {
    // Beyond the entire scan budget, do not run the private-key search on
    // the UI thread. Treat an uninspected paste as potentially private.
    if text.len() > refugium_view::restore::MAX_SCAN_BYTES {
        if pasted_from(text, clipboard) {
            clipboard.clear();
        }
        return FieldEdit {
            accepted: false,
            text: SharedString::new(),
            message: field_guard::too_long_text(class.max_chars()).into(),
            latch: true,
        };
    }
    match field_guard::check_public_record(text, at_enter) {
        Ok(()) => accepted_or_long(text, class),
        Err(r) => {
            if pasted_from(text, clipboard) {
                clipboard.clear();
            }
            // A seed keeps the public record's text; a private key shows RS-04 alone.
            let message = match r {
                Refused::Seed => field_guard::public_record_refusal_text().into(),
                Refused::PrivateKey => r.text().into(),
            };
            FieldEdit {
                accepted: false,
                text: SharedString::new(),
                message,
                latch: true,
            }
        }
    }
}

/// The length rule alone, on a password field's whole text (limit 100). The
/// seed rule does not run: a passphrase may be words. A refused text is
/// cleared and the clipboard is left alone.
pub fn guard_secret(text: &str) -> FieldEdit {
    match field_guard::check_length(text, FieldClass::Password) {
        Ok(()) => FieldEdit {
            accepted: true,
            text: text.into(),
            message: SharedString::new(),
            latch: false,
        },
        Err(long) => FieldEdit {
            accepted: false,
            text: SharedString::new(),
            message: long.text().into(),
            latch: false,
        },
    }
}

/// Whether the field's text holds the clipboard's text, compared under the
/// whitespace rule (a single-line field drops a pasted line break).
fn pasted_from(text: &str, clipboard: &dyn Clipboard) -> bool {
    let Some(clip) = clipboard.text() else {
        return false;
    };
    let clip = field_guard::value(&clip);
    !clip.is_empty() && field_guard::value(text).contains(&clip)
}

/// The panel as the Slint parts show it, with its legend for `context`.
pub fn panel_view(panel: &Panel, context: LegendContext) -> PanelView {
    let lines: Vec<PanelLine> = panel
        .lines()
        .iter()
        .map(|l| PanelLine {
            text: mr_panel::for_mono(&l.text).into(),
            warning: l.mark == Mark::Warning,
            failure: l.mark == Mark::Failure,
        })
        .collect();
    PanelView {
        title: mr_panel::TITLE.into(),
        lines: ModelRc::new(VecModel::from(lines)),
        top: strings(panel.top()),
        legend: strings(panel.legend(context)),
        copy_label: mr_panel::COPY_ALL.into(),
        copy_text: mr_panel::for_mono(&panel.copy_all()).into(),
    }
}

fn strings<S: AsRef<str>>(v: Vec<S>) -> ModelRc<SharedString> {
    let v: Vec<SharedString> = v.iter().map(|s| s.as_ref().into()).collect();
    ModelRc::new(VecModel::from(v))
}
