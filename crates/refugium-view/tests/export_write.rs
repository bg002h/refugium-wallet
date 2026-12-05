//! FIX_cx1205_rw_saveload rwa-1: an export (`write_private`) replaces its file whole or not at
//! all (file-output convention R2). Its own test binary: RLIMIT_FSIZE is process-wide.
#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use refugium_view::saveload::file::write_private;

fn dir(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("export-write-{name}"));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn names(d: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(d)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

/// Run `f` with writes past 40 bytes failing with EFBIG (a full disk behaves alike).
fn with_40_byte_limit<R>(f: impl FnOnce() -> R) -> R {
    let mut prev = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    unsafe {
        libc::signal(libc::SIGXFSZ, libc::SIG_IGN);
        assert_eq!(libc::getrlimit(libc::RLIMIT_FSIZE, &mut prev), 0);
        let lim = libc::rlimit {
            rlim_cur: 40,
            rlim_max: prev.rlim_max,
        };
        assert_eq!(libc::setrlimit(libc::RLIMIT_FSIZE, &lim), 0);
    }
    let r = f();
    unsafe { libc::setrlimit(libc::RLIMIT_FSIZE, &prev) };
    r
}

const OLD: &[u8] = b"OLD EXPORT, 32 bytes of content!";

#[test]
fn rwa1_failed_overwrite_keeps_old_export() {
    let d = dir("keeps-old");
    let path = d.join("export.txt");
    write_private(&path, OLD).unwrap();
    let r = with_40_byte_limit(|| write_private(&path, &[b'N'; 100]));
    assert!(r.is_err(), "the write must fail: {r:?}");
    assert_eq!(
        fs::read(&path).unwrap(),
        OLD,
        "the old export survives a failed replace"
    );
    assert_eq!(names(&d), ["export.txt"], "no temporary file is left");
}

#[test]
fn rwa1_failed_new_export_leaves_nothing() {
    let d = dir("leaves-nothing");
    let path = d.join("export.txt");
    let r = with_40_byte_limit(|| write_private(&path, &[b'N'; 100]));
    assert!(r.is_err(), "the write must fail: {r:?}");
    assert_eq!(
        names(&d),
        Vec::<String>::new(),
        "a failed new export leaves no file"
    );
}

#[test]
fn rwa1_export_through_a_symlink_replaces_its_target() {
    let d = dir("symlink");
    let target = d.join("real.txt");
    let link = d.join("link.txt");
    fs::write(&target, OLD).unwrap();
    std::os::unix::fs::symlink("real.txt", &link).unwrap();
    write_private(&link, b"new").unwrap();
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink(),
        "the link stays a link"
    );
    assert_eq!(
        fs::read_link(&link).unwrap(),
        Path::new("real.txt"),
        "the link points where it did"
    );
    assert_eq!(
        fs::read(&target).unwrap(),
        b"new",
        "its target holds the export"
    );
    assert_eq!(
        names(&d),
        ["link.txt", "real.txt"],
        "no temporary file is left"
    );
}

#[test]
fn rwa1_export_over_a_hard_link_replaces_that_name_only() {
    let d = dir("hard-link");
    let a = d.join("a.txt");
    let b = d.join("b.txt");
    fs::write(&a, OLD).unwrap();
    fs::hard_link(&a, &b).unwrap();
    write_private(&b, b"new").unwrap();
    assert_eq!(
        fs::read(&b).unwrap(),
        b"new",
        "the given name holds the export"
    );
    assert_eq!(
        fs::read(&a).unwrap(),
        OLD,
        "the other name keeps the old bytes"
    );
}

#[test]
fn rwa1_export_refuses_a_read_only_file() {
    let d = dir("read-only");
    let path = d.join("export.txt");
    fs::write(&path, OLD).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o400)).unwrap();
    let r = write_private(&path, b"new");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(
        r.map_err(|e| e.kind()),
        Err(std::io::ErrorKind::PermissionDenied),
        "a file the holder cannot write is refused"
    );
    assert_eq!(fs::read(&path).unwrap(), OLD, "and left as it was");
    assert_eq!(names(&d), ["export.txt"], "no temporary file is left");
}

#[test]
fn rwa1_export_through_a_dangling_symlink_creates_its_target() {
    let d = dir("dangling");
    let link = d.join("link.txt");
    std::os::unix::fs::symlink("missing.txt", &link).unwrap();
    write_private(&link, b"new").unwrap();
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink(),
        "the link stays a link"
    );
    let target = d.join("missing.txt");
    assert_eq!(
        fs::read(&target).unwrap(),
        b"new",
        "its target is created with the export"
    );
    assert_eq!(
        fs::metadata(&target).unwrap().permissions().mode() & 0o777,
        0o600,
        "owner-only"
    );
}
