//! The last file (SPEC_gui_save_load_v0 SL-8): the path of the last save file
//! this computer opened or created, kept as `last-save-path` in the app-data
//! folder, one UTF-8 line, written as SL-2 writes (`.tmp`, flush, rename).
//! The Open dialog starts with it while that file still exists; the Save
//! dialog never uses it. A failure to read or write it is silent (a failed
//! write removes the old line): it is a convenience, and the work it follows
//! has already succeeded.

use std::path::Path;

use super::file::{SaveServices, finish_rename, tmp_path, write_tmp};
use super::model::typed_path;
use crate::restore::scan_record::{ConfigOs, config_dir};

/// The settings file's name in the app-data folder.
const FILE: &str = "last-save-path";

/// The last file's path as the Open dialog's field shows it: the settings
/// file's first line, when that names a regular file that still exists.
/// `None` for no settings file, an unreadable or empty one, or a file gone.
pub(super) fn read(svc: &SaveServices) -> Option<String> {
    let app = config_dir(ConfigOs::this(), &svc.env)?;
    let bytes = svc.ops.read(&app.join(FILE)).ok()?;
    let text = String::from_utf8(bytes).ok()?;
    let line = text.lines().next().filter(|l| !l.is_empty())?;
    let path = typed_path(svc, line);
    let there = svc
        .ops
        .resolve(&path)
        .and_then(|p| svc.ops.is_regular_file(&p));
    there.ok().filter(|&yes| yes).map(|_| line.to_owned())
}

/// Make `path` the last file. A path that is not UTF-8 or holds a line end
/// cannot be one line, so it is not kept. A last file not kept removes the
/// old line: SL-8 starts at the last file or at SL-3's start, never at an
/// older file.
pub(super) fn write(svc: &SaveServices, path: &Path) {
    let Some(app) = config_dir(ConfigOs::this(), &svc.env) else {
        return;
    };
    let target = app.join(FILE);
    let tmp = tmp_path(&target);
    let kept = path
        .to_str()
        .filter(|t| !t.contains(['\n', '\r']))
        .is_some_and(|text| {
            std::fs::create_dir_all(&app).is_ok()
                && write_tmp(svc, &tmp, format!("{text}\n").as_bytes(), true).is_ok()
                && finish_rename(&*svc.ops, &tmp, &target).is_ok()
        });
    if !kept {
        let _ = svc.ops.remove(&target);
    }
}
