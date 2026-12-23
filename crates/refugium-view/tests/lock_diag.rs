//! PR D, lock diagnostics (UI erratum D24-E10, ratified by the Brian
//! 2026-10-21 ratification batch; Brian 2026-10-21
//! on PR 39's review Minors M1 and M4): the scan record's lock file names
//! its holder, a waiting write shows who holds it after
//! [`LOCK_WAIT_SHOW`] and whether that process still runs, and a lock error
//! adds the network-folder note only when Refugium can tell it is true.
//! The classifier is fed error kinds and file system types directly, so no
//! row needs a network file system on the machine that runs it.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use refugium_view::restore::lock_diag::{
    FsKind, HOLDER_HEADER, Holder, HolderView, LOCK_POLL, LOCK_WAIT_SHOW, Liveness, LockNote,
    LockWaiting, Probe, fs_kind_from_drive_type, fs_kind_from_linux_magic, fs_kind_from_macos_name,
    holder_view, liveness, lock_note, lock_unsupported, process_start, read_holder, this_host,
    try_lock,
};
use refugium_view::restore::scan_record::{
    FileRecords, LOCK_FILE, LockPacer, LockWait, Mark, RecordKey, ScanRecords, StepHook,
    Unwritable, WriteStep,
};
use refugium_view::restore::texts::{
    CANCEL_LABEL, lock_note_text, lock_wait_lines, record_cancelled_text, refusal_text,
};

/// A fresh scratch folder under Cargo's test tmpdir (never `/tmp`).
fn scratch(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("lock-diag")
        .join(name);
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn key() -> RecordKey {
    RecordKey {
        port: 38332,
        cookie_file: PathBuf::from("/home/h/.bitcoin/signet/.cookie"),
        wallet: "watch-52f7710e".to_owned(),
    }
}

/// The record file in `dir`'s config folder, and its lock file.
fn files(dir: &Path) -> (PathBuf, PathBuf) {
    let folder = dir.join("config").join("refugium");
    fs::create_dir_all(&folder).unwrap();
    (folder.join("scan-records"), folder.join(LOCK_FILE))
}

/// Take the lock on `lock` as another Refugium would, with `content` in it.
fn hold(lock: &Path, content: &str) -> File {
    let mut f = OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(lock)
        .unwrap();
    try_lock(&f).unwrap();
    f.set_len(0).unwrap();
    f.write_all(content.as_bytes()).unwrap();
    f.flush().unwrap();
    f
}

/// The app's pause (mr-gui's `round_timers::LockPause` sleeps the same way).
struct Sleep;

impl LockPacer for Sleep {
    fn pause(&self, d: Duration) {
        std::thread::sleep(d);
    }
}

/// The record file at `file`, waiting for a held lock by tries.
fn paced(file: PathBuf) -> FileRecords {
    FileRecords::at(file).with_pacer(Arc::new(Sleep))
}

fn this_start() -> u64 {
    match process_start(std::process::id()) {
        Probe::Started(s) => s,
        p => panic!("this process's start time: {p:?}"),
    }
}

/// What a waiting write told step 6, with the time since the write began.
#[derive(Debug)]
enum Told {
    Holder(Option<LockWaiting>, Duration),
}

/// A [`LockWait`] that sends what it is told and cancels on `cancel`.
struct Recorder {
    tx: mpsc::Sender<Told>,
    cancel: Arc<AtomicBool>,
    start: Instant,
}

impl LockWait for Recorder {
    fn holder(&mut self, waiting: Option<&LockWaiting>) {
        let _ = self
            .tx
            .send(Told::Holder(waiting.cloned(), self.start.elapsed()));
    }
    fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }
}

fn recorder() -> (Recorder, mpsc::Receiver<Told>, Arc<AtomicBool>) {
    let (tx, rx) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    (
        Recorder {
            tx,
            cancel: cancel.clone(),
            start: Instant::now(),
        },
        rx,
        cancel,
    )
}

/// The first thing the waiting write told, within `secs` seconds.
fn first(rx: &mpsc::Receiver<Told>, secs: u64) -> (Option<LockWaiting>, Duration) {
    match rx.recv_timeout(Duration::from_secs(secs)) {
        Ok(Told::Holder(w, at)) => (w, at),
        Err(e) => panic!("the waiting write told nothing: {e:?}"),
    }
}

// ---- M1: the classifier ---------------------------------------------------------

#[test]
fn lock_diag_classifier_error_kinds() {
    // Portable: the kind Unsupported.
    assert!(lock_unsupported(&io::Error::from(
        io::ErrorKind::Unsupported
    )));
    for (case, e) in [
        ("would block", io::Error::from(io::ErrorKind::WouldBlock)),
        (
            "permission denied",
            io::Error::from(io::ErrorKind::PermissionDenied),
        ),
        ("not found", io::Error::from(io::ErrorKind::NotFound)),
        ("other", io::Error::other("something else")),
    ] {
        assert!(!lock_unsupported(&e), "{case}: no note from the error");
    }
    #[cfg(unix)]
    {
        assert!(
            lock_unsupported(&io::Error::from_raw_os_error(libc::ENOLCK)),
            "ENOLCK"
        );
        assert!(
            lock_unsupported(&io::Error::from_raw_os_error(libc::EOPNOTSUPP)),
            "EOPNOTSUPP"
        );
        assert!(
            !lock_unsupported(&io::Error::from_raw_os_error(libc::EACCES)),
            "EACCES"
        );
        assert!(
            !lock_unsupported(&io::Error::from_raw_os_error(libc::EIO)),
            "EIO"
        );
    }
    #[cfg(windows)]
    {
        // ERROR_INVALID_FUNCTION (1) and ERROR_NOT_SUPPORTED (50).
        assert!(lock_unsupported(&io::Error::from_raw_os_error(1)));
        assert!(lock_unsupported(&io::Error::from_raw_os_error(50)));
        // ERROR_ACCESS_DENIED (5), ERROR_LOCK_VIOLATION (33).
        assert!(!lock_unsupported(&io::Error::from_raw_os_error(5)));
        assert!(!lock_unsupported(&io::Error::from_raw_os_error(33)));
    }
}

#[test]
fn lock_diag_classifier_fs_types() {
    // Linux `statfs` `f_type` (linux/magic.h, cifs and smb2 from fs/smb).
    let net = |n: &str| FsKind::Network(n.to_owned());
    for (magic, want) in [
        (0x6969, net("nfs")),
        (0x517B, net("smb")),
        (0xFF53_4D42, net("cifs")),
        (0xFE53_4D42, net("smb2")),
        (0x5346_414F, net("afs")),
        (0x6B41_4653, net("afs")),
        (0x7375_7245, net("coda")),
        (0x564C, net("ncp")),
        (0x00C3_6400, net("ceph")),
        (0xEF53, FsKind::Local),      // ext2/3/4
        (0x0102_1994, FsKind::Local), // tmpfs
        (0x9123_683E, FsKind::Local), // btrfs
        (0x5846_5342, FsKind::Local), // xfs
        (0x6573_5546, FsKind::Local), // fuse: cannot tell, so no claim
        (0x0102_1997, FsKind::Local), // 9p: cannot tell, so no claim
    ] {
        assert_eq!(fs_kind_from_linux_magic(magic), want, "magic {magic:#x}");
    }
    // A 32-bit `f_type` sign-extends: still cifs.
    assert_eq!(
        fs_kind_from_linux_magic(0xFFFF_FFFF_FF53_4D42),
        net("cifs"),
        "sign-extended cifs"
    );
    // macOS `statfs` `f_fstypename`.
    for (name, want) in [
        ("nfs", net("nfs")),
        ("smbfs", net("smbfs")),
        ("afpfs", net("afpfs")),
        ("webdav", net("webdav")),
        ("apfs", FsKind::Local),
        ("hfs", FsKind::Local),
        ("msdos", FsKind::Local),
        ("", FsKind::Unknown),
    ] {
        assert_eq!(fs_kind_from_macos_name(name), want, "{name:?}");
    }
    // Windows `GetDriveTypeW`.
    for (t, want) in [
        (0, FsKind::Unknown),              // DRIVE_UNKNOWN
        (1, FsKind::Unknown),              // DRIVE_NO_ROOT_DIR
        (2, FsKind::Local),                // DRIVE_REMOVABLE
        (3, FsKind::Local),                // DRIVE_FIXED
        (4, net("Windows network drive")), // DRIVE_REMOTE
        (5, FsKind::Local),                // DRIVE_CDROM
        (6, FsKind::Local),                // DRIVE_RAMDISK
    ] {
        assert_eq!(fs_kind_from_drive_type(t), want, "drive type {t}");
    }
}

#[test]
fn lock_diag_note_only_when_true() {
    let nfs = FsKind::Network("nfs".to_owned());
    for (case, unsupported, fs, want) in [
        ("other error, local", false, FsKind::Local, None),
        ("other error, fs unknown", false, FsKind::Unknown, None),
        (
            "no-lock error, local",
            true,
            FsKind::Local,
            Some(LockNote::NoLocks),
        ),
        (
            "no-lock error, fs unknown",
            true,
            FsKind::Unknown,
            Some(LockNote::NoLocks),
        ),
        (
            "other error, nfs",
            false,
            nfs.clone(),
            Some(LockNote::Network("nfs".to_owned())),
        ),
        (
            "no-lock error, nfs",
            true,
            nfs,
            Some(LockNote::Network("nfs".to_owned())),
        ),
    ] {
        assert_eq!(lock_note(unsupported, &fs), want, "{case}");
    }
    // The notes' texts (wording ratified, Brian 2026-10-21 ratification
    // batch) and the refusal that ends with
    // one.
    assert_eq!(
        lock_note_text(&LockNote::Network("nfs".to_owned())),
        "Note: that folder is on a network file system (nfs), and network-mounted folders often \
         do not support file locks."
    );
    assert_eq!(
        lock_note_text(&LockNote::NoLocks),
        "Note: the file system that folder is on could not provide a file lock, which is common \
         for network-mounted folders."
    );
    let base = "Refugium Wallet could not write its scan record, /c/scan-records: its lock file \
                scan-records.lock could not be locked: No locks available (os error 37). It did \
                not start the scan: without that record, a scan cut short could later count as \
                finished. Free space on that disk, or make that folder writable for your user \
                account, then try again.";
    let u = |note| Unwritable {
        path: PathBuf::from("/c/scan-records"),
        reason: "its lock file scan-records.lock could not be locked: No locks available (os \
                 error 37)"
            .to_owned(),
        note,
        cancelled: false,
    };
    assert_eq!(refusal_text(&u(None)), base, "no note");
    assert_eq!(
        refusal_text(&u(Some(LockNote::NoLocks))),
        format!(
            "{base} Note: the file system that folder is on could not provide a file lock, \
             which is common for network-mounted folders."
        )
    );
    assert_eq!(
        refusal_text(&u(Some(LockNote::Network("cifs".to_owned())))),
        format!(
            "{base} Note: that folder is on a network file system (cifs), and network-mounted \
             folders often do not support file locks."
        )
    );
    // After Cancel (wording ratified, Brian 2026-10-21 ratification batch).
    let c = Unwritable {
        cancelled: true,
        ..u(None)
    };
    assert_eq!(refusal_text(&c), record_cancelled_text("/c/scan-records"));
    assert_eq!(
        record_cancelled_text("/c/scan-records"),
        "Refugium Wallet did not write its scan record, /c/scan-records: you cancelled the wait for its \
         lock file. It did not start the scan: without that record, a scan cut short could later \
         count as finished. Try again when the other Refugium Wallet has let go of the lock."
    );
}

// ---- M4: the holder in the lock file ----------------------------------------------

#[test]
fn lock_diag_holder_round_trip() {
    let me = Holder::this_process();
    assert_eq!(me.pid, std::process::id(), "this process's id");
    assert_eq!(me.host, this_host(), "this computer's name");
    assert!(!me.host.is_empty(), "a computer name");
    #[cfg(any(target_os = "linux", windows))]
    assert_eq!(me.start, Some(this_start()), "this process's start time");
    assert_eq!(HOLDER_HEADER, "refugium lock holder 1");
    let start = me.start.map_or("-".to_owned(), |s| s.to_string());
    assert_eq!(
        me.text(),
        format!("refugium lock holder 1\n{}\t{start}\t{}\n", me.pid, me.host),
        "the lock file's form"
    );
    assert_eq!(Holder::parse(&me.text()), Some(me.clone()), "round trip");
    let unknown_start = Holder {
        pid: 42,
        start: None,
        host: "h".to_owned(),
    };
    assert_eq!(unknown_start.text(), "refugium lock holder 1\n42\t-\th\n");
    assert_eq!(Holder::parse(&unknown_start.text()), Some(unknown_start));

    // Through a real write: while the write holds the lock, its lock file
    // names this process; after it, the lock file is empty again.
    let dir = scratch("round-trip");
    let (file, lock) = files(&dir);
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let hook: StepHook = {
        let (lock, seen) = (lock.clone(), seen.clone());
        Arc::new(move |step| {
            if step == WriteStep::Read {
                seen.lock().unwrap().push(read_holder(&lock));
            }
        })
    };
    FileRecords::at(file.clone())
        .with_step_hook(hook)
        .pending(&key())
        .unwrap();
    let seen = seen.lock().unwrap().clone();
    let HolderView::Known { holder, liveness } = &seen[0] else {
        panic!("the holder while the write held the lock: {seen:?}");
    };
    assert_eq!(
        holder,
        &Holder::this_process(),
        "the holder is this process"
    );
    #[cfg(any(target_os = "linux", windows))]
    assert_eq!(*liveness, Liveness::Running, "and it runs");
    #[cfg(not(any(target_os = "linux", windows)))]
    let _ = liveness;
    assert_eq!(fs::read(&lock).unwrap(), b"", "the lock file emptied after");
    assert_eq!(
        FileRecords::at(file).mark(&key()),
        Some(Mark::Pending),
        "the write itself as before"
    );
}

#[test]
fn lock_diag_holder_malformed() {
    let host = this_host();
    let probe = |_| -> Probe { panic!("no probe for a malformed lock file") };
    for (case, text) in [
        ("empty", ""),
        ("garbage", "garbage"),
        ("header only", "refugium lock holder 1\n"),
        ("wrong header", "refugium lock holder 2\n1\t2\th\n"),
        ("pid not a number", "refugium lock holder 1\nx\t2\th\n"),
        ("pid too big", "refugium lock holder 1\n99999999999\t2\th\n"),
        ("start not a number", "refugium lock holder 1\n1\tsoon\th\n"),
        ("no host", "refugium lock holder 1\n1\t2\n"),
        ("empty host", "refugium lock holder 1\n1\t2\t\n"),
        (
            "host with a control",
            "refugium lock holder 1\n1\t2\th\u{7}x\n",
        ),
        ("a third line", "refugium lock holder 1\n1\t2\th\nmore\n"),
    ] {
        assert_eq!(Holder::parse(text), None, "{case}");
        assert_eq!(
            holder_view(Some(text), &host, &probe),
            HolderView::Unknown,
            "{case}: unknown holder"
        );
    }
    assert_eq!(
        holder_view(None, &host, &probe),
        HolderView::Unknown,
        "unreadable"
    );
    // From the file: missing, not UTF-8, huge; never a panic.
    let dir = scratch("malformed");
    assert_eq!(
        read_holder(&dir.join("none")),
        HolderView::Unknown,
        "missing"
    );
    fs::write(dir.join("bytes"), [0xFF, 0xFE, b'\n', 0x80]).unwrap();
    assert_eq!(
        read_holder(&dir.join("bytes")),
        HolderView::Unknown,
        "not UTF-8"
    );
    fs::write(dir.join("huge"), "x".repeat(1 << 20)).unwrap();
    assert_eq!(read_holder(&dir.join("huge")), HolderView::Unknown, "huge");
    // The texts for an unknown holder (wording ratified, Brian 2026-10-21
    // ratification batch).
    let w = LockWaiting {
        lock_file: PathBuf::from("/c/scan-records.lock"),
        holder: HolderView::Unknown,
    };
    assert_eq!(
        lock_wait_lines(&w),
        [
            "Another Refugium Wallet is writing its scan record, so this one is waiting for its lock \
             file, /c/scan-records.lock.",
            "The lock file does not say which process holds it (unknown holder).",
            "Cancel stops waiting and leaves the scan record as it is.",
        ]
    );
    assert_eq!(CANCEL_LABEL, "Cancel");
}

// ---- M4: liveness -------------------------------------------------------------------

#[test]
fn lock_diag_liveness_same_host() {
    let host = this_host();
    let real = |pid| process_start(pid);
    // This process: running.
    #[cfg(any(target_os = "linux", windows))]
    {
        let me = Holder::this_process();
        assert_eq!(
            liveness(&me, &host, &real),
            Liveness::Running,
            "this process"
        );
        // The same id with another start time (a reused id): not running.
        let reused = Holder {
            start: Some(this_start() + 1),
            ..me.clone()
        };
        assert_eq!(
            liveness(&reused, &host, &real),
            Liveness::NotRunning,
            "same pid, wrong start time"
        );
        // A process that has exited: not running.
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("--list")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let pid = child.id();
        let start = match process_start(pid) {
            Probe::Started(s) => Some(s),
            _ => Some(0),
        };
        child.wait().unwrap();
        let dead = Holder {
            pid,
            start,
            host: host.clone(),
        };
        assert_eq!(
            liveness(&dead, &host, &real),
            Liveness::NotRunning,
            "an exited process"
        );
    }
    // Injected probes: each answer.
    let h = Holder {
        pid: 7,
        start: Some(100),
        host: host.clone(),
    };
    for (case, probe, want) in [
        ("same start", Probe::Started(100), Liveness::Running),
        ("other start", Probe::Started(101), Liveness::NotRunning),
        ("no such process", Probe::Gone, Liveness::NotRunning),
        (
            "the OS does not say",
            Probe::CannotTell,
            Liveness::CannotTell,
        ),
    ] {
        assert_eq!(liveness(&h, &host, &|_| probe), want, "{case}");
    }
    // No start time on file: cannot tell (a pid alone is not reuse safe).
    let no_start = Holder { start: None, ..h };
    assert_eq!(
        liveness(&no_start, &host, &|_| Probe::Started(100)),
        Liveness::CannotTell,
        "no start time"
    );
}

#[test]
fn lock_diag_liveness_other_host() {
    let host = this_host();
    let other = Holder {
        pid: std::process::id(),
        start: Some(1),
        host: format!("{host}-elsewhere"),
    };
    let probe = |_| -> Probe { panic!("no probe for another computer") };
    assert_eq!(liveness(&other, &host, &probe), Liveness::OtherHost);
    // This computer's name unknown: never "same computer".
    assert_eq!(liveness(&other, "", &probe), Liveness::OtherHost);
    // The texts (wording ratified, Brian 2026-10-21 ratification batch; the
    // NotRunning line changed by its item 15), one per liveness.
    let line = |holder: Holder, l| {
        lock_wait_lines(&LockWaiting {
            lock_file: PathBuf::from("/c/scan-records.lock"),
            holder: HolderView::Known {
                holder,
                liveness: l,
            },
        })[1]
            .clone()
    };
    let here = Holder {
        pid: 4242,
        start: Some(9),
        host: "desk".to_owned(),
    };
    assert_eq!(
        line(here.clone(), Liveness::Running),
        "The lock is held by Refugium Wallet process 4242 on this computer (desk), which is still running."
    );
    assert_eq!(
        line(here.clone(), Liveness::NotRunning),
        "The lock file names Refugium Wallet process 4242 on this computer (desk), which is no longer \
         running, so another process holds the lock now."
    );
    assert_eq!(
        line(here, Liveness::CannotTell),
        "The lock is held by Refugium Wallet process 4242 on this computer (desk); Refugium Wallet cannot tell \
         whether it is still running."
    );
    assert_eq!(
        line(
            Holder {
                pid: 4242,
                start: Some(9),
                host: "nas-client".to_owned(),
            },
            Liveness::OtherHost
        ),
        "The lock is held by Refugium Wallet process 4242 on another computer, nas-client; Refugium Wallet \
         cannot check from here whether it is still running."
    );
}

// ---- M4: the wait ---------------------------------------------------------------------

#[test]
fn lock_diag_wait_shows_holder_after_3s_then_cancel() {
    assert_eq!(LOCK_WAIT_SHOW, Duration::from_secs(3), "the named wait");
    let dir = scratch("wait-3s");
    let (file, lock) = files(&dir);
    FileRecords::at(file.clone()).record(&key(), 1_000);
    let was = fs::read(&file).unwrap();
    let held = hold(&lock, &Holder::this_process().text());
    let (mut rec, rx, cancel) = recorder();
    let writer = {
        let file = file.clone();
        std::thread::spawn(move || paced(file).pending_waiting(&key(), &mut rec))
    };
    let (w, at) = first(&rx, 20);
    assert!(at >= LOCK_WAIT_SHOW, "shown only after 3 s: {at:?}");
    assert!(
        at < LOCK_WAIT_SHOW + Duration::from_secs(2),
        "shown soon after 3 s: {at:?}"
    );
    let w = w.expect("who holds it");
    assert_eq!(w.lock_file, lock, "the lock file");
    let HolderView::Known { holder, liveness } = w.holder else {
        panic!("a known holder: {:?}", w.holder);
    };
    assert_eq!(holder, Holder::this_process(), "this process holds it");
    #[cfg(any(target_os = "linux", windows))]
    assert_eq!(liveness, Liveness::Running, "still running");
    #[cfg(not(any(target_os = "linux", windows)))]
    let _ = liveness;
    // Cancel: the write gives up, refused, and the record is unchanged.
    cancel.store(true, Ordering::SeqCst);
    let r = writer.join().unwrap();
    let u = r.expect_err("cancelled: refused");
    assert!(u.cancelled, "the refusal says Cancel");
    assert_eq!(u.path, file, "the record file");
    assert_eq!(fs::read(&file).unwrap(), was, "the record unchanged");
    drop(held);
}

#[test]
fn lock_diag_wait_ends_when_lock_free() {
    let dir = scratch("wait-free");
    let (file, lock) = files(&dir);
    let held = hold(&lock, "");
    let (mut rec, rx, _cancel) = recorder();
    let writer = {
        let file = file.clone();
        std::thread::spawn(move || {
            paced(file)
                .with_show_after(Duration::from_millis(50))
                .pending_waiting(&key(), &mut rec)
        })
    };
    let (w, _) = first(&rx, 10);
    assert_eq!(
        w.map(|w| w.holder),
        Some(HolderView::Unknown),
        "an empty lock file: unknown holder"
    );
    // The holder lets go: the wait ends (step 6 is told), then the write.
    drop(held);
    let (w, _) = first(&rx, 10);
    assert_eq!(w, None, "the wait ended");
    assert_eq!(writer.join().unwrap(), Ok(()), "the pending line written");
    assert_eq!(FileRecords::at(file).mark(&key()), Some(Mark::Pending));
    assert!(
        LOCK_POLL <= Duration::from_millis(250),
        "the lock is retried often"
    );
}

#[test]
fn lock_diag_wait_holder_changes_and_end_write_cancel() {
    // The view follows the lock file: first another computer's holder, then
    // a malformed one.
    let dir = scratch("wait-changes");
    let (file, lock) = files(&dir);
    FileRecords::at(file.clone()).pending(&key()).unwrap();
    let was = fs::read(&file).unwrap();
    let other = Holder {
        pid: 31,
        start: Some(5),
        host: format!("{}-elsewhere", this_host()),
    };
    let mut held = hold(&lock, &other.text());
    let (mut rec, rx, cancel) = recorder();
    let writer = {
        let file = file.clone();
        std::thread::spawn(move || {
            // Row E13's end write: silent, so a cancelled one is just not
            // written.
            paced(file)
                .with_show_after(Duration::from_millis(50))
                .record_waiting(&key(), 2_000, &mut rec)
        })
    };
    let (w, _) = first(&rx, 10);
    assert_eq!(
        w.map(|w| w.holder),
        Some(HolderView::Known {
            holder: other,
            liveness: Liveness::OtherHost,
        }),
        "another computer's holder"
    );
    held.set_len(0).unwrap();
    held.write_all(b"refugium lock holder 1\nnot a pid\n")
        .unwrap();
    held.flush().unwrap();
    let (w, _) = first(&rx, 10);
    assert_eq!(
        w.map(|w| w.holder),
        Some(HolderView::Unknown),
        "now malformed: unknown holder"
    );
    cancel.store(true, Ordering::SeqCst);
    writer.join().unwrap();
    assert_eq!(
        fs::read(&file).unwrap(),
        was,
        "no end written: still pending"
    );
    drop(held);
}
