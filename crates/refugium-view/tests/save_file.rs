//! Save/load v0, group P1a (design/PLAN_gui_save_load_v0.md): the file format,
//! crypto, lock and atomic write. Every `#[test]` here is one TRACE row of the
//! plan, named exactly as the plan's row index names it, at the top level of
//! this file (a test inside a `mod` gets a path-qualified name and the gate's
//! `test(=name)` filter would list none).
//!
//! The two vector rows copy published vectors; they are never computed by
//! hand:
//! - `slp1_argon2id_rfc9106_vector`: RFC 9106 section 5.3 "Argon2id Test
//!   Vectors" (version number 19; 32 KiB, 3 passes, 4 lanes, tag length 32).
//! - `slp1_xchacha_vector`: draft-irtf-cfrg-xchacha-03 Appendix A.1 "Example
//!   and Test Vector for AEAD_XCHACHA20_POLY1305" (an IETF draft, not an RFC).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use refugium_view::restore::scan_record::ConfigEnv;
use refugium_view::saveload::file::{
    Clock, CreateError, FileOps, LockError, LockGuard, OpenError, OpenFile, OsRandom, Random,
    SaveError, SaveServices, StdOps, WriteFile, lock_path, tmp_path,
};
use refugium_view::saveload::format::{
    self, BODY_PLAINTEXT_LEN, BODY0_OFFSET, Body, BodyError, FILE_SIZE, HIDDEN_BODY_PLAINTEXT_LEN,
    HIDDEN_SLOT_LEN, HIDDEN_SLOTS, Item, KDF_OUT_LEN, KIND_CREATE_DRAFT, KdfParams, PART_BODY,
    PART_WRAP, Password, RECORDS_MAX, Record, SALT_LEN, SLOT0_LEN, SLOT0_OFFSET, SecretBytes,
    WRAP_LEN, WRAP_PLAINTEXT_LEN, seam,
};
use refugium_view::saveload::texts;

// ---- helpers ---------------------------------------------------------------

/// A fresh scratch folder under Cargo's test tmpdir (never `/tmp`).
fn scratch(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("save-file")
        .join(name);
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn hex(s: &str) -> Vec<u8> {
    let s: String = s.split_whitespace().collect();
    (0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
        .collect()
}

fn pw(text: &str) -> Password {
    Password::new(text)
}

struct TestClock(AtomicU64);

impl TestClock {
    fn at(secs: u64) -> Arc<TestClock> {
        Arc::new(TestClock(AtomicU64::new(secs)))
    }
    fn set(&self, secs: u64) {
        self.0.store(secs, Ordering::SeqCst);
    }
}

impl Clock for TestClock {
    fn now_secs(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Fail {
    Create,
    Write,
    Flush,
    Rename,
    Lock,
    /// Every existence check (`len`) fails.
    Stat,
    /// The existence check fails once a `create` is in the log (the last check).
    StatAfterTmp,
    /// The folder flush fails.
    SyncDir,
}

/// `StdOps` with one injected failure, a log of what was done and a read count.
struct TestOps {
    fail: Mutex<Option<Fail>>,
    reads: AtomicUsize,
    log: Mutex<Vec<String>>,
}

impl TestOps {
    fn new() -> Arc<TestOps> {
        Arc::new(TestOps {
            fail: Mutex::new(None),
            reads: AtomicUsize::new(0),
            log: Mutex::new(Vec::new()),
        })
    }
    fn fail_at(&self, f: Option<Fail>) {
        *self.fail.lock().unwrap() = f;
    }
    fn failing(&self, f: Fail) -> bool {
        *self.fail.lock().unwrap() == Some(f)
    }
    fn log(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
    }
    fn note(&self, s: String) {
        self.log.lock().unwrap().push(s);
    }
}

fn injected(what: &str) -> io::Error {
    io::Error::other(format!("injected {what} failure"))
}

struct TestWrite {
    inner: Box<dyn WriteFile>,
    fail_write: bool,
    fail_flush: bool,
}

impl WriteFile for TestWrite {
    fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        if self.fail_write {
            // A partly written file, as a full disk leaves one.
            self.inner.write_all(&bytes[..bytes.len().min(1000)])?;
            return Err(injected("write"));
        }
        self.inner.write_all(bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        if self.fail_flush {
            return Err(injected("flush"));
        }
        self.inner.flush()
    }
}

impl FileOps for TestOps {
    fn len(&self, path: &Path) -> io::Result<u64> {
        let after_tmp =
            self.failing(Fail::StatAfterTmp) && self.log().iter().any(|e| e.starts_with("create "));
        if self.failing(Fail::Stat) || after_tmp {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "injected stat failure",
            ));
        }
        StdOps.len(path)
    }
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        StdOps.read(path)
    }
    fn create(&self, path: &Path) -> io::Result<Box<dyn WriteFile>> {
        self.note(format!(
            "create {}",
            path.file_name().unwrap().to_string_lossy()
        ));
        if self.failing(Fail::Create) {
            return Err(injected("create"));
        }
        Ok(Box::new(TestWrite {
            inner: StdOps.create(path)?,
            fail_write: self.failing(Fail::Write),
            fail_flush: self.failing(Fail::Flush),
        }))
    }
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.note(format!(
            "rename {} {}",
            from.file_name().unwrap().to_string_lossy(),
            to.file_name().unwrap().to_string_lossy()
        ));
        if self.failing(Fail::Rename) {
            return Err(injected("rename"));
        }
        StdOps.rename(from, to)
    }
    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        self.note("sync_dir".to_owned());
        if self.failing(Fail::SyncDir) {
            return Err(injected("sync_dir"));
        }
        StdOps.sync_dir(dir)
    }
    fn remove(&self, path: &Path) -> io::Result<()> {
        StdOps.remove(path)
    }
    fn lock(&self, path: &Path) -> Result<Box<dyn LockGuard>, LockError> {
        if self.failing(Fail::Lock) {
            return Err(LockError::Failed(injected("lock")));
        }
        StdOps.lock(path)
    }
}

fn services(ops: Arc<dyn FileOps>, clock: Arc<dyn Clock>) -> SaveServices {
    SaveServices {
        clock,
        ops,
        kdf: KdfParams::TEST,
        random: Arc::new(OsRandom),
        env: ConfigEnv::default(),
    }
}

fn std_services() -> SaveServices {
    services(Arc::new(StdOps), TestClock::at(1_000))
}

fn draft(fill: u8, len: usize) -> Record {
    Record {
        kind: KIND_CREATE_DRAFT,
        tier: 2,
        data: vec![fill; len],
    }
}

fn unknown(fill: u8) -> Record {
    Record {
        kind: 0x7fff,
        tier: 3,
        data: vec![fill; 17],
    }
}

fn create_file(svc: &SaveServices, path: &Path, password: &str, records: Vec<Record>) -> OpenFile {
    OpenFile::create(svc, path, pw(password), 1, records).unwrap()
}

fn item_id(f: &OpenFile) -> [u8; 16] {
    f.body().items[0].id
}

/// K1 of the file at `bytes`, unwrapped with `password`.
fn k1_of(bytes: &[u8], password: &str) -> [u8; 32] {
    let salt: [u8; SALT_LEN] = bytes[..SALT_LEN].try_into().unwrap();
    let d = format::derive(&KdfParams::TEST, &pw(password), &salt).unwrap();
    let p: [u8; 32] = d.p.as_slice().try_into().unwrap();
    let wrap = &bytes[SLOT0_OFFSET..SLOT0_OFFSET + WRAP_LEN];
    let plain = format::open_block(&p, &format::aad(0, PART_WRAP, &salt), wrap).unwrap();
    plain.as_slice()[..32].try_into().unwrap()
}

/// Replace slot 0's body of the file at `path` with a block sealing `plaintext`.
fn reseal_body(path: &Path, password: &str, plaintext: &[u8]) {
    let mut bytes = fs::read(path).unwrap();
    let salt: [u8; SALT_LEN] = bytes[..SALT_LEN].try_into().unwrap();
    let k1 = k1_of(&bytes, password);
    let block = format::seal(&k1, &OsRandom, &format::aad(0, PART_BODY, &salt), plaintext);
    bytes[BODY0_OFFSET..BODY0_OFFSET + block.len()].copy_from_slice(&block);
    fs::write(path, bytes).unwrap();
}

fn body_with_l(l: u32, records: &[u8]) -> Vec<u8> {
    let mut v = vec![0u8; BODY_PLAINTEXT_LEN];
    v[..4].copy_from_slice(&l.to_le_bytes());
    v[4..4 + records.len()].copy_from_slice(records);
    v
}

fn record_bytes(kind: u16, tier: u8, data: &[u8]) -> Vec<u8> {
    let mut v = kind.to_le_bytes().to_vec();
    v.push(tier);
    v.extend_from_slice(&(data.len() as u32).to_le_bytes());
    v.extend_from_slice(data);
    v
}

fn item_record_bytes(id: u8, kind: u8, saved_at: u64) -> Vec<u8> {
    let mut data = vec![id; 16];
    data.push(kind);
    data.extend_from_slice(&saved_at.to_le_bytes());
    record_bytes(1, 1, &data)
}

fn lock_is_free(path: &Path) -> bool {
    StdOps.lock(&lock_path(path)).is_ok()
}

// ---- rows: the format ------------------------------------------------------

#[test]
fn sl1_file_size_fixed() {
    let dir = scratch("size");
    let path = dir.join("work.dat");
    let svc = std_services();
    let mut f = create_file(&svc, &path, "pw", vec![draft(1, 10)]);
    assert_eq!(FILE_SIZE, 4_194_336);
    assert_eq!(fs::metadata(&path).unwrap().len(), 4_194_336);
    assert_eq!(
        SALT_LEN + SLOT0_LEN + HIDDEN_SLOTS * HIDDEN_SLOT_LEN,
        FILE_SIZE,
        "the layout adds up to the fixed size"
    );
    let id = item_id(&f);
    for (n, len) in [(2u8, 1000usize), (3, 50_000), (4, 3)] {
        f.save(id, &[draft(n, len)]).unwrap();
        assert_eq!(fs::metadata(&path).unwrap().len(), 4_194_336);
    }
}

#[test]
fn sl1_kdf_params() {
    assert_eq!(
        (
            KdfParams::V0.m_kib,
            KdfParams::V0.passes,
            KdfParams::V0.lanes
        ),
        (262_144, 3, 1)
    );
    assert_eq!(KDF_OUT_LEN, 40);
    let dir = scratch("kdfparams");
    seam::reset();
    seam::skip_kdf(true);
    let mut svc = std_services();
    svc.kdf = KdfParams::V0;
    let path = dir.join("v0.dat");
    drop(create_file(&svc, &path, "pw", vec![draft(1, 4)]));
    seam::skip_kdf(false);
    assert_eq!(seam::kdf_calls(), 1);
    assert_eq!(seam::kdf_last(), Some(KdfParams::V0));
    // The file holds no parameter: a file made with other parameters is the
    // same size and the salt is the only header.
    let other = dir.join("test.dat");
    drop(create_file(
        &std_services(),
        &other,
        "pw",
        vec![draft(1, 4)],
    ));
    assert_eq!(seam::kdf_last(), Some(KdfParams::TEST));
    assert_eq!(
        fs::metadata(&path).unwrap().len(),
        fs::metadata(&other).unwrap().len()
    );
}

#[test]
fn sl1_wrap_k1() {
    let dir = scratch("wrapk1");
    let path = dir.join("work.dat");
    drop(create_file(
        &std_services(),
        &path,
        "pw",
        vec![draft(5, 20)],
    ));
    let bytes = fs::read(&path).unwrap();
    let salt: [u8; SALT_LEN] = bytes[..SALT_LEN].try_into().unwrap();
    let d = format::derive(&KdfParams::TEST, &pw("pw"), &salt).unwrap();
    let p: [u8; 32] = d.p.as_slice().try_into().unwrap();
    let k1 = k1_of(&bytes, "pw");
    assert_ne!(k1, p, "K1 is its own key, not the password's");
    let body = &bytes[BODY0_OFFSET..SLOT0_OFFSET + SLOT0_LEN];
    let aad = format::aad(0, PART_BODY, &salt);
    assert!(
        format::open_block(&k1, &aad, body).is_some(),
        "the body opens with K1"
    );
    assert!(
        format::open_block(&p, &aad, body).is_none(),
        "and not with P"
    );
}

#[test]
fn sl1_open_constant_work() {
    let dir = scratch("constwork");
    let path = dir.join("work.dat");
    let svc = std_services();
    drop(create_file(&svc, &path, "right", vec![draft(1, 8)]));
    seam::reset();
    let f = OpenFile::open(&svc, &path, pw("right")).unwrap();
    assert_eq!((seam::kdf_calls(), seam::wrap_trials()), (1, 2));
    drop(f);
    seam::reset();
    assert!(matches!(
        OpenFile::open(&svc, &path, pw("wrong")),
        Err(OpenError::Unreadable)
    ));
    assert_eq!((seam::kdf_calls(), seam::wrap_trials()), (1, 2));
}

#[test]
fn sl1_unknown_kinds_kept() {
    let dir = scratch("unknown");
    let path = dir.join("work.dat");
    let svc = std_services();
    let mut f = create_file(
        &svc,
        &path,
        "pw",
        vec![unknown(0xa1), draft(1, 10), unknown(0xb2)],
    );
    let id = item_id(&f);
    f.save(id, &[draft(2, 99)]).unwrap();
    f.close();
    let f = OpenFile::open(&svc, &path, pw("pw")).unwrap();
    let kinds: Vec<(u16, u8, Vec<u8>)> = f.body().items[0]
        .records
        .iter()
        .map(|r| (r.kind, r.tier, r.data.clone()))
        .collect();
    assert_eq!(
        kinds,
        vec![
            (0x7fff, 3, vec![0xa1; 17]),
            (KIND_CREATE_DRAFT, 2, vec![2; 99]),
            (0x7fff, 3, vec![0xb2; 17]),
        ],
        "the unknown records stay byte for byte, in their place"
    );
}

#[test]
fn sl1_save_keeps_other_bytes() {
    let dir = scratch("otherbytes");
    let path = dir.join("work.dat");
    let svc = std_services();
    let mut f = create_file(&svc, &path, "pw", vec![draft(1, 10)]);
    let before = fs::read(&path).unwrap();
    let id = item_id(&f);
    f.save(id, &[draft(9, 70_000)]).unwrap();
    let after = fs::read(&path).unwrap();
    assert_eq!(before.len(), after.len());
    assert_eq!(before[..32], after[..32], "the salt");
    assert_eq!(
        before[32..BODY0_OFFSET],
        after[32..BODY0_OFFSET],
        "slot 0's wrap"
    );
    assert_ne!(
        before[BODY0_OFFSET..1_048_608],
        after[BODY0_OFFSET..1_048_608]
    );
    assert_eq!(
        before[1_048_608..],
        after[1_048_608..],
        "hidden slots and the tail"
    );
}

#[test]
fn sl1_atomic_write() {
    let dir = scratch("atomic");
    let path = dir.join("work.dat");
    let ops = TestOps::new();
    let svc = services(ops.clone(), TestClock::at(5));
    let mut f = create_file(&svc, &path, "pw", vec![draft(1, 10)]);
    let id = item_id(&f);
    ops.log.lock().unwrap().clear();
    f.save(id, &[draft(2, 10)]).unwrap();
    let log = ops.log();
    assert_eq!(
        log,
        vec![
            "create work.dat.tmp".to_owned(),
            "rename work.dat.tmp work.dat".to_owned(),
            "sync_dir".to_owned()
        ],
        "tmp is the whole name plus .tmp (never work.tmp), then rename, then the folder"
    );
    assert_eq!(tmp_path(&path), dir.join("work.dat.tmp"));
    assert!(!tmp_path(&path).exists());
    // A failed rename leaves the old file whole.
    let whole = fs::read(&path).unwrap();
    ops.fail_at(Some(Fail::Rename));
    assert!(matches!(
        f.save(id, &[draft(3, 10)]),
        Err(SaveError::Write(_))
    ));
    assert_eq!(fs::read(&path).unwrap(), whole);
    assert!(!tmp_path(&path).exists());
}

#[test]
fn sl1_lock_second_window() {
    let dir = scratch("lock2");
    let path = dir.join("work.dat");
    let svc = std_services();
    let mut first = create_file(&svc, &path, "pw", vec![draft(1, 10)]);
    seam::reset();
    assert!(matches!(
        OpenFile::open(&svc, &path, pw("pw")),
        Err(OpenError::LockHeld)
    ));
    assert_eq!(seam::kdf_calls(), 0, "T11 comes before any key derivation");
    assert_eq!(
        texts::T11,
        "This file is already open in another mr-gui window. Close it there first."
    );
    first.close();
    assert!(OpenFile::open(&svc, &path, pw("pw")).is_ok());
}

#[test]
fn sl1_lock_released_on_exit() {
    if let Ok(path) = std::env::var("SAVE_FILE_LOCK_CHILD") {
        // The child: hold the lock until killed.
        let guard = StdOps.lock(Path::new(&path)).expect("child lock");
        println!("LOCKED");
        io::stdout().flush().unwrap();
        std::thread::sleep(Duration::from_secs(120));
        drop(guard);
        return;
    }
    let dir = scratch("lockexit");
    let path = dir.join("work.dat");
    let svc = std_services();
    drop(create_file(&svc, &path, "pw", vec![draft(1, 10)]));
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "sl1_lock_released_on_exit", "--nocapture"])
        .env("SAVE_FILE_LOCK_CHILD", lock_path(&path))
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = io::BufReader::new(child.stdout.take().unwrap()).lines();
    let mut locked = false;
    for line in lines.by_ref() {
        if line.unwrap().trim() == "LOCKED" {
            locked = true;
            break;
        }
    }
    assert!(locked, "the child never took the lock");
    assert!(matches!(
        OpenFile::open(&svc, &path, pw("pw")),
        Err(OpenError::LockHeld)
    ));
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(
        OpenFile::open(&svc, &path, pw("pw")).is_ok(),
        "a killed holder leaves no stale lock"
    );
}

#[test]
fn sl1_password_nfkd() {
    let dir = scratch("nfkd");
    let svc = std_services();
    let composed = "caf\u{e9}";
    let decomposed = "cafe\u{301}";
    let a = dir.join("a.dat");
    drop(create_file(&svc, &a, composed, vec![draft(1, 4)]));
    assert!(OpenFile::open(&svc, &a, pw(decomposed)).is_ok());
    let b = dir.join("b.dat");
    drop(create_file(&svc, &b, decomposed, vec![draft(1, 4)]));
    assert!(OpenFile::open(&svc, &b, pw(composed)).is_ok());
    assert!(matches!(
        OpenFile::open(&svc, &a, pw("cafe")),
        Err(OpenError::Unreadable)
    ));
}

#[test]
fn sl1_empty_password() {
    let dir = scratch("emptypw");
    let path = dir.join("work.dat");
    let svc = std_services();
    drop(create_file(&svc, &path, "", vec![draft(4, 12)]));
    let f = OpenFile::open(&svc, &path, pw("")).unwrap();
    assert_eq!(f.body().items[0].records[0], draft(4, 12));
}

#[test]
fn sl1_wrong_password() {
    let dir = scratch("wrongpw");
    let path = dir.join("work.dat");
    let svc = std_services();
    drop(create_file(&svc, &path, "right", vec![draft(1, 8)]));
    for attempt in 0..5 {
        let r = OpenFile::open(&svc, &path, pw(&format!("wrong{attempt}")));
        match r {
            Err(OpenError::Unreadable) => {}
            _ => panic!("a wrong password must give the one failure"),
        }
        assert!(lock_is_free(&path), "the lock is released after T13");
    }
    assert_eq!(
        texts::T13,
        "Wrong password, or this is not a readable mr-gui save file."
    );
    // A truncated file and a random file give the same failure.
    let bytes = fs::read(&path).unwrap();
    let cut = dir.join("cut.dat");
    fs::write(&cut, &bytes[..1000]).unwrap();
    assert!(matches!(
        OpenFile::open(&svc, &cut, pw("right")),
        Err(OpenError::Unreadable)
    ));
    assert!(lock_is_free(&cut));
    let rnd = dir.join("random.dat");
    let mut junk = vec![0u8; FILE_SIZE];
    OsRandom.fill(&mut junk);
    fs::write(&rnd, &junk).unwrap();
    assert!(matches!(
        OpenFile::open(&svc, &rnd, pw("right")),
        Err(OpenError::Unreadable)
    ));
    assert!(lock_is_free(&rnd));
    assert!(OpenFile::open(&svc, &path, pw("right")).is_ok());
}

// ---- rows: the plan's own --------------------------------------------------

#[test]
fn slp1_argon2id_rfc9106_vector() {
    // RFC 9106 section 5.3 "Argon2id Test Vectors" (version number 19):
    // Memory 32 KiB, Passes 3, Parallelism 4 lanes, Tag length 32 bytes.
    let password = [0x01u8; 32];
    let salt = [0x02u8; 16];
    let secret = [0x03u8; 8];
    let ad = [0x04u8; 12];
    let params = KdfParams {
        m_kib: 32,
        passes: 3,
        lanes: 4,
    };
    let mut tag = [0u8; 32];
    format::argon2id(&password, &salt, &secret, &ad, &params, &mut tag).unwrap();
    let want = hex("0d640df58d78766c08c037a34a8b53c9d01ef0452d75b65eb52520e96b01e659");
    assert_eq!(tag.to_vec(), want);
}

#[test]
fn slp1_xchacha_vector() {
    // draft-irtf-cfrg-xchacha-03 Appendix A.1 "Example and Test Vector for
    // AEAD_XCHACHA20_POLY1305".
    let plaintext = hex(
        "4c616469657320616e642047656e746c656d656e206f662074686520636c617373206f66202739393a204966204920636f756c64206f6666657220796f75206f6e6c79206f6e652074697020666f7220746865206675747572652c2073756e73637265656e20776f756c642062652069742e",
    );
    let aad = hex("50515253c0c1c2c3c4c5c6c7");
    let key: [u8; 32] = hex("808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f")
        .try_into()
        .unwrap();
    let nonce: [u8; 24] = hex("404142434445464748494a4b4c4d4e4f5051525354555657")
        .try_into()
        .unwrap();
    let mut want = hex(
        "bd6d179d3e83d43b9576579493c0e939572a1700252bfaccbed2902c21396cbb731c7f1b0b4aa6440bf3a82f4eda7e39ae64c6708c54c216cb96b72e1213b4522f8c9ba40db5d945b11b69b982c1bb9e3f3fac2bc369488f76b2383565d3fff921f9664c97637da9768812f615c68b13b52e",
    );
    want.extend(hex("c0875924c1c7987947deafd8780acf49"));
    let sealed = format::seal_with_nonce(&key, &nonce, &aad, &plaintext);
    assert_eq!(sealed, want);
    let opened = format::open_with_nonce(&key, &nonce, &aad, &want).unwrap();
    assert_eq!(opened.as_slice(), plaintext.as_slice());
}

#[test]
fn slp1_slot_index_arithmetic() {
    // SLOTS pairs `u64:slot` of the plan's D-7.
    let slots: [(u64, u16); 6] = [
        (0, 1),
        (47, 48),
        (48, 1),
        (95, 48),
        (18_446_744_073_709_551_615, 16),
        (72_623_859_790_382_856, 25),
    ];
    for (n, want) in slots {
        let mut out = [0u8; KDF_OUT_LEN];
        for (i, b) in out.iter_mut().take(32).enumerate() {
            *b = i as u8 + 1;
        }
        out[32..].copy_from_slice(&n.to_le_bytes());
        let d = format::split_kdf_output(&out);
        assert_eq!(d.slot, want, "u64 {n}");
        let expect_p: Vec<u8> = (1..=32).collect();
        assert_eq!(d.p.as_slice(), expect_p.as_slice(), "P is bytes 0..32");
    }
    // The big-endian reading of the same 8 bytes would give another slot.
    let mut out = [0u8; KDF_OUT_LEN];
    out[32..].copy_from_slice(&72_623_859_790_382_856u64.to_le_bytes());
    assert_eq!(format::split_kdf_output(&out).slot, 25);
}

#[test]
fn slp1_wrap_plaintext_layout() {
    let dir = scratch("wraplayout");
    let path = dir.join("work.dat");
    drop(create_file(
        &std_services(),
        &path,
        "pw",
        vec![draft(1, 10)],
    ));
    let bytes = fs::read(&path).unwrap();
    let salt: [u8; SALT_LEN] = bytes[..SALT_LEN].try_into().unwrap();
    let d = format::derive(&KdfParams::TEST, &pw("pw"), &salt).unwrap();
    let p: [u8; 32] = d.p.as_slice().try_into().unwrap();
    let wrap = &bytes[SLOT0_OFFSET..SLOT0_OFFSET + WRAP_LEN];
    let plain = format::open_block(&p, &format::aad(0, PART_WRAP, &salt), wrap).unwrap();
    assert_eq!(plain.as_slice().len(), WRAP_PLAINTEXT_LEN);
    assert_eq!(WRAP_PLAINTEXT_LEN, 128);
    assert!(
        plain.as_slice()[32..].iter().all(|b| *b == 0),
        "after K1: 64 zero bytes, two u16 zeros, 28 zero bytes"
    );
    let k1: [u8; 32] = plain.as_slice()[..32].try_into().unwrap();
    assert_eq!(format::wrap_plaintext(&k1).as_slice(), plain.as_slice());
    // The body sizes the layout names.
    assert_eq!(BODY_PLAINTEXT_LEN, 1_048_368);
    assert_eq!(HIDDEN_BODY_PLAINTEXT_LEN, 65_328);
}

#[test]
fn slp1_seal_aad_binds_place() {
    let salt = [7u8; SALT_LEN];
    let key = [9u8; 32];
    // The AAD's layout (SL-2 "Seals").
    let mut want = b"refugium-wallet-file".to_vec();
    want.push(0x00);
    want.extend_from_slice(&5u16.to_le_bytes());
    want.push(PART_WRAP);
    want.extend_from_slice(&salt);
    assert_eq!(format::aad(5, PART_WRAP, &salt), want);
    let block = format::seal(&key, &OsRandom, &want, b"payload");
    assert_eq!(
        format::open_block(&key, &want, &block).unwrap().as_slice(),
        b"payload"
    );
    assert!(format::open_block(&key, &format::aad(6, PART_WRAP, &salt), &block).is_none());
    assert!(format::open_block(&key, &format::aad(5, PART_BODY, &salt), &block).is_none());
    let mut other_version = want.clone();
    other_version[20] = 0x01;
    assert!(format::open_block(&key, &other_version, &block).is_none());
    assert!(
        format::open_block(&key, &format::aad(5, PART_WRAP, &[8u8; SALT_LEN]), &block).is_none()
    );
}

#[test]
fn slp1_open_size_check_first() {
    let dir = scratch("sizecheck");
    let ops = TestOps::new();
    let svc = services(ops.clone(), TestClock::at(1));
    let mut sizes: Vec<u64> = vec![0, 1, 31, 32, 4_194_335, 4_194_337];
    if cfg!(unix) {
        sizes.push(8 * 1024 * 1024 * 1024);
    } else {
        sizes.push(5 * 1024 * 1024);
    }
    for (i, size) in sizes.into_iter().enumerate() {
        let path = dir.join(format!("f{i}.dat"));
        fs::File::create(&path).unwrap().set_len(size).unwrap();
        let started = Instant::now();
        let r = OpenFile::open(&svc, &path, pw("pw"));
        assert!(matches!(r, Err(OpenError::Unreadable)), "size {size}");
        assert!(started.elapsed() < Duration::from_secs(1), "size {size}");
        assert_eq!(
            ops.reads.load(Ordering::SeqCst),
            0,
            "no read of a file of size {size}"
        );
        assert!(lock_is_free(&path));
    }
}

#[test]
fn slp1_body_parse_outcomes() {
    // Body level.
    assert_eq!(
        Body::parse(&body_with_l(1_048_365, &[])),
        Err(BodyError::LengthTooLarge)
    );
    assert!(
        Body::parse(&body_with_l(1_048_364, &[])).is_err(),
        "no item record yet"
    );
    let mut item = item_record_bytes(1, 1, 77);
    assert_eq!(
        item.len(),
        7 + 25,
        "the item record is a header and 25 bytes"
    );
    // Layout, byte for byte: id at 0..16, item kind at 16, saved-at at 17..25.
    assert_eq!(&item[..7], &[0x01, 0x00, 0x01, 25, 0, 0, 0]);
    assert_eq!(&item[7..23], &[1u8; 16]);
    assert_eq!(item[23], 1);
    assert_eq!(&item[24..32], &77u64.to_le_bytes());
    // A record running past L.
    let mut over = item.clone();
    over.extend(record_bytes(2, 2, &[0; 10]));
    assert_eq!(
        Body::parse(&body_with_l(over.len() as u32 - 3, &over)),
        Err(BodyError::RecordOverrun)
    );
    // Records before the first item record.
    let before = record_bytes(2, 2, &[1, 2, 3]);
    assert_eq!(
        Body::parse(&body_with_l(before.len() as u32, &before)),
        Err(BodyError::BeforeFirstItem)
    );
    // An item record of the wrong length.
    let bad_item = record_bytes(1, 1, &[0; 24]);
    assert_eq!(
        Body::parse(&body_with_l(bad_item.len() as u32, &bad_item)),
        Err(BodyError::BadItemRecord)
    );
    // A body of zero records is valid.
    assert_eq!(Body::parse(&body_with_l(0, &[])), Ok(Body::default()));
    // A valid body round-trips.
    item.extend(record_bytes(2, 2, &[5; 40]));
    let parsed = Body::parse(&body_with_l(item.len() as u32, &item)).unwrap();
    assert_eq!(parsed.items.len(), 1);
    assert_eq!(
        parsed.encode().unwrap(),
        body_with_l(item.len() as u32, &item)
    );
    // The layout, field by field, in both directions (a symmetric error fails here).
    let probe = item_record_bytes(0xA5, 2, 0x1122_3344_5566_7788);
    let one = Body::parse(&body_with_l(probe.len() as u32, &probe)).unwrap();
    assert_eq!(one.items.len(), 1);
    assert_eq!(one.items[0].id, [0xA5u8; 16]);
    assert_eq!(one.items[0].kind, 2);
    assert_eq!(one.items[0].saved_at, 0x1122_3344_5566_7788);
    let built = Body {
        items: vec![Item {
            id: [0xA5; 16],
            kind: 2,
            saved_at: 0x1122_3344_5566_7788,
            records: vec![],
        }],
    };
    assert_eq!(
        built.encode().unwrap(),
        body_with_l(probe.len() as u32, &probe)
    );

    // File level: an authenticated body that does not parse is T13 and the
    // lock is released (D-8); a body of zero records opens.
    let dir = scratch("bodyparse");
    let svc = std_services();
    for (name, plain) in [
        ("toolarge", body_with_l(1_048_365, &[])),
        ("overrun", body_with_l(over.len() as u32 - 3, &over)),
        ("before", body_with_l(before.len() as u32, &before)),
    ] {
        let path = dir.join(format!("{name}.dat"));
        drop(create_file(&svc, &path, "pw", vec![draft(1, 4)]));
        reseal_body(&path, "pw", &plain);
        assert!(
            matches!(
                OpenFile::open(&svc, &path, pw("pw")),
                Err(OpenError::Unreadable)
            ),
            "{name}"
        );
        assert!(lock_is_free(&path), "{name}: lock released");
    }
    let empty = dir.join("empty.dat");
    drop(create_file(&svc, &empty, "pw", vec![draft(1, 4)]));
    reseal_body(&empty, "pw", &body_with_l(0, &[]));
    let f = OpenFile::open(&svc, &empty, pw("pw")).unwrap();
    assert!(f.body().items.is_empty());
}

#[test]
fn slp1_full_t21() {
    let dir = scratch("full");
    let path = dir.join("work.dat");
    let svc = std_services();
    // The item record is 32 bytes and a record's header 7: this draft fills
    // the records area exactly.
    let exact = RECORDS_MAX - 32 - 7;
    let mut f = create_file(&svc, &path, "pw", vec![draft(1, exact)]);
    let id = item_id(&f);
    let whole = fs::read(&path).unwrap();
    assert!(matches!(
        f.save(id, &[draft(2, exact + 1)]),
        Err(SaveError::Full)
    ));
    assert_eq!(fs::read(&path).unwrap(), whole, "nothing is written");
    assert!(!tmp_path(&path).exists());
    assert_eq!(
        texts::T21,
        "Not saved: this work is too large for a save file."
    );
    f.save(id, &[draft(3, exact)]).unwrap();
    // The first save of too much work writes no file.
    let none = dir.join("none.dat");
    assert!(matches!(
        OpenFile::create(&svc, &none, pw("pw"), 1, vec![draft(1, exact + 1)]),
        Err(CreateError::Full)
    ));
    assert!(!none.exists());
    assert!(!tmp_path(&none).exists());
}

#[test]
fn slp1_tmp_removed_on_failure() {
    let dir = scratch("tmpgone");
    let ops = TestOps::new();
    let svc = services(ops.clone(), TestClock::at(1));
    let path = dir.join("work.dat");
    let mut f = create_file(&svc, &path, "pw", vec![draft(1, 10)]);
    let id = item_id(&f);
    let whole = fs::read(&path).unwrap();
    for step in [Fail::Create, Fail::Write, Fail::Flush, Fail::Rename] {
        ops.fail_at(Some(step));
        assert!(
            matches!(f.save(id, &[draft(2, 10)]), Err(SaveError::Write(_))),
            "save at {step:?}"
        );
        assert!(!tmp_path(&path).exists(), "no tmp after {step:?}");
        assert_eq!(
            fs::read(&path).unwrap(),
            whole,
            "old file whole after {step:?}"
        );
        // A new file fails the same way and leaves nothing.
        let fresh = dir.join(format!("fresh-{step:?}.dat"));
        assert!(
            matches!(
                OpenFile::create(&svc, &fresh, pw("pw"), 1, vec![draft(1, 10)]),
                Err(CreateError::Write(_))
            ),
            "create at {step:?}"
        );
        assert!(!tmp_path(&fresh).exists(), "no tmp after create {step:?}");
        assert!(!fresh.exists(), "no file after create {step:?}");
    }
    ops.fail_at(None);
    f.save(id, &[draft(2, 10)]).unwrap();
    // A lock refused is T19's error and creates nothing.
    ops.fail_at(Some(Fail::Lock));
    let locked = dir.join("lockfail.dat");
    assert!(matches!(
        OpenFile::create(&svc, &locked, pw("pw"), 1, vec![draft(1, 1)]),
        Err(CreateError::LockFailed(_))
    ));
    assert!(!locked.exists());
}

#[test]
fn slp1_saved_at_rewritten() {
    let dir = scratch("savedat");
    let path = dir.join("work.dat");
    let clock = TestClock::at(1_000);
    let svc = services(Arc::new(StdOps), clock.clone());
    let mut f = create_file(&svc, &path, "pw", vec![draft(1, 10)]);
    assert_eq!(f.body().items[0].saved_at, 1_000);
    let id = item_id(&f);
    for t in [2_000u64, 3_000] {
        clock.set(t);
        f.save(id, &[draft(2, 10)]).unwrap();
        assert_eq!(f.body().items[0].saved_at, t);
        f.close();
        let reopened = OpenFile::open(&svc, &path, pw("pw")).unwrap();
        assert_eq!(
            reopened.body().items[0].saved_at,
            t,
            "and it is in the file"
        );
        drop(reopened);
        f = OpenFile::open(&svc, &path, pw("pw")).unwrap();
    }
}

#[test]
fn slp1_secrets_zeroize_on_drop() {
    seam::reset();
    {
        let _password = pw("hunter2");
        let _p = SecretBytes::new(vec![7u8; 32]);
    }
    assert_eq!(seam::zeroized_drops(), 2);
    assert_eq!(seam::unzeroed_drops(), 0);
    let dir = scratch("zeroize");
    let path = dir.join("work.dat");
    seam::reset();
    let mut f = create_file(&std_services(), &path, "pw", vec![draft(1, 10)]);
    // The password and P are gone once the key derivation and wraps end.
    let while_open = seam::zeroized_drops();
    assert!(
        while_open >= 2,
        "password and P zeroized before the file closes"
    );
    assert!(f.k1_is_held());
    f.close();
    assert!(!f.k1_is_held());
    assert!(seam::zeroized_drops() > while_open, "K1 zeroized at close");
    assert_eq!(seam::unzeroed_drops(), 0);
}

#[test]
fn slp1_lock_file_empty_never_deleted() {
    let dir = scratch("lockfile");
    let path = dir.join("work.dat");
    let svc = std_services();
    let mut f = create_file(&svc, &path, "pw", vec![draft(1, 10)]);
    let lock = lock_path(&path);
    assert_eq!(lock, dir.join("work.dat.lock"));
    assert_eq!(fs::metadata(&lock).unwrap().len(), 0);
    let id = item_id(&f);
    f.save(id, &[draft(2, 10)]).unwrap();
    assert_eq!(fs::metadata(&lock).unwrap().len(), 0);
    f.close();
    assert!(lock.exists(), "never deleted");
    assert_eq!(fs::metadata(&lock).unwrap().len(), 0);
    drop(OpenFile::open(&svc, &path, pw("pw")).unwrap());
    assert!(lock.exists());
    assert_eq!(fs::metadata(&lock).unwrap().len(), 0);
}

#[test]
fn slp1_body_parser_never_panics() {
    let mut corpus: Vec<Vec<u8>> = vec![
        Vec::new(),
        vec![0xff; BODY_PLAINTEXT_LEN],
        vec![0xff; 3],
        vec![0u8; BODY_PLAINTEXT_LEN],
    ];
    for l in [0u32, 1, 1_048_364, 1_048_365, u32::MAX] {
        corpus.push(body_with_l(l, &[]));
        corpus.push(body_with_l(l, &[0xff; 64]));
    }
    // Lengths at u32 max inside a record, after a valid item record.
    let mut item = item_record_bytes(1, 1, 5);
    let mut huge = item.clone();
    huge.extend_from_slice(&[2, 0, 2, 0xff, 0xff, 0xff, 0xff]);
    corpus.push(body_with_l(huge.len() as u32, &huge));
    // Truncations of a valid body.
    item.extend(record_bytes(2, 2, &[7; 100]));
    let valid = body_with_l(item.len() as u32, &item);
    for cut in [
        0,
        1,
        3,
        4,
        5,
        10,
        11,
        35,
        36,
        100,
        143,
        1000,
        BODY_PLAINTEXT_LEN - 1,
    ] {
        corpus.push(valid[..cut].to_vec());
    }
    // Every kind byte as a first record, and as a record after an item.
    for kind in 0..=255u8 {
        let rec = record_bytes(u16::from(kind), 2, &[1, 2, 3]);
        corpus.push(body_with_l(rec.len() as u32, &rec));
        let mut after = item_record_bytes(1, 1, 5);
        after.extend(rec);
        corpus.push(body_with_l(after.len() as u32, &after));
    }
    let first: Vec<String> = corpus
        .iter()
        .map(|c| format!("{:?}", Body::parse(c)))
        .collect();
    for _ in 0..10 {
        let again: Vec<String> = corpus
            .iter()
            .map(|c| format!("{:?}", Body::parse(c)))
            .collect();
        assert_eq!(first, again);
    }
    assert!(first.iter().any(|r| r.starts_with("Ok")));
    assert!(first.iter().any(|r| r.starts_with("Err")));
}

// ---- rows added after the P1a GREEN, from the architect's ruling -----------

fn no_create_logged(ops: &TestOps) -> bool {
    !ops.log().iter().any(|e| e.starts_with("create "))
}

#[test]
fn slp1_save_unknown_item_changed() {
    let dir = scratch("unknownitem");
    let path = dir.join("work.dat");
    let ops = TestOps::new();
    let svc = services(ops.clone(), TestClock::at(5));
    let mut f = create_file(&svc, &path, "pw", vec![draft(1, 10)]);
    let id = item_id(&f);
    let before = fs::read(&path).unwrap();
    ops.log.lock().unwrap().clear();
    assert!(matches!(
        f.save([0xEE; 16], &[draft(2, 10)]),
        Err(SaveError::Changed)
    ));
    assert!(!f.is_open());
    assert!(!f.k1_is_held());
    assert!(lock_is_free(&path));
    assert_eq!(fs::read(&path).unwrap(), before);
    assert!(!tmp_path(&path).exists());
    assert!(no_create_logged(&ops));
    assert!(matches!(
        f.save(id, &[draft(3, 10)]),
        Err(SaveError::Changed)
    ));
}

#[test]
fn slp1_create_stat_error_fails_closed() {
    let dir = scratch("staterror");
    for (name, fault) in [("a", Fail::Stat), ("b", Fail::StatAfterTmp)] {
        let path = dir.join(format!("{name}.dat"));
        let ops = TestOps::new();
        let svc = services(ops.clone(), TestClock::at(5));
        ops.fail_at(Some(fault));
        match OpenFile::create(&svc, &path, pw("pw"), 1, vec![draft(1, 10)]) {
            Err(CreateError::Write(e)) => {
                assert_eq!(e.kind(), io::ErrorKind::PermissionDenied, "{name}");
            }
            other => panic!("{name}: expected Write, got {:?}", other.map(|_| ())),
        }
        if fault == Fail::Stat {
            assert!(no_create_logged(&ops), "{name}: nothing created");
        }
        assert!(!path.exists(), "{name}: no file");
        assert!(!tmp_path(&path).exists(), "{name}: no tmp");
        assert!(lock_is_free(&path), "{name}: lock free");
    }
}

#[test]
fn slp1_kdf_error_fails_closed() {
    let dir = scratch("kdferror");
    let bad = KdfParams {
        m_kib: 1,
        passes: 1,
        lanes: 1,
    };
    let ops = TestOps::new();
    let svc = SaveServices {
        ops: ops.clone(),
        kdf: bad,
        ..std_services()
    };
    let path = dir.join("a.dat");
    assert!(matches!(
        OpenFile::create(&svc, &path, pw("pw"), 1, vec![draft(1, 10)]),
        Err(CreateError::Write(_))
    ));
    assert!(no_create_logged(&ops));
    assert!(!path.exists());
    assert!(lock_is_free(&path));
    let made = dir.join("b.dat");
    drop(create_file(
        &std_services(),
        &made,
        "pw",
        vec![draft(1, 10)],
    ));
    assert!(matches!(
        OpenFile::open(&svc, &made, pw("pw")),
        Err(OpenError::Read(_))
    ));
    assert!(lock_is_free(&made));
}

#[test]
fn slp1_folder_flush_error_ignored() {
    let dir = scratch("flusherror");
    let path = dir.join("work.dat");
    let ops = TestOps::new();
    let svc = services(ops.clone(), TestClock::at(5));
    ops.fail_at(Some(Fail::SyncDir));
    let mut f = OpenFile::create(&svc, &path, pw("pw"), 1, vec![draft(1, 10)]).unwrap();
    let id = item_id(&f);
    f.save(id, &[draft(2, 10)]).unwrap();
    f.save(id, &[draft(3, 11)]).unwrap();
    let log = ops.log();
    let renames = log.iter().filter(|e| e.starts_with("rename ")).count();
    assert_eq!(renames, 3, "create and two saves");
    for (i, e) in log.iter().enumerate() {
        if e.starts_with("rename ") {
            assert_eq!(log[i + 1], "sync_dir", "a folder flush after each rename");
        }
    }
    ops.fail_at(None);
    drop(f);
    let g = OpenFile::open(&svc, &path, pw("pw")).unwrap();
    assert_eq!(g.body().items[0].records, vec![draft(3, 11)]);
}
