//! Prepare the saved mint's public material on a codec-sized worker. The original
//! snapshot identifies the wallet even if another file opens while work is running.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use super::RestoreHandle;
use crate::create_round::CreateHandle;
use crate::ui::{AppWindow, CreateBridge, RestoreBridge};
use refugium_view::create::public_kit::{PublicKit, PublicKitRecord};
use refugium_view::restore::SavedPublicReference;
use slint::{ComponentHandle, ModelRc, VecModel};
use std::sync::{Arc, mpsc};

#[derive(Default)]
pub(super) struct SavedKits {
    source: Option<Arc<SavedPublicReference>>,
    kits: Vec<PublicKit>,
}

impl SavedKits {
    pub(super) fn sync(&mut self, app: &AppWindow, source: Option<&Arc<SavedPublicReference>>) {
        let b = app.global::<RestoreBridge>();
        b.set_has_saved_reference(source.is_some());
        if matches!((&self.source, source), (None, None))
            || self
                .source
                .as_ref()
                .zip(source)
                .is_some_and(|(a, b)| Arc::ptr_eq(a, b))
        {
            return;
        }
        self.kits.clear();
        self.source = source.cloned();
        b.set_saved_kit_titles(ModelRc::default());
        b.set_saved_kit_status("".into());
        b.set_saved_kits_busy(false);
        // The Create controller may itself be refreshing Restore. Close after
        // that redraw, and only if the old saved viewer is still displayed.
        if b.get_saved_view_open() {
            b.set_saved_view_open(false);
            app.global::<CreateBridge>().set_public_kit_open(false);
            let _ = app.as_weak().upgrade_in_event_loop(|app| {
                let create = app.global::<CreateBridge>();
                if !create.get_public_kit_open() {
                    create.invoke_close_public_kit();
                }
            });
        }
    }
}

fn fallback(source: &SavedPublicReference) -> Option<PublicKit> {
    let h = &source.inputs;
    let mut records = Vec::new();
    let mut add = |label: String, value: String, seat: Option<u8>| {
        records.push(PublicKitRecord { label, value, seat })
    };
    if h.digest.len() == 16 && h.digest.bytes().all(|b| b.is_ascii_hexdigit()) {
        add(
            "Card digest".into(),
            format!("card digest: {}", h.digest),
            None,
        );
    }
    let encoded = |s: &str, prefix: &str| {
        s.get(..3)
            .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
            && s[3..].bytes().all(|b| b.is_ascii_alphanumeric())
    };
    for (i, s) in h.card.iter().enumerate().filter(|(_, s)| encoded(s, "mr1")) {
        add(format!("Refugium card · part {}", i + 1), s.clone(), None);
    }
    for (i, plate) in h.plates.iter().enumerate() {
        let plate = plate.trim();
        if plate.starts_with(mr_codec::seatkey::PREFIX) && mr_codec::seatkey::parse(plate).is_ok() {
            add(format!("Public seat key {}", i + 1), plate.to_owned(), None);
            continue;
        }
        let (seat, raw) = plate
            .strip_prefix('@')
            .and_then(|s| s.split_once('='))
            .and_then(|(n, value)| n.parse::<u8>().ok().map(|seat| (Some(seat), value)))
            .unwrap_or((None, plate));
        for (j, part) in raw
            .split_ascii_whitespace()
            .enumerate()
            .filter(|(_, s)| encoded(s, "mk1"))
        {
            add(
                format!("Key plate {} · part {}", i + 1, j + 1),
                part.to_owned(),
                seat,
            );
        }
    }
    for value in &h.seat_checks {
        let value = value.trim().trim_matches('`');
        let value = value.strip_prefix("--seat-check ").unwrap_or(value);
        if let Ok(arg) = mr_codec::seatcheck::parse(value) {
            add(
                format!("Seat check @{}", arg.seat),
                format!("--seat-check {value}"),
                None,
            );
        }
    }
    (!records.is_empty()).then(|| PublicKit {
        title: "Saved wallet records (all available seats)".into(),
        file_title: "Saved wallet records (all available seats)".into(),
        records,
    })
}

impl RestoreHandle {
    pub(crate) fn install_saved_kits(&self, app: &AppWindow, create: CreateHandle) {
        let (tx, rx) = mpsc::channel();
        let b = app.global::<RestoreBridge>();
        let (w, c) = (app.as_weak(), self.ctl.clone());
        b.on_prepare_saved_kits(move || {
            let Some(app) = w.upgrade() else { return };
            let b = app.global::<RestoreBridge>();
            if b.get_saved_kits_busy() {
                return;
            }
            let Some(src) = c.borrow().model.saved_public_reference().cloned() else {
                return;
            };
            b.set_saved_kits_busy(true);
            b.set_saved_kit_status("Reading the saved public records…".into());
            let tx = tx.clone();
            if crate::worker::mr_call(
                &app,
                move || {
                    let mut kits = PublicKit::from_saved(&src.notes, &src.inputs);
                    if kits.is_empty() {
                        kits.extend(fallback(&src));
                    }
                    (src, kits)
                },
                move |app, result| {
                    if tx.send(result).is_ok() {
                        app.global::<RestoreBridge>().invoke_saved_kits_ready();
                    }
                },
            )
            .is_err()
            {
                b.set_saved_kits_busy(false);
                b.set_saved_kit_status("Could not start reading the public kit.".into());
            }
        });
        let (w, c) = (app.as_weak(), self.ctl.clone());
        b.on_saved_kits_ready(move || {
            let Some(app) = w.upgrade() else { return };
            let b = app.global::<RestoreBridge>();
            for (src, kits) in rx.try_iter() {
                let mut ctl = c.borrow_mut();
                let is_current = ctl.model.saved_public_reference()
                    .is_some_and(|s| Arc::ptr_eq(s, &src));
                if !is_current {
                    continue;
                }
                let titles = kits.iter().map(|k| k.title.as_str().into()).collect::<Vec<_>>();
                let status = if titles.is_empty() {
                    "No public kit records were saved."
                } else {
                    "Saved wallet reference. To test paper or steel, open a kit and choose Check physical copies."
                };
                b.set_saved_kit_status(status.into());
                b.set_saved_kit_titles(ModelRc::new(VecModel::from(titles)));
                ctl.saved_kits.kits = kits;
                b.set_saved_kits_busy(false);
            }
        });
        let (w, c) = (app.as_weak(), self.ctl.clone());
        b.on_view_saved_kit(move |i| {
            let Some(app) = w.upgrade() else { return };
            let Ok(i) = usize::try_from(i) else { return };
            let kit = c.borrow().saved_kits.kits.get(i).cloned();
            if let Some(kit) = kit {
                create.open_saved_public_kit(&app, &kit);
                app.global::<RestoreBridge>().set_saved_view_open(true);
            }
        });
        let (w, c) = (app.as_weak(), self.ctl.clone());
        b.on_load_saved_kit(move |i| {
            let Some(app) = w.upgrade() else { return };
            let kits = c.borrow();
            let values = if i == -1 {
                kits.saved_kits
                    .kits
                    .iter()
                    .map(PublicKit::text)
                    .collect::<Vec<_>>()
                    .join("\n")
            } else if let Some(k) = usize::try_from(i)
                .ok()
                .and_then(|i| kits.saved_kits.kits.get(i))
            {
                k.text()
            } else {
                return;
            };
            drop(kits);
            let result = super::public_scan::ingest(&app, &c, &values);
            let bridge = app.global::<RestoreBridge>();
            if !bridge.get_scan_error() && bridge.get_check_enabled() {
                bridge.invoke_open_step(5);
            }
            bridge.set_saved_kit_status(result.into());
        });
    }
}
