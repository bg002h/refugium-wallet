//! Session-local physical readback for a selected public kit in an open wallet.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::{cell::RefCell, rc::Rc};

use refugium_view::create::public_kit::PublicKit;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::ui::{AppWindow, KitReadbackBridge, KrRecord};
mod model;
use model::Checklist;

#[derive(Clone, Default)]
pub(crate) struct ReadbackHandle(Rc<RefCell<Checklist>>);

impl ReadbackHandle {
    pub(crate) fn select(&self, app: &AppWindow, kit: Option<&PublicKit>) {
        let rows: Vec<KrRecord> = kit
            .into_iter()
            .flat_map(|kit| kit.records.iter())
            .map(|r| KrRecord {
                label: r.label.as_str().into(),
                value: r.value.as_str().into(),
            })
            .collect();
        let b = app.global::<KitReadbackBridge>();
        b.set_kit_records(ModelRc::new(VecModel::from(rows)));
        b.invoke_reset();
    }

    fn progress(&self, app: &AppWindow) {
        let list = self.0.borrow();
        let missing: Vec<SharedString> = list.remaining().map(Into::into).collect();
        let count = list.count();
        let matched = count - missing.len();
        let b = app.global::<KitReadbackBridge>();
        b.set_summary(format!("{matched} of {count} distinct public records matched").into());
        b.set_missing(ModelRc::new(VecModel::from(missing)));
    }
}

pub(crate) fn install(app: &AppWindow) -> ReadbackHandle {
    let state = ReadbackHandle::default();
    let b = app.global::<KitReadbackBridge>();
    let (s, w) = (state.clone(), app.as_weak());
    b.on_begin_readback(move |rows| {
        let Some(app) = w.upgrade() else {
            return;
        };
        let rows: Vec<_> = rows.iter().collect();
        *s.0.borrow_mut() =
            Checklist::new(rows.iter().map(|r| (r.label.as_str(), r.value.as_str())));
        let b = app.global::<KitReadbackBridge>();
        b.set_generation(b.get_generation().wrapping_add(1));
        b.set_active(true);
        b.set_notice(SharedString::default());
        s.progress(&app);
    });
    let s = state.clone();
    b.on_fragment(move |fragment| {
        if let [b @ (0x20..=0x7e)] = fragment.as_bytes() {
            s.0.borrow_mut().push(*b);
            true
        } else {
            // Navigation and modifiers are Slint special-key characters. An
            // unexpected printable character must invalidate the entire scan.
            let mut chars = fragment.chars();
            if let Some(ch) = chars.next()
                && (chars.next().is_some()
                    || (!ch.is_control() && !('\u{e000}'..='\u{f8ff}').contains(&ch)))
            {
                s.0.borrow_mut().reject_line();
                return true;
            }
            false
        }
    });
    let (s, w) = (state.clone(), app.as_weak());
    b.on_submit(move || {
        let result = s.0.borrow_mut().finish();
        if let (Some((ok, text)), Some(app)) = (result, w.upgrade()) {
            let b = app.global::<KitReadbackBridge>();
            b.set_ok(ok);
            b.set_notice(text.into());
            s.progress(&app);
            true
        } else {
            false
        }
    });
    let s = state.clone();
    b.on_cancel_line(move || s.0.borrow_mut().reset_line());
    let (s, w) = (state.clone(), app.as_weak());
    b.on_reset(move || {
        *s.0.borrow_mut() = Checklist::default();
        if let Some(app) = w.upgrade() {
            let b = app.global::<KitReadbackBridge>();
            b.set_notice(SharedString::default());
            b.set_active(false);
            s.progress(&app);
        }
    });
    state
}
