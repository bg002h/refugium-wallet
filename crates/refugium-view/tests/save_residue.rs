//! Save/load secret residue (FIX_sec-rw-sl-dialog-pw): a typed password and a saved draft leave
//! no copy in freed heap. This test binary's allocator hands out zeroed blocks and, while armed,
//! looks in every block it frees for a marker; a block freed with the marker in it is a copy
//! that was not zeroized. Every `#[test]` here is one TRACE row, named as the FIX names it.
//!
//! It does NOT cover: copies still live when a window ends (the models hold their work on
//! purpose), memory this allocator never sees (stack, registers, Slint's C++ side and the OS),
//! the copies the zxcvbn strength check frees, and the copies the Create and Restore models free
//! while they build or parse a draft (FIX_sec-rw-sl-dialog-pw section 8).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

use refugium_view::create::CreateModel;
use refugium_view::restore::RestoreModel;
use refugium_view::restore::scan_record::ConfigEnv;
use refugium_view::saveload::file::{Clock, OsRandom, SaveServices, StdOps};
use refugium_view::saveload::format::{KdfParams, Password};
use refugium_view::saveload::model::{OpenDialog, SaveDialog, SaveSession};

/// The marker: eight bytes no test text holds by chance.
const MARK: &[u8] = b"Qz7Lw2Vx";
/// A typed password that starts with the marker and is longer than a first String block.
const PW: &str = "Qz7Lw2Vx-pass-Kt9Rm4Hs";

static ARMED: AtomicBool = AtomicBool::new(false);
static HITS: AtomicUsize = AtomicUsize::new(0);

struct Scan;

// SAFETY: every call goes to `System`; `alloc` zeroes the block so `dealloc` reads only bytes
// that were written, and it reads them before the block is given back.
unsafe impl GlobalAlloc for Scan {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if ARMED.load(Ordering::SeqCst) && layout.size() >= MARK.len() {
            let block = unsafe { std::slice::from_raw_parts(ptr, layout.size()) };
            if block.windows(MARK.len()).any(|w| w == MARK) {
                HITS.fetch_add(1, Ordering::SeqCst);
            }
        }
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static A: Scan = Scan;

/// Blocks freed with the marker in them while `f` runs.
fn freed_with_mark(f: impl FnOnce()) -> usize {
    HITS.store(0, Ordering::SeqCst);
    ARMED.store(true, Ordering::SeqCst);
    f();
    ARMED.store(false, Ordering::SeqCst);
    HITS.load(Ordering::SeqCst)
}

struct TestClock(AtomicU64);

impl Clock for TestClock {
    fn now_secs(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

/// A fresh scratch folder under Cargo's test tmpdir (never `/tmp`).
fn scratch(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("save-residue")
        .join(name);
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("home")).unwrap();
    d
}

fn services(dir: &Path) -> SaveServices {
    let cfg = dir.join("cfg").to_string_lossy().into_owned();
    SaveServices {
        clock: Arc::new(TestClock(AtomicU64::new(1_000))),
        ops: Arc::new(StdOps),
        kdf: KdfParams::TEST,
        random: Arc::new(OsRandom),
        env: ConfigEnv {
            xdg_config_home: Some(cfg.clone()),
            home: Some(dir.join("home").to_string_lossy().into_owned()),
            appdata: Some(cfg),
        },
    }
}

/// The first save of `draft` (a Create draft) to `path`, password "pw": the open session.
fn saved_create(svc: &SaveServices, path: &Path, draft: Vec<u8>) -> SaveSession {
    let mut session = SaveSession::new();
    let mut d = SaveDialog::new(svc);
    d.set_path(&path.to_string_lossy());
    d.set_password("pw");
    d.set_again("pw");
    let job = d.press_save(svc, draft).expect("the checks pass");
    assert!(d.finish(job.run(), &mut session), "{:?}", d.message());
    session
}

/// A Create model whose first participant's name holds the marker.
fn marked_create() -> CreateModel {
    let mut m = CreateModel::new();
    assert!(m.start_toggle_preset("owner-heir").is_ok());
    let a = m.people()[0];
    m.set_person_name(a, "Qz7Lw2Vx-Ann");
    m
}

#[test]
fn slpw_save_dialog_frees_no_password() {
    let dir = scratch("slpw-save-dialog");
    let svc = services(&dir);
    let n = freed_with_mark(|| {
        let mut d = SaveDialog::new(&svc);
        d.set_password(PW);
        d.set_password(PW);
        d.set_again(PW);
        d.set_again(PW);
        drop(d);
    });
    assert_eq!(n, 0, "blocks freed holding the Save dialog's password");
}

#[test]
fn slpw_open_dialog_frees_no_password() {
    let dir = scratch("slpw-open-dialog");
    let svc = services(&dir);
    let n = freed_with_mark(|| {
        let mut d = OpenDialog::new(&svc);
        d.set_password(PW);
        d.set_password(PW);
        drop(d);
    });
    assert_eq!(n, 0, "blocks freed holding the Open dialog's password");
}

#[test]
fn slpw_password_new_frees_no_copy() {
    let n = freed_with_mark(|| drop(Password::new(PW)));
    assert_eq!(
        n, 0,
        "blocks freed holding the password while it was normalized"
    );
}

#[test]
fn slpw_first_save_and_open_free_no_password() {
    let dir = scratch("slpw-save-open");
    let svc = services(&dir);
    let path = dir.join("home").join("work.dat");
    let draft = CreateModel::new().to_draft();
    let mut session = SaveSession::new();
    let n = freed_with_mark(|| {
        let mut d = SaveDialog::new(&svc);
        d.set_path(&path.to_string_lossy());
        d.set_password(PW);
        d.set_again(PW);
        let job = d.press_save(&svc, draft).expect("the checks pass");
        assert!(d.finish(job.run(), &mut session), "{:?}", d.message());
        drop(d);
    });
    assert_eq!(n, 0, "blocks freed holding the password: first save");
    session.close();
    let mut create = CreateModel::new();
    let mut session = SaveSession::new();
    let n = freed_with_mark(|| {
        let mut d = OpenDialog::new(&svc);
        d.set_path(&path.to_string_lossy());
        d.set_password(PW);
        let job = d.press_open(&svc).expect("the checks pass");
        assert!(
            d.finish(job.run(), &mut create, &mut session),
            "{:?}",
            d.message()
        );
        drop(d);
    });
    assert_eq!(n, 0, "blocks freed holding the password: open");
}

#[test]
fn sldraft_create_session_drop_frees_no_draft() {
    let dir = scratch("sldraft-create");
    let svc = services(&dir);
    let path = dir.join("home").join("c.dat");
    let m = marked_create();
    let session = saved_create(&svc, &path, m.to_draft());
    let after_save = freed_with_mark(|| drop(session));
    let mut create = CreateModel::new();
    let mut session = SaveSession::new();
    let mut d = OpenDialog::new(&svc);
    d.set_path(&path.to_string_lossy());
    d.set_password("pw");
    let job = d.press_open(&svc).expect("the checks pass");
    assert!(
        d.finish(job.run(), &mut create, &mut session),
        "{:?}",
        d.message()
    );
    let after_open = freed_with_mark(|| drop(session));
    assert_eq!(
        (after_save, after_open),
        (0, 0),
        "blocks freed holding the draft when the session drops: after the first save, after the open"
    );
}

#[test]
fn sldraft_restore_records_bytes_frees_no_copy() {
    let dir = scratch("sldraft-restore");
    let svc = services(&dir);
    let path = dir.join("home").join("r.dat");
    let mut r = RestoreModel::new();
    let i = r.add_plate();
    let _ = r.edit_plate(i, "Qz7Lw2Vx-first-plate");
    let j = r.add_plate();
    let _ = r.edit_plate(j, "second-plate-text-that-makes-the-bytes-grow");
    assert!(r.has_input());
    let mut session = SaveSession::new();
    let at_save = freed_with_mark(|| {
        let mut d = SaveDialog::new(&svc);
        d.set_path(&path.to_string_lossy());
        d.set_password("pw");
        d.set_again("pw");
        let job = d.press_save_restore(&svc, &r).expect("the checks pass");
        assert!(d.finish(job.run(), &mut session), "{:?}", d.message());
        drop(d);
    });
    let at_drop = freed_with_mark(|| drop(session));
    assert_eq!(
        (at_save, at_drop),
        (0, 0),
        "blocks freed holding a plate's text: the first save, the session drop"
    );
}

use refugium_view::saveload::file::{FileOps, LockError, LockGuard, WriteFile};

/// `StdOps`, except that creating a file fails while `FAIL_WRITES` is set (a later save fails).
static FAIL_WRITES: AtomicBool = AtomicBool::new(false);

struct Flaky;

impl FileOps for Flaky {
    fn len(&self, path: &Path) -> std::io::Result<u64> {
        StdOps.len(path)
    }
    fn read(&self, path: &Path) -> std::io::Result<Vec<u8>> {
        StdOps.read(path)
    }
    fn create(&self, path: &Path) -> std::io::Result<Box<dyn WriteFile>> {
        if FAIL_WRITES.load(Ordering::SeqCst) {
            return Err(std::io::Error::other("planted write failure"));
        }
        StdOps.create(path)
    }
    fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
        StdOps.rename(from, to)
    }
    fn sync_dir(&self, dir: &Path) -> std::io::Result<()> {
        StdOps.sync_dir(dir)
    }
    fn remove(&self, path: &Path) -> std::io::Result<()> {
        StdOps.remove(path)
    }
    fn lock(&self, path: &Path) -> Result<Box<dyn LockGuard>, LockError> {
        StdOps.lock(path)
    }
}

#[test]
fn sldraft_later_saves_free_no_draft() {
    let dir = scratch("sldraft-later");
    let mut svc = services(&dir);
    svc.ops = Arc::new(Flaky);
    let path = dir.join("home").join("l.dat");
    let mut session = saved_create(&svc, &path, CreateModel::new().to_draft());
    // A later save that works, then one that fails: last_written and tried hold marked drafts.
    let saved = marked_create().to_draft();
    let mut m = marked_create();
    let b = m.people()[1];
    m.set_person_name(b, "Qz7Lw2Vx-Ben");
    let failed = m.to_draft();
    // The job's run is outside the windows: items::name_to_write parses the draft there (section 8).
    let mut job = None;
    let mut at_saves = freed_with_mark(|| job = session.begin_save(saved));
    let done = job.take().expect("an item is open").run();
    at_saves += freed_with_mark(|| session.finish_save(done));
    assert!(!session.save_failed());
    FAIL_WRITES.store(true, Ordering::SeqCst);
    at_saves += freed_with_mark(|| job = session.begin_save(failed));
    let done = job.take().expect("an item is open").run();
    FAIL_WRITES.store(false, Ordering::SeqCst);
    at_saves += freed_with_mark(|| session.finish_save(done));
    assert!(session.save_failed());
    let at_drop = freed_with_mark(|| drop(session));
    assert_eq!(
        (at_saves, at_drop),
        (0, 0),
        "blocks freed holding the draft: the later saves, the session drop"
    );
}
