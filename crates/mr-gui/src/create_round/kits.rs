//! MOH A10: the Kits page. The model holds the page's state and the `0x0011` record; this draws
//! it and routes its presses, each of which changes the record the autosave then writes.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use slint::{ComponentHandle, ModelRc, VecModel};

use refugium_view::create::a10::Mark;

use super::Shared;
use crate::ui::{AppWindow, CrK2Item, CrKitCopy, CrKitPick, CrKitRow, CreateBridge};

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
    let v = m.k2_view();
    b.set_k2_open(v.is_some());
    b.set_k2_enabled(v.as_ref().is_some_and(|v| v.enabled));
    b.set_k2_title(
        v.as_ref()
            .map(|v| v.kit_title.as_str())
            .unwrap_or_default()
            .into(),
    );
    b.set_k2_instruction(
        v.as_ref()
            .map(|v| v.instruction.as_str())
            .unwrap_or_default()
            .into(),
    );
    b.set_k2_status(
        v.as_ref()
            .map(|v| v.status.as_str())
            .unwrap_or_default()
            .into(),
    );
    b.set_k2_reminder(
        v.as_ref()
            .map(|v| v.reminder.as_str())
            .unwrap_or_default()
            .into(),
    );
    b.set_k2_unknown(
        v.as_ref()
            .map(|v| v.unknown.as_str())
            .unwrap_or_default()
            .into(),
    );
    b.set_k2_items(ModelRc::new(VecModel::from(
        v.iter()
            .flat_map(|v| &v.items)
            .map(|i| CrK2Item {
                label: i.label.as_str().into(),
                ticked: i.ticked,
            })
            .collect::<Vec<_>>(),
    )));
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
                k3: ModelRc::new(VecModel::from(
                    m.k3_lines(&k.id)
                        .iter()
                        .map(|l| l.as_str().into())
                        .collect::<Vec<slint::SharedString>>(),
                )),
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

/// Draw K1's Show view (when open) and the print note.
pub(super) fn draw_k1(
    b: &CreateBridge<'_>,
    view: Option<&refugium_view::create::k1::ShowView>,
    note: &str,
) {
    use refugium_view::create::k1;
    b.set_k1_note(note.into());
    b.set_k1_open(view.is_some());
    let Some(v) = view else {
        b.set_k1_qr(slint::Image::default());
        return;
    };
    let p = v.page();
    b.set_k1_instruction(k1::SHOW_INSTRUCTION.into());
    b.set_k1_headline(k1::HEADLINE.into());
    b.set_k1_lines(ModelRc::new(VecModel::from(vec![
        slint::SharedString::from(p.kit_title.as_str()),
        format!("Wallet: {}", p.wallet_name).into(),
        format!("Set id: {}", p.set_id).into(),
    ])));
    let code = v.code();
    b.set_k1_heading(code.map(k1::PageCode::heading).unwrap_or_default().into());
    b.set_k1_text(code.map(|c| c.text.as_str()).unwrap_or_default().into());
    b.set_k1_qr(code.map_or_else(slint::Image::default, |c| {
        super::public_kit::qr_image(&c.text)
    }));
    b.set_k1_has_next(v.has_next());
    // The page's warning lines and kit notes show under the last code.
    let below: Vec<slint::SharedString> = if v.has_next() {
        Vec::new()
    } else {
        p.warnings
            .iter()
            .chain(&p.notes)
            .map(|l| l.as_str().into())
            .collect()
    };
    b.set_k1_below(ModelRc::new(VecModel::from(below)));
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
    b.on_kits_check_page(move |ki| {
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            ctl.k1_note.clear();
            if let Some((kit, _)) = ids(&ctl.model, ki, -1)
                && let Err(t) = ctl.model.k2_open(&kit)
            {
                ctl.k1_note = t;
            }
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_k2_scan(move |text| {
        c.borrow_mut().model.k2_scan(text.as_str());
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_k2_skip(move || {
        c.borrow_mut().model.k2_skip();
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_k2_done(move || {
        c.borrow_mut().model.k2_close();
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_kits_show_page(move |ki| {
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            ctl.k1_note.clear();
            if let Some((kit, _)) = ids(&ctl.model, ki, -1) {
                match ctl.model.k1_show(&kit) {
                    Ok(v) => ctl.k1_view = Some(v),
                    Err(t) => ctl.k1_note = t,
                }
            }
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_kits_print_page(move |ki| {
        {
            let mut guard = c.borrow_mut();
            let ctl = &mut *guard;
            ctl.k1_note.clear();
            let row = usize::try_from(ki).ok();
            let name = row
                .and_then(|r| ctl.model.kits_rows().get(r).map(|k| k.id.clone()))
                .and_then(|id| ctl.model.k1_file_name(&id));
            if let (Some(row), Some(name), Some(app)) = (row, name, w.upgrade()) {
                // The folder of the open .refugium file (while a save runs, of the file it was
                // started with); this computer's home with none known.
                let folder = ctl
                    .save
                    .session
                    .last_known_path()
                    .and_then(|p| p.parent().map(std::path::Path::to_path_buf))
                    .unwrap_or_else(|| ctl.home.clone());
                ctl.save_open = true;
                ctl.save_target = super::SaveTarget::RestorePage(row);
                ctl.ask_replace = false;
                ctl.save_message.clear();
                app.global::<CreateBridge>()
                    .set_save_path(folder.join(name).display().to_string().into());
            }
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_k1_next(move || {
        if let Some(v) = c.borrow_mut().k1_view.as_mut() {
            v.advance();
        }
        redraw(&w, &c);
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_k1_close(move || {
        {
            let mut ctl = c.borrow_mut();
            ctl.k1_view = None;
            ctl.model.k1_closed();
        }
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
