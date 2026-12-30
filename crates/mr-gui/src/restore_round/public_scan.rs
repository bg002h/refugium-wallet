//! Handheld scanners, multiline clipboard input, and public kit files share one ingest path.
#![deny(clippy::unwrap_used, clippy::expect_used)]
use super::{Shared, refresh};
use crate::clipboard::Clipboard;
use crate::ui::{AppWindow, RestoreBridge, Route, ShellBridge};
use slint::ComponentHandle;
use std::io::Read;
use std::path::Path;
use std::rc::Rc;
use std::sync::mpsc;
use zeroize::Zeroizing;

fn feedback(app: &AppWindow, result: Result<String, String>) {
    let b = app.global::<RestoreBridge>();
    b.set_scan_error(result.is_err());
    b.set_scan_feedback(result.unwrap_or_else(|error| error).into());
}

pub(super) fn ingest(app: &AppWindow, c: &Shared, text: &str) -> String {
    let result = {
        let mut state = c.borrow_mut();
        let ctl = &mut *state;
        ctl.node
            .with_ref(|n| ctl.model.scan_public_records(n, text))
    };
    refresh(app, c);
    let message = match &result {
        Ok(s) | Err(s) => s.clone(),
    };
    feedback(app, result);
    // MOH R3: the records read may be all there is to read.
    super::auto_check(&app.as_weak(), c);
    message
}

fn read_kit(path: &Path) -> Result<Zeroizing<String>, String> {
    let limit = refugium_view::restore::MAX_SCAN_BYTES;
    let meta = path
        .metadata()
        .map_err(|_| "Could not open the selected file.")?;
    if !meta.is_file() || meta.len() > limit as u64 {
        return Err(format!(
            "Choose a public kit text file of at most {limit} bytes."
        ));
    }
    let mut text = Zeroizing::new(String::new());
    let file = std::fs::File::open(path).map_err(|_| "Could not open the selected file.")?;
    file.take(limit as u64 + 1)
        .read_to_string(&mut text)
        .map_err(|_| "Could not read the file as UTF-8 public kit text.")?;
    if text.len() > limit {
        return Err("The kit exceeds the import limit.".into());
    }
    Ok(text)
}

pub(super) fn install(app: &AppWindow, ctl: &Shared, clipboard: Rc<dyn Clipboard>) {
    let b = app.global::<RestoreBridge>();
    let (w, c) = (app.as_weak(), ctl.clone());
    b.on_scan_public_records(move |text| {
        if let Some(app) = w.upgrade() {
            ingest(&app, &c, text.as_str());
        }
    });

    let (w, c) = (app.as_weak(), ctl.clone());
    b.on_paste_public_kit(move || {
        let Some(app) = w.upgrade() else { return };
        match clipboard.text().map(Zeroizing::new) {
            Some(text) => {
                // A seed or a private key: neither stays on the clipboard.
                let refused = refugium_view::field_guard::check(&text).is_err();
                ingest(&app, &c, &text);
                if refused
                    && clipboard
                        .text()
                        .map(Zeroizing::new)
                        .is_some_and(|now| *now == *text)
                {
                    clipboard.clear();
                }
            }
            None => feedback(&app, Err("The clipboard contains no text.".into())),
        }
    });

    let (tx, rx) = mpsc::channel();
    let (w, c) = (app.as_weak(), ctl.clone());
    b.on_import_public_kit(move || {
        let Some(app) = w.upgrade() else { return };
        // The file chosen is for the wallet that was open at the press.
        let wallet = c.borrow().model.wallet().clone();
        let b = app.global::<RestoreBridge>();
        let epoch = b.get_scan_epoch().wrapping_add(1);
        b.set_scan_epoch(epoch);
        let reply = w.clone();
        let tx = tx.clone();
        let start = crate::picker::default_start(&std::env::home_dir().unwrap_or_default());
        let started = std::thread::Builder::new()
            .name("public-kit-import".into())
            .spawn(move || {
                let mut d = rfd::FileDialog::new().set_title("Import a public recovery kit");
                if let Some(s) = start {
                    d = d.set_directory(s);
                }
                let Some(path) = d.pick_file() else {
                    return;
                };
                if tx.send((epoch, wallet, read_kit(&path))).is_ok() {
                    let _ = reply.upgrade_in_event_loop(|app| {
                        app.global::<RestoreBridge>().invoke_kit_file_ready()
                    });
                }
            });
        if started.is_err() {
            feedback(&app, Err("Could not open the file chooser.".into()));
        }
    });
    let (w, c) = (app.as_weak(), ctl.clone());
    b.on_kit_file_ready(move || {
        let Some(app) = w.upgrade() else { return };
        let b = app.global::<RestoreBridge>();
        for (epoch, wallet, result) in rx.try_iter() {
            if wallet != *c.borrow().model.wallet() {
                continue;
            }
            if !current_kit_reply(
                epoch,
                b.get_scan_epoch(),
                app.global::<ShellBridge>().get_route(),
            ) {
                continue;
            }
            match result {
                Ok(text) => {
                    ingest(&app, &c, &text);
                }
                Err(reason) => feedback(&app, Err(reason)),
            }
        }
    });
}

fn current_kit_reply(epoch: i32, current: i32, route: Route) -> bool {
    epoch == current && route == Route::Restore
}

#[test]
fn import_only_answers_the_same_restore() {
    assert!(current_kit_reply(8, 8, Route::Restore));
    assert!(!current_kit_reply(7, 8, Route::Restore));
    assert!(!current_kit_reply(8, 8, Route::Wallet));
}

#[test]
fn public_kit_file_boundary() -> std::io::Result<()> {
    let path = std::env::temp_dir().join(format!("public-kit-test-{}", std::process::id()));
    std::fs::create_dir(&path)?;
    let file = path.join("example.txt");
    let max = refugium_view::restore::MAX_SCAN_BYTES;
    assert!(read_kit(&path).is_err());
    std::fs::write(&file, vec![b'a'; max])?;
    assert_eq!(read_kit(&file).as_ref().map(|s| s.len()), Ok(max));
    std::fs::write(&file, vec![b'a'; max + 1])?;
    assert_eq!(
        read_kit(&file).err(),
        Some(format!(
            "Choose a public kit text file of at most {max} bytes."
        ))
    );
    std::fs::write(&file, [0xff])?;
    assert_eq!(
        read_kit(&file).err().as_deref(),
        Some("Could not read the file as UTF-8 public kit text.")
    );
    std::fs::remove_file(file)?;
    std::fs::remove_dir(path)
}
