//! MOH A10: the Kits page. The model holds the page's state and the `0x0011` record; this draws
//! it and routes its presses, each of which changes the record the autosave then writes.

use slint::{ComponentHandle, ModelRc, VecModel};

use refugium_view::create::a10::Mark;

use super::Shared;
use crate::ui::{AppWindow, CrKitCopy, CrKitPick, CrKitRow, CreateBridge};

/// Draw A10 from the model.
pub(super) fn draw(b: &CreateBridge<'_>, m: &refugium_view::create::CreateModel) {
    use refugium_view::create::a10::A10_INSTRUCTION;
    let menu = m.kits_menu().map(str::to_owned);
    let line = |mark: &Option<(Mark, String)>| {
        mark.as_ref()
            .map(|(k, d)| k.line(d))
            .unwrap_or_default()
            .into()
    };
    let rows = m.kits_rows();
    b.set_kits_open(m.kits_open());
    b.set_kits_instruction(A10_INSTRUCTION.into());
    b.set_kits_reminder(m.kits_reminder().into());
    b.set_kits_rows(ModelRc::new(VecModel::from(
        rows.iter()
            .map(|k| CrKitRow {
                text: k.text.as_str().into(),
                copies: ModelRc::new(VecModel::from(
                    k.copies
                        .iter()
                        .map(|c| CrKitCopy {
                            text: c.text.as_str().into(),
                            mark_line: line(&c.mark),
                            menu_open: menu.as_deref() == Some(c.id.as_str()),
                        })
                        .collect::<Vec<_>>(),
                )),
                public_line: k.public_line.as_str().into(),
                packed: k.packed,
                packed_label: if k.sealed { "Sealed" } else { "Packed" }.into(),
                packable: k.packable,
                mark_line: line(&k.mark),
                menu_open: menu.as_deref() == Some(k.id.as_str()),
            })
            .collect::<Vec<_>>(),
    )));
    let add = m.kits_add();
    b.set_kits_adding(add.is_some());
    if let Some((title, _)) = add
        && b.get_kits_new_title().as_str() != title
    {
        b.set_kits_new_title(title.as_str().into());
    }
    let picks: Vec<CrKitPick> = rows
        .iter()
        .flat_map(|k| &k.copies)
        .map(|c| CrKitPick {
            text: c.text.as_str().into(),
            picked: add.is_some_and(|(_, p)| p.contains(&c.id)),
        })
        .collect();
    b.set_kits_new_picks(ModelRc::new(VecModel::from(picks)));
}

/// The id of the kit row `ki`, and of its copy `ci` when `ci` is not negative.
fn ids(
    m: &refugium_view::create::CreateModel,
    ki: i32,
    ci: i32,
) -> Option<(String, Option<String>)> {
    let rows = m.kits_rows();
    let k = rows.get(usize::try_from(ki).ok()?)?;
    let copy = match usize::try_from(ci) {
        Ok(ci) => Some(k.copies.get(ci)?.id.clone()),
        Err(_) => None,
    };
    Some((k.id.clone(), copy))
}

/// Wire A10's callbacks.
pub(super) fn wire(app: &AppWindow, ctl: &Shared) {
    let b = app.global::<CreateBridge>();
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_kits_show(move || {
        c.borrow_mut().model.open_kits();
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_kits_continue(move || {
        c.borrow_mut().model.close_kits();
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_kits_packed(move |ki| {
        {
            let mut ctl = c.borrow_mut();
            if let Some((kit, _)) = ids(&ctl.model, ki, -1) {
                let now = ctl
                    .model
                    .kits_rows()
                    .iter()
                    .any(|r| r.id == kit && r.packed);
                ctl.model.kit_set_packed(&kit, !now);
            }
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_kits_mark_menu(move |ki, ci| {
        {
            let mut ctl = c.borrow_mut();
            if let Some((kit, copy)) = ids(&ctl.model, ki, ci) {
                ctl.model.toggle_kits_menu(&copy.unwrap_or(kit));
            }
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_kits_mark(move |ki, ci, which| {
        {
            let mut ctl = c.borrow_mut();
            if let Some((kit, copy)) = ids(&ctl.model, ki, ci) {
                let mark = match which {
                    0 => Some(Mark::Destroyed),
                    1 => Some(Mark::Stolen),
                    _ => None,
                };
                ctl.model.choose_mark(&copy.unwrap_or(kit), mark);
            }
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_kits_add_start(move || {
        c.borrow_mut().model.start_add_kit();
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_kits_add_title_edited(move || {
        if let Some(app) = w.upgrade() {
            let t = app.global::<CreateBridge>().get_kits_new_title();
            c.borrow_mut().model.set_add_kit_title(t.as_str());
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_kits_add_pick(move |pi| {
        {
            let mut ctl = c.borrow_mut();
            let rows = ctl.model.kits_rows();
            let copies: Vec<String> = rows
                .iter()
                .flat_map(|k| k.copies.iter().map(|c| c.id.clone()))
                .collect();
            if let Some(id) = usize::try_from(pi).ok().and_then(|i| copies.get(i)) {
                ctl.model.toggle_add_kit_copy(id);
            }
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_kits_add_confirm(move || {
        c.borrow_mut().model.finish_add_kit();
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_kits_add_cancel(move || {
        c.borrow_mut().model.cancel_add_kit();
        redraw(&w, &c);
    });
}

fn redraw(w: &slint::Weak<AppWindow>, c: &Shared) {
    if let Some(app) = w.upgrade() {
        super::refresh(&app, c);
    }
}
