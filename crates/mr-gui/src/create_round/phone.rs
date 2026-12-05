//! W2 phase B (spec §W2-12, §W2-13): the controls of the phone wallet question, its notice
//! and action, the closing check's action and spend or watch. Every rule and text is the
//! model's; this module forwards the presses and draws what the model says.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::create::phone::{CLOSING_READ, CLOSING_WRITE_AGAIN, Pick};
use refugium_view::create::{CreateModel, phone};
use slint::{ComponentHandle, ModelRc, VecModel};

use super::{Shared, act, redraw, strings_of};
use crate::ui::{AppWindow, CrPick, CreateBridge};

/// Select `i` (a position in the list the screen shows) of `list`.
fn nth<T: Copy>(list: &[Pick<T>], i: i32) -> Option<T> {
    usize::try_from(i)
        .ok()
        .and_then(|i| list.get(i))
        .map(|p| p.id)
}

/// Run `f` on the model whatever the inputs' state (the closing check and spend or watch come
/// after Mint, when the inputs are no longer editable), then redraw.
fn after_mint(w: &slint::Weak<AppWindow>, c: &Shared, f: impl FnOnce(&mut CreateModel)) {
    let was = c.borrow().model.exchange_complete();
    f(&mut c.borrow_mut().model);
    let (now, restore) = {
        let ctl = c.borrow();
        (ctl.model.exchange_complete(), ctl.save.restore_handle())
    };
    redraw(w, c);
    // Taking the exchange back releases what Create's finish gave Restore, as a new Mint does
    // (SP-4 item 3); a run of the finish waiting at item 3's screen is given back first.
    if let (true, false, Some(r), Some(app)) = (was, now, restore, w.upgrade()) {
        if r.with_model(refugium_view::restore::RestoreModel::held) {
            r.back_at_wallet_file();
        }
        r.release_finish(&app);
    }
}

/// Register the controls' callbacks.
pub(super) fn wire(app: &AppWindow, ctl: &Shared) {
    let (app_ref, ctl_ref) = (app.as_weak(), std::rc::Rc::downgrade(ctl));
    let mut last = None;
    ctl.borrow().sit.backup_timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_secs(1),
        move || {
            let Some(c) = ctl_ref.upgrade() else { return };
            let Some(output) = c.try_borrow().ok().and_then(|c| {
                c.model.minted()?;
                c.model.sit_command()?.closing.map(|(_, out)| out)
            }) else {
                last = None;
                return;
            };
            let stamp = |p: &std::path::Path| {
                std::fs::metadata(p)
                    .ok()
                    .filter(|m| m.is_file())
                    .and_then(|m| Some((m.len(), m.modified().ok()?)))
            };
            let signature = (
                output.clone(),
                stamp(&output),
                stamp(&output.with_extension("backups.json")),
            );
            if signature.1.is_none() || last.as_ref() == Some(&signature) {
                return;
            }
            last = Some(signature);
            after_mint(&app_ref, &c, |m| {
                m.read_closing_result();
                m.read_backup_progress();
            });
        },
    );
    let b = app.global::<CreateBridge>();
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_phone_on(move |on| {
        act(&w, &c, |m| {
            m.set_phone_wallet(on);
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_phone_whose(move |i| {
        act(&w, &c, |m| {
            if let Some(p) = m.phone_section().and_then(|s| nth(&s.whose, i)) {
                m.set_phone_holder(p);
            }
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_phone_parent(move |i| {
        act(&w, &c, |m| {
            if let Some(s) = m.phone_section().and_then(|s| nth(&s.parents, i)) {
                m.set_phone_parent(s);
            }
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_phone_words(move |i| {
        act(&w, &c, |m| {
            if let Some(n) = m.phone_section().and_then(|s| nth(&s.words, i)) {
                m.set_phone_words(n);
            }
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_set_phone_plate(move |on| {
        act(&w, &c, |m| {
            m.set_phone_plate(on);
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_decline_phone(move || {
        after_mint(&w, &c, |m| {
            m.decline_phone_wallet();
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_closing_do(move || {
        after_mint(&w, &c, |m| {
            match m.closing_view().and_then(|v| v.actions.first().copied()) {
                Some(a) if a == CLOSING_READ => {
                    m.read_closing_result();
                }
                Some(a) if a == CLOSING_WRITE_AGAIN => {
                    m.write_closing_again();
                }
                _ => {}
            }
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_choose_watch(move |on| {
        after_mint(&w, &c, |m| {
            m.choose_watch(on);
        });
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_choose_account(move |i| {
        after_mint(&w, &c, |m| {
            let account = m.spend_or_watch().and_then(|s| {
                usize::try_from(i)
                    .ok()
                    .and_then(|i| s.accounts.get(i).map(|a| a.account))
            });
            if i < 0 || account.is_some() {
                m.choose_account(account);
            }
        });
    });
}

fn picks<T>(v: &[Pick<T>], title: &str) -> ModelRc<CrPick> {
    ModelRc::new(VecModel::from(
        v.iter()
            .map(|p| CrPick {
                label: p.label.as_str().into(),
                spoken: format!("{title}: {}", p.label).into(),
                chosen: p.chosen,
            })
            .collect::<Vec<_>>(),
    ))
}

/// Draw the phone wallet section, its notice, the closing check and spend or watch.
pub(super) fn draw(b: &CreateBridge, m: &CreateModel) {
    b.set_phone_no_label(phone::PHONE_NO.into());
    b.set_phone_yes_label(phone::PHONE_YES.into());
    b.set_phone_whose_label(phone::PHONE_WHOSE.into());
    b.set_phone_from_label(phone::PHONE_FROM.into());
    b.set_phone_words_label(phone::PHONE_WORDS.into());
    b.set_phone_plate_label(phone::PHONE_PLATE.into());
    let s = m.phone_section();
    b.set_phone_on(s.as_ref().is_some_and(|s| s.on));
    b.set_phone_whose(picks(
        s.as_ref().map_or(&[][..], |s| s.whose.as_slice()),
        phone::PHONE_WHOSE,
    ));
    b.set_phone_parents(picks(
        s.as_ref().map_or(&[][..], |s| s.parents.as_slice()),
        phone::PHONE_FROM,
    ));
    b.set_phone_words(picks(
        s.as_ref().map_or(&[][..], |s| s.words.as_slice()),
        phone::PHONE_WORDS,
    ));
    b.set_phone_plate(s.as_ref().is_some_and(|s| s.plate));
    b.set_phone_plate_hint(s.as_ref().map_or("", |s| s.plate_hint.as_str()).into());
    b.set_phone_hint(s.as_ref().map_or("", |s| s.hint.as_str()).into());
    let n = m.phone_notice();
    b.set_phone_notice(n.as_ref().map_or("", |n| n.text.as_str()).into());
    b.set_phone_notice_action(n.and_then(|n| n.action).unwrap_or("").into());
    let v = m.closing_view();
    b.set_closing_lines(strings_of(
        v.as_ref().map_or(Vec::new(), |v| v.lines.clone()),
    ));
    b.set_closing_action(
        v.and_then(|v| v.actions.first().copied())
            .unwrap_or("")
            .into(),
    );
    let sw = m.spend_or_watch();
    b.set_sw_shown(sw.is_some());
    let sw = sw.unwrap_or_else(|| phone::SpendWatch {
        body: "",
        spend_label: "",
        spend_enabled: false,
        spend_reason: "",
        watch_label: "",
        watch: false,
        account_question: None,
        accounts: Vec::new(),
        none_label: "",
        account_line: None,
        none_warning: None,
    });
    b.set_sw_body(sw.body.into());
    b.set_sw_spend_label(sw.spend_label.into());
    b.set_sw_spend_reason(sw.spend_reason.into());
    b.set_sw_watch_label(sw.watch_label.into());
    b.set_sw_watch(sw.watch);
    b.set_sw_question(sw.account_question.unwrap_or("").into());
    b.set_sw_accounts(ModelRc::new(VecModel::from(
        sw.accounts
            .iter()
            .map(|a| CrPick {
                label: a.label.as_str().into(),
                spoken: "".into(),
                chosen: a.chosen,
            })
            .collect::<Vec<_>>(),
    )));
    b.set_sw_none_label(sw.none_label.into());
    b.set_sw_account_line(sw.account_line.unwrap_or_default().into());
    b.set_sw_none_warning(sw.none_warning.unwrap_or_default().into());
}
