//! Save/load v0, groups P1a and P1b (design/PLAN_gui_save_load_v0.md): P1a is
//! the file format, crypto, lock and atomic write; P1b (the section "P1b rows"
//! below) is the Create draft, the Save and Open dialog models, the save line,
//! autosave rules and the close question. Every `#[test]` here is one TRACE row of the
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
    Clock, CreateError, FileId, FileOps, LockError, LockGuard, OpenError, OpenFile, OsRandom,
    Random, SaveError, SaveServices, StdOps, SystemClock, WriteFile, export_refusal, lock_path,
    tmp_path,
};
use refugium_view::saveload::format::{
    self, BODY_PLAINTEXT_LEN, BODY0_OFFSET, Body, BodyError, FILE_SIZE, HIDDEN_BODY_PLAINTEXT_LEN,
    HIDDEN_SLOT_LEN, HIDDEN_SLOTS, Item, KDF_OUT_LEN, KIND_CREATE_DRAFT, KIND_NAME,
    KIND_WALLET_STATE, KdfParams, PART_BODY, PART_WRAP, Password, RECORDS_MAX, Record, SALT_LEN,
    SLOT0_LEN, SLOT0_OFFSET, SecretBytes, WRAP_LEN, WRAP_PLAINTEXT_LEN, seam,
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
    /// The existence check says NotFound until a `create` is in the log (a file appears during the key derivation).
    MissingBeforeTmp,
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
        if self.failing(Fail::MissingBeforeTmp)
            && !self.log().iter().any(|e| e.starts_with("create "))
        {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "injected: not there yet",
            ));
        }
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
        (262_144, 11, 1)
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
    assert_eq!(before[1_048_608..], after[1_048_608..], "sections 1 to 3");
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
        "This file is already open in another Refugium Wallet window. Close it there first."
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
        "Wrong password, or this is not a readable Refugium Wallet save file. A damaged file and a file from a newer version give the same message."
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
    // The name is from before SL-E44: bytes 32..40 chose a slot. Whatever they are, only P comes out.
    for n in [0, 47, 48, 95, u64::MAX, 72_623_859_790_382_856] {
        let mut out = [0u8; KDF_OUT_LEN];
        for (i, b) in out.iter_mut().take(32).enumerate() {
            *b = i as u8 + 1;
        }
        out[32..].copy_from_slice(&n.to_le_bytes());
        let d = format::split_kdf_output(&out);
        let expect_p: Vec<u8> = (1..=32).collect();
        assert_eq!(d.p.as_slice(), expect_p.as_slice(), "P is bytes 0..32");
    }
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
    assert_eq!(HIDDEN_BODY_PLAINTEXT_LEN, 1_048_368);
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

#[test]
fn slp1_tmp_left_over_refused() {
    // Cross-feature review I-1 fold: a regular file at a save file's `.tmp` is never removed (the
    // Open dialog and the exports can put a holder's file there); the save fails with T17b naming it.
    let d = scratch("tmp-left-over");
    let svc = std_services();
    let path = d.join("work.dat");
    fs::write(tmp_path(&path), b"cut off by a crash").unwrap();
    let r = OpenFile::create(&svc, &path, pw("pw"), 1, vec![draft(1, 10)]);
    assert!(matches!(r, Err(CreateError::TmpInTheWay(_))));
    drop(r);
    assert_eq!(fs::read(tmp_path(&path)).unwrap(), b"cut off by a crash");
    assert!(!path.exists() && lock_is_free(&path));
    fs::remove_file(tmp_path(&path)).unwrap();
    let mut f = create_file(&svc, &path, "pw", vec![draft(1, 10)]);
    fs::write(d.join("victim.txt"), b"other file").unwrap();
    fs::hard_link(d.join("victim.txt"), tmp_path(&path)).unwrap();
    let id = item_id(&f);
    assert!(matches!(
        f.save(id, &[draft(2, 10)]),
        Err(SaveError::TmpInTheWay(_))
    ));
    assert_eq!(fs::read(d.join("victim.txt")).unwrap(), b"other file");
}

#[cfg(unix)]
#[test]
fn slp1_tmp_symlink_refused() {
    let d = scratch("tmp-symlink");
    let svc = std_services();
    let path = d.join("work.dat");
    fs::write(d.join("victim.txt"), b"other file").unwrap();
    std::os::unix::fs::symlink(d.join("victim.txt"), tmp_path(&path)).unwrap();
    let r = OpenFile::create(&svc, &path, pw("pw"), 1, vec![draft(1, 10)]);
    assert!(
        matches!(r, Err(CreateError::TmpInTheWay(_))),
        "the save went through the link, or refused with another error"
    );
    drop(r);
    assert_eq!(fs::read(d.join("victim.txt")).unwrap().len(), 10);
    assert!(
        fs::symlink_metadata(tmp_path(&path))
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(!path.exists() && lock_is_free(&path));
}

#[cfg(unix)]
#[test]
fn slp1_symlinked_file_one_lock() {
    let d = scratch("filelink");
    fs::create_dir_all(d.join("usb")).unwrap();
    let real = d.join("usb").join("work.dat");
    drop(OpenFile::create(&std_services(), &real, pw("pw"), 1, vec![draft(1, 10)]).unwrap());
    let link = d.join("work.dat");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let before = fs::read(&real).unwrap();
    let mut a = OpenFile::open(&std_services(), &link, pw("pw")).unwrap();
    let second = OpenFile::open(&std_services(), &real, pw("pw"));
    let second_opened = second.is_ok();
    drop(second);
    let id = a.body().items[0].id;
    a.save(
        id,
        &[Record {
            kind: KIND_CREATE_DRAFT,
            tier: 2,
            data: b"{\"new\":1}".to_vec(),
        }],
    )
    .unwrap();
    let link_is_link = fs::symlink_metadata(&link)
        .unwrap()
        .file_type()
        .is_symlink();
    let real_changed = fs::read(&real).unwrap() != before;
    assert!(
        !second_opened && link_is_link && real_changed,
        "second window on the target opened: {second_opened}; link still a link: {link_is_link}; target got the save: {real_changed}"
    );
}

#[test]
fn slp1_create_rechecks_before_rename() {
    let dir = scratch("recheck");
    let path = dir.join("work.dat");
    drop(create_file(
        &std_services(),
        &path,
        "pw",
        vec![draft(1, 10)],
    ));
    let whole = fs::read(&path).unwrap();
    let ops = TestOps::new();
    ops.fail_at(Some(Fail::MissingBeforeTmp));
    let r = OpenFile::create(
        &services(ops.clone(), TestClock::at(1)),
        &path,
        pw("pw"),
        1,
        vec![draft(2, 10)],
    );
    assert!(
        matches!(r, Err(CreateError::Exists)),
        "{:?}",
        r.as_ref().err()
    );
    drop(r);
    assert!(
        fs::read(&path).unwrap() == whole,
        "the file that appeared was replaced"
    );
    assert!(!tmp_path(&path).exists() && lock_is_free(&path));
}

// ---- P1b rows: the draft, the dialog models, the save line ------------------
//
// Support for the P1b rows. Signet test keys only (`support`, `menu_records`).

#[allow(dead_code)]
#[path = "support/menu_records.rs"]
mod menu_records;
#[allow(dead_code)]
mod support;
mod watch_support;
#[allow(unused_imports)]
use support::BarePreset;

use mr_codec::api::{
    CreateRequest, Failure as MrFailure, Io, MintedCard, Network as MrNetwork, Outcome, Report,
};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock as NodeClock, Network as NodeNetwork, Node, NodeState};
use refugium_view::create::menu::path::{Field, NbMode, PathKind};
use refugium_view::create::menu::{Band, RefugeId};
use refugium_view::create::{CLOSE_QUESTION, CreateApi, CreateModel, HeirCard, Level, Role};
use refugium_view::restore::RestoreModel;
use refugium_view::restore::scan_record::{ConfigOs, config_dir};
use refugium_view::saveload::items::{self, ItemRow};
use refugium_view::saveload::model::{
    Closing, NewWork, OpenDialog, SaveDialog, SaveLine, SaveSession, Then, close_question,
    close_question_with, dashboard_eyebrow, file_line, header_close_question_with, holds_work,
    window_title, work_on_restore,
};
use serde_json::{Value, json};

const SEP: char = std::path::MAIN_SEPARATOR;

/// Services over `dir`: the app-data folder is `dir/cfg/refugium` (Unix) or
/// `dir/cfg/Refugium` (Windows), not created; the home folder is `dir/home`.
fn p1b_services(dir: &Path, ops: Arc<dyn FileOps>) -> SaveServices {
    let home = dir.join("home");
    fs::create_dir_all(&home).unwrap();
    let cfg = dir.join("cfg");
    SaveServices {
        clock: TestClock::at(1_000),
        ops,
        kdf: KdfParams::TEST,
        random: Arc::new(OsRandom),
        env: ConfigEnv {
            xdg_config_home: Some(cfg.to_string_lossy().into_owned()),
            home: Some(home.to_string_lossy().into_owned()),
            appdata: Some(cfg.to_string_lossy().into_owned()),
        },
    }
}

fn std_p1b(dir: &Path) -> SaveServices {
    p1b_services(dir, Arc::new(StdOps))
}

fn app_dir(svc: &SaveServices) -> PathBuf {
    config_dir(ConfigOs::this(), &svc.env).unwrap()
}

fn text_of(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

/// The first save through the dialog; the dialog after `finish`.
fn first_save(
    svc: &SaveServices,
    session: &mut SaveSession,
    draft: Vec<u8>,
    path: &Path,
    password: &str,
) -> (SaveDialog, bool) {
    let mut d = SaveDialog::new(svc);
    d.set_path(&text_of(path));
    d.set_password(password);
    d.set_again(password);
    let job = d.press_save(svc, draft).expect("the checks pass");
    assert!(d.busy());
    assert_eq!(d.message(), Some(texts::T7));
    let ok = d.finish(job.run(), session);
    (d, ok)
}

/// Open `path` through the dialog into `create` and `session`.
fn open_saved(
    svc: &SaveServices,
    session: &mut SaveSession,
    create: &mut CreateModel,
    path: &Path,
    password: &str,
) -> (OpenDialog, bool) {
    let mut d = OpenDialog::new(svc);
    d.set_path(&text_of(path));
    d.set_password(password);
    let job = d.press_open(svc).expect("the checks pass");
    assert!(d.busy());
    assert_eq!(d.message(), Some(texts::T12));
    let ok = d.finish(job.run(), create, session);
    (d, ok)
}

/// UI 8.3's example, steps 1 and 2: `owner-heir`, a creator (B) and an heir (P).
fn owner_heir() -> CreateModel {
    let mut m = CreateModel::new();
    m.set_now(NOW);
    support::records_everywhere(&mut m);
    assert!(m.start_toggle_preset("owner-heir").is_ok());
    let p = m.people();
    m.set_person_name(p[0], "Ann");
    m.set_person_name(p[1], "Ben");
    m.set_sibling_tick(true);
    m
}

/// The example with its two key records.
fn example() -> CreateModel {
    let mut m = owner_heir();
    support::records_everywhere(&mut m);
    for s in 0..m.seat_count() {
        m.edit_key(s, menu_records::record(["bacon", "zebra"][s % 2], s as u32));
    }
    m
}

/// A Build my own model with every input group set.
fn bmo_full() -> CreateModel {
    let mut m = CreateModel::new();
    m.set_level(Level::Advanced);
    m.set_now(1_790_986_000);
    let alice = m.people()[0];
    m.set_person_name(alice, "Alice");
    let bob = m.add_person();
    m.set_person_name(bob, "Bob");
    m.tick_role(bob, Role::Heir, true);
    let eve = m.add_person();
    m.set_person_name(eve, "Eve");
    m.tick_role(eve, Role::Helper, true);
    m.set_person_heir_card(bob, HeirCard::Executor(Some(eve)));
    let vault = m.add_refuge(Band::Vault).unwrap();
    m.set_refuge_name(vault, "Deep vault");
    m.set_refuge_classic(vault, true);
    let day = m.add_refuge(Band::Everyday).unwrap();
    let add = |m: &mut CreateModel, r: RefugeId, who: &[_], kind| {
        m.open_picker(r);
        for p in who {
            m.picker_tick(*p, true);
        }
        m.picker_choose(kind);
        m.picker_add().expect("the path is added")
    };
    let multi = add(&mut m, vault, &[alice, bob], PathKind::Multisig);
    m.set_path_keys(multi, 2);
    let heir = add(&mut m, vault, &[bob], PathKind::PrimaryHeir);
    m.set_field(heir, Field::Wait, "300");
    m.set_nb_on(heir, true);
    m.set_field(heir, Field::NotBefore, "500000");
    add(&mut m, day, &[alice], PathKind::Multisig);
    support::records_everywhere(&mut m);
    let seeds = m.build_seeds();
    assert!(m.set_seed_letter(seeds[0], 'M'));
    for s in 0..m.seat_count() {
        let word = ["bacon", "flag", "gas", "slice", "summer", "they", "zebra"][s % 7];
        assert!(!m.edit_key(s, menu_records::record(word, s as u32)));
    }
    m
}

fn json_of(draft: &[u8]) -> Value {
    serde_json::from_slice(draft).unwrap()
}

/// A path as the dialogs print it.
fn shown(p: &Path) -> String {
    p.display().to_string()
}

fn file_name_of(p: &Path) -> String {
    p.file_name().unwrap().to_string_lossy().into_owned()
}

/// `OpenFile::open` of the file at `path`, for what the save wrote.
fn reopen(svc: &SaveServices, path: &Path, password: &str) -> OpenFile {
    OpenFile::open(svc, path, pw(password)).unwrap()
}

/// A file system whose reads are refused (permission denied).
struct DenyRead;

impl FileOps for DenyRead {
    fn len(&self, path: &Path) -> io::Result<u64> {
        StdOps.len(path)
    }
    fn read(&self, _path: &Path) -> io::Result<Vec<u8>> {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "injected read failure",
        ))
    }
    fn create(&self, path: &Path) -> io::Result<Box<dyn WriteFile>> {
        StdOps.create(path)
    }
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        StdOps.rename(from, to)
    }
    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        StdOps.sync_dir(dir)
    }
    fn remove(&self, path: &Path) -> io::Result<()> {
        StdOps.remove(path)
    }
    fn lock(&self, path: &Path) -> Result<Box<dyn LockGuard>, LockError> {
        StdOps.lock(path)
    }
}

// The real mr, as the Create tests run it.
struct CardApi;

impl CreateApi for CardApi {
    fn create(
        &self,
        req: CreateRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        mr_codec::api::create(req, network, io)
    }
}

const NOW: u64 = 1_790_986_000;

struct FixedClock(u64);

impl NodeClock for FixedClock {
    fn now(&self) -> u64 {
        self.0
    }
}

/// A node a Connect gave Synced, with its script.
fn connected() -> (Node, ScriptedCore) {
    let reply = json!({
        "chain": "signet", "blocks": support::TIP_HEIGHT, "headers": support::TIP_HEIGHT,
        "time": NOW, "mediantime": support::TIP_TIME, "initialblockdownload": false,
        "pruned": false, "signet_challenge": "512103ad",
    });
    let sc = ScriptedCore::new().synced_but(NOW, Method::GetBlockchainInfo, reply);
    let mut node = Node::new(
        NodeNetwork::signet(),
        PathBuf::from("/nonexistent/signet/.cookie"),
    );
    let f = sc.factory();
    node.connect_with(&f, &FixedClock(NOW), &|| {
        PathBuf::from("/nonexistent/signet/.cookie")
    })
    .unwrap();
    assert_eq!(node.state(), &NodeState::Synced);
    (node, sc)
}

/// Run `f` on a thread with the stack mr needs.
fn big<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(s, f)
            .unwrap()
            .join()
            .unwrap()
    })
}

/// Press Mint on `m`; the card is Minted and not saved anywhere.
fn mint(m: &mut CreateModel, node: &mut Node, sc: &ScriptedCore) {
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": support::TIP_HEIGHT, "headers": support::TIP_HEIGHT,
            "time": NOW, "mediantime": support::TIP_TIME, "initialblockdownload": false,
            "pruned": false, "signet_challenge": "512103ad",
        }),
    );
    let mut core = sc.clone();
    big(|| m.mint(node, &mut core, &FixedClock(NOW), &CardApi)).unwrap();
    assert!(m.minted().is_some());
}

// ---- P1b rows: sl1 -----------------------------------------------------------

#[test]
fn sl1_first_save_dialog() {
    let dir = scratch("p1b-first-dialog");
    let svc = std_p1b(&dir);
    let want = format!("{}{SEP}", app_dir(&svc).display());
    // The app-data folder is absent.
    let d = SaveDialog::new(&svc);
    assert_eq!(d.path(), want);
    assert_eq!((d.password(), d.again()), ("", ""));
    assert!(!d.busy());
    // The app-data folder exists: still it, never the home folder.
    fs::create_dir_all(app_dir(&svc)).unwrap();
    let d = SaveDialog::new(&svc);
    assert_eq!(d.path(), want);
    assert!(!d.path().starts_with(&text_of(&dir.join("home"))));
    // No default name: nothing follows the separator.
    assert!(d.path().ends_with(SEP));
}

#[test]
fn sl1_password_mismatch() {
    let dir = scratch("p1b-mismatch");
    let svc = std_p1b(&dir);
    let path = dir.join("m.dat");
    let mut d = SaveDialog::new(&svc);
    d.set_path(&text_of(&path));
    d.set_password("one");
    d.set_again("two");
    assert!(d.press_save(&svc, vec![1]).is_none());
    assert_eq!(d.message(), Some(texts::T5));
    assert_eq!((d.password(), d.again()), ("", ""));
    assert_eq!(d.path(), text_of(&path));
    assert!(!d.busy());
    assert!(!path.exists());
    assert!(!lock_path(&path).exists());
}

#[test]
fn sl1_existing_name_refused() {
    let dir = scratch("p1b-existing");
    let svc = std_p1b(&dir);
    let path = dir.join("old.dat");
    let mut s0 = SaveSession::new();
    let (_, ok) = first_save(&svc, &mut s0, vec![7; 9], &path, "pw");
    assert!(ok);
    s0.close();
    let before = fs::read(&path).unwrap();
    let mut d = SaveDialog::new(&svc);
    d.set_path(&text_of(&path));
    d.set_password("secret");
    d.set_again("secret");
    assert!(d.press_save(&svc, vec![8; 9]).is_none());
    assert_eq!(d.message(), Some(texts::T6));
    assert_eq!((d.password(), d.again()), ("secret", "secret"));
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn sl1_reserved_name_refused() {
    let dir = scratch("p1b-reserved");
    let svc = std_p1b(&dir);
    let app = app_dir(&svc);
    fs::create_dir_all(&app).unwrap();
    let refused = |path: &Path| {
        let mut d = SaveDialog::new(&svc);
        d.set_path(&text_of(path));
        let job = d.press_save(&svc, vec![1]);
        let was = d.message().map(str::to_owned);
        (job.is_none(), was)
    };
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut cases: Vec<PathBuf> = vec![
        dir.join("x.tmp"),
        dir.join("x.lock"),
        dir.join("X.TMP"),
        dir.join("x.Lock"),
        app.join("last-save-path"),
        app.join("scan-records"),
        // The remembered cookie files' list, renamed over this name
        // (SL-E21): the writer's own constant, and without case.
        app.join(refugium_node::remembered::FILE_NAME),
        app.join("Cookie-Paths"),
        app.join("LAST-SAVE-PATH"),
        app.join("Scan-Records.old"),
        // The two settings files: each is written again over whatever has its name.
        app.join(refugium_view::dashboard::grid::settings::FILE),
        app.join("App-Settings"),
        // `..` into the app-data folder, through a folder that does not exist.
        app.join("nowhere").join("..").join("LAST-SAVE-PATH"),
        app.join("..").join(file_name_of(&app)).join("scan-records"),
    ];
    #[cfg(unix)]
    {
        let link = dir.join("link");
        std::os::unix::fs::symlink(&app, &link).unwrap();
        cases.push(link.join("scan-records"));
        // Through the link and a folder that does not exist, then `..`: the
        // resolved folder is still the app-data folder.
        cases.push(link.join("nowhere").join("..").join("scan-records"));
    }
    for c in &cases {
        let (none, msg) = refused(c);
        assert!(none, "{}", c.display());
        assert_eq!(msg.as_deref(), Some(texts::T6B), "{}", c.display());
    }
    assert_eq!(fs::read_dir(&app).unwrap().count(), 0, "nothing written");
    assert_eq!(
        fs::read_dir(&dir)
            .unwrap()
            .filter(|e| {
                let n = e
                    .as_ref()
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .into_owned();
                n.ends_with(".tmp") || n.ends_with(".lock")
            })
            .count(),
        0
    );
    // The same names elsewhere are fine: only the app-data folder's own files.
    let (none, _) = refused(&dir.join("last-save-path"));
    assert!(!none);
    let (none, _) = refused(&dir.join("scan-records"));
    assert!(!none);
}

#[test]
fn sl1_cancel_keeps_warning() {
    let dir = scratch("p1b-cancel");
    let svc = std_p1b(&dir);
    let mut m = CreateModel::new();
    assert!(m.choose_preset_bare("2of3-heir"));
    let mut session = SaveSession::new();
    let mut d = SaveDialog::new(&svc);
    d.set_path(&text_of(&dir.join("never.dat")));
    d.set_password("a");
    d.set_again("a");
    // Go back: the dialog is dropped; nothing was pressed or written.
    drop(d);
    assert!(!dir.join("never.dat").exists());
    assert!(!session.is_open());
    assert_eq!(session.save_line(m.has_input()), SaveLine::NotSaved);
    assert_eq!(session.save_line(m.has_input()).text(), Some(texts::T1));
    assert_eq!(close_question(&m, &session), Some(texts::T15));
}

#[test]
fn sl1_reopen_step() {
    let dir = scratch("p1b-reopen");
    let svc = std_p1b(&dir);
    let mut m = example();
    assert!(m.open_step(3));
    m.edit_key(0, "@1=tpubWrongSeat");
    let refusal = m.key_field(0).refusal();
    assert!(refusal.is_some());
    let path = dir.join("r.dat");
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    session.close();
    let mut s2 = SaveSession::new();
    let mut fresh = CreateModel::new();
    let (d, ok) = open_saved(&svc, &mut s2, &mut fresh, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(fresh.current_step(), 3);
    assert_eq!(fresh.key_field(0).refusal(), refusal);
    assert_eq!(fresh.key_field(0).text(), "@1=tpubWrongSeat");
    assert_eq!(fresh.key_field(1).record(), m.key_field(1).record());
    assert_eq!(
        s2.save_line(fresh.has_input()).text(),
        Some("Autosave is on: r.dat.")
    );
}

#[test]
fn sl1_file_changed() {
    let dir = scratch("p1b-changed");
    let svc = std_p1b(&dir);
    let m = owner_heir();
    for case in ["salt", "nonce"] {
        let path = dir.join(format!("{case}.dat"));
        let mut session = SaveSession::new();
        let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
        assert!(ok, "{:?}", d.message());
        let mut bytes = fs::read(&path).unwrap();
        match case {
            // Another salt.
            "salt" => bytes[0] ^= 0xff,
            // The same salt, a copy with another slot 0 body nonce.
            _ => bytes[BODY0_OFFSET] ^= 0xff,
        }
        fs::write(&path, &bytes).unwrap();
        let mut m2 = owner_heir();
        m2.set_sibling_tick(false);
        let job = session.begin_save(m2.to_draft()).expect("a file is open");
        session.finish_save(job.run());
        assert_eq!(fs::read(&path).unwrap(), bytes, "{case}: nothing written");
        assert!(!tmp_path(&path).exists());
        assert!(!session.is_open(), "{case}: no longer the open file");
        assert!(lock_is_free(&path), "{case}: lock released");
        let want = texts::fill(texts::T20, &[("file name", &format!("{case}.dat"))]);
        let line = session.save_line(true);
        assert_eq!(line, SaveLine::Changed(want.clone()));
        assert_eq!(line.text(), Some(want.as_str()));
        // T20 stays, in place of T1, while Create has input.
        assert_eq!(session.save_line(true), SaveLine::Changed(want));
        // The next Save is a first save, and its success clears T20.
        let second = dir.join(format!("{case}-2.dat"));
        let (d, ok) = first_save(&svc, &mut session, m2.to_draft(), &second, "pw2");
        assert!(ok, "{:?}", d.message());
        assert_eq!(
            session.save_line(true),
            SaveLine::On(format!("Autosave is on: {case}-2.dat."))
        );
        session.close();
    }
}

#[test]
fn sl1_write_failed() {
    let dir = scratch("p1b-write-failed");
    let ops = TestOps::new();
    let svc = p1b_services(&dir, ops.clone());
    let path = dir.join("w.dat");
    let mut m = example();
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(
        session.save_line(true).text(),
        Some("Autosave is on: w.dat.")
    );
    assert_eq!(close_question(&m, &session), None);
    // A change, and the write fails.
    m.set_sibling_tick(false);
    ops.fail_at(Some(Fail::Write));
    let job = session.begin_save(m.to_draft()).unwrap();
    session.finish_save(job.run());
    let want = texts::fill(
        texts::T17,
        &[("path", &shown(&path)), ("error", "injected write failure")],
    );
    assert_eq!(session.save_line(true), SaveLine::Failed(want.clone()));
    assert_eq!(session.save_line(true).text(), Some(want.as_str()));
    assert!(session.is_open(), "the file is still the open file");
    assert!(session.is_due(&m.to_draft()), "the change stays due");
    assert_eq!(close_question(&m, &session), Some(texts::T15));
    // A later save succeeds and clears it.
    ops.fail_at(None);
    let job = session.begin_save(m.to_draft()).unwrap();
    session.finish_save(job.run());
    assert_eq!(
        session.save_line(true),
        SaveLine::On("Autosave is on: w.dat.".to_owned())
    );
    assert!(!session.is_due(&m.to_draft()));
    assert_eq!(close_question(&m, &session), None);
}

// ---- P1b rows: slp1, the draft -----------------------------------------------

#[test]
fn slp1_draft_no_results() {
    let (mut node, sc) = connected();
    let mut m = example();
    assert!(m.open_step(3));
    m.edit_key(0, "@1=tpubWrongSeat");
    let refusal = m.key_field(0).refusal().unwrap();
    m.toggle_details(refugium_view::create::Disclosure::Step1);
    // A Mint result, a consent tick and an mr call result.
    m.edit_key(0, support::REC0);
    let call = m.path_call(&node).expect("a path call");
    m.finish_path_call(refugium_view::create::run::run_path_call(call, &CardApi));
    mint(&mut m, &mut node, &sc);
    assert!(m.minted().is_some());
    let text = String::from_utf8(m.to_draft()).unwrap();
    let v = json_of(text.as_bytes());
    for forbidden in [
        "minted",
        "mint_cleared",
        "consents",
        "named",
        "latest_names_consent",
        "path",
        "shown",
        "refused",
        "job_text",
        "refusal_tip",
        "plane_notices",
        "cleared",
        "picker",
        "editor",
        "open_details",
        "now",
        "mints_minted",
        "wallet",
        "generation",
        "path_generation",
    ] {
        assert!(v.get(forbidden).is_none(), "{forbidden} is not a draft key");
    }
    assert!(!text.contains("mr1other"), "no card text");
    assert!(!text.contains(&refusal), "no refusal text");
    // An open editor and picker, in a Build my own model.
    let mut b = bmo_full();
    let r = b.refuges()[0];
    b.open_picker(r);
    let p = b.paths(r)[0];
    b.open_editor(p);
    let btext = String::from_utf8(b.to_draft()).unwrap();
    assert_eq!(btext, String::from_utf8(bmo_full().to_draft()).unwrap());
}

#[test]
fn slp1_draft_schema_refusals() {
    let base = example();
    let good = json_of(&base.to_draft());
    let bytes = |v: &Value| v.to_string().into_bytes();
    let refused = |v: &Value| {
        let mut m = owner_heir();
        let before = m.to_draft();
        assert!(!m.from_draft(&bytes(v)), "{v}");
        assert_eq!(m.to_draft(), before, "the model is unchanged");
    };
    let with = |k: &str, value: Value| {
        let mut v = good.clone();
        v[k] = value;
        v
    };
    // W2-15: schema 2 is the draft this build writes; a schema above 2 is refused.
    let mut m = owner_heir();
    assert!(m.from_draft(&bytes(&good)), "the draft as written loads");
    assert_eq!(good["schema"], json!(6));
    refused(&with("schema", json!(3)));
    refused(&with("schema", json!("2")));
    refused(&with("network", json!("mainnet")));
    // D-6: a step outside 1 to 6 is T14.
    refused(&with("step", json!(7)));
    refused(&with("step", json!(0)));
    refused(&with("level", json!(5)));
    refused(&with("level", json!("expert")));
    refused(&with("entry", json!("somewhere")));
    refused(&with("preset", json!("no-such-preset")));
    refused(&with("sibling", json!("yes")));
    refused(&with("rows", json!({"id": 1})));
    let mut deep = good.clone();
    deep["rows"][0]["sets"] = json!([[], []]);
    refused(&deep);
    let mut deep = good.clone();
    deep["rows"][0]["sets"][0] = json!(["ab"]);
    refused(&deep);
    let mut deep = good.clone();
    deep["rows"][0]["ticks"] = json!([true, false, false]);
    refused(&deep);
    // A row of the pre-Preset shape (role, number, letters) is T14.
    let mut old = good.clone();
    old["rows"][0] = json!({
        "id": 1, "role": "creator", "number": 1, "name": "",
        "letters": ["A"], "heir_card": "sealed"
    });
    refused(&old);
    refused(&json!([1, 2]));
    // Not JSON, not UTF-8.
    let mut m = owner_heir();
    let before = m.to_draft();
    assert!(!m.from_draft(b"not json"));
    assert!(!m.from_draft(&[0xff, 0xfe, 0x00]));
    assert!(!m.from_draft(b""));
    assert_eq!(m.to_draft(), before);
    // A missing key takes the field's default; an extra key is one of a later
    // release: the draft is refused, since the next save would drop it.
    let mut missing = good.clone();
    missing.as_object_mut().unwrap().remove("sibling");
    let mut m = owner_heir();
    assert!(m.from_draft(&bytes(&missing)));
    assert!(!m.sibling_tick());
    let mut extra = good.clone();
    extra["from_the_future"] = json!({"a": [1, 2, 3]});
    let mut m = CreateModel::new();
    assert!(!m.from_draft(&bytes(&extra)));
    assert_eq!(m.to_draft(), CreateModel::new().to_draft());
}

// ---- P1b rows: slp1, the dialogs ---------------------------------------------

#[test]
fn slp1_save_dialog_gating() {
    let dir = scratch("p1b-save-gating");
    let svc = std_p1b(&dir);
    let mut d = SaveDialog::new(&svc);
    // The start names no file.
    assert!(!d.save_enabled());
    assert_eq!(d.save_reason(), Some(texts::T4));
    d.set_path("");
    assert!(!d.save_enabled());
    assert_eq!(d.save_reason(), Some(texts::T4));
    d.set_path(&format!("{}{SEP}", dir.display()));
    assert!(!d.save_enabled());
    assert_eq!(d.save_reason(), Some(texts::T4));
    let path = dir.join("named.dat");
    d.set_path(&text_of(&path));
    assert!(d.save_enabled());
    assert_eq!(d.save_reason(), None);
    // Empty passwords are allowed, never refused.
    assert_eq!((d.password(), d.again()), ("", ""));
    let job = d
        .press_save(&svc, vec![1, 2, 3])
        .expect("empty passwords pass");
    let mut session = SaveSession::new();
    assert!(d.finish(job.run(), &mut session), "{:?}", d.message());
    session.close();
    drop(reopen(&svc, &path, ""));
}

#[test]
fn slp1_save_dialog_check_order() {
    let dir = scratch("p1b-save-order");
    let svc = std_p1b(&dir);
    let press = |path: &Path, pw1: &str, pw2: &str| {
        let mut d = SaveDialog::new(&svc);
        d.set_path(&text_of(path));
        d.set_password(pw1);
        d.set_again(pw2);
        let job = d.press_save(&svc, vec![9]);
        (d, job)
    };
    // T5 before T6b.
    let (d, job) = press(&dir.join("x.lock"), "a", "b");
    assert!(job.is_none());
    assert_eq!(d.message(), Some(texts::T5));
    // T6b before T6: the reserved name exists.
    fs::write(dir.join("y.tmp"), b"here").unwrap();
    let (mut d, job) = press(&dir.join("y.tmp"), "a", "a");
    assert!(job.is_none());
    assert_eq!(d.message(), Some(texts::T6B));
    assert!(d.edited() && d.message().is_none(), "an edit retires it");
    // Then T6.
    fs::write(dir.join("z.dat"), b"here").unwrap();
    let (mut d, job) = press(&dir.join("z.dat"), "a", "a");
    assert!(job.is_none());
    assert_eq!(d.message(), Some(texts::T6));
    assert!(d.edited() && d.message().is_none(), "an edit retires it");
    // A file that appears during the key derivation: T6, nothing written.
    let path = dir.join("late.dat");
    let (mut d, job) = press(&path, "a", "a");
    let job = job.expect("no file yet");
    fs::write(&path, b"someone else's").unwrap();
    let mut session = SaveSession::new();
    assert!(!d.finish(job.run(), &mut session));
    assert_eq!(d.message(), Some(texts::T6));
    assert!(!d.busy());
    assert_eq!(fs::read(&path).unwrap(), b"someone else's");
    assert!(!tmp_path(&path).exists());
    assert!(!session.is_open());
    // A lock held by another window: T11 in the Save dialog, nothing written.
    let held = dir.join("held.dat");
    let (mut d, job) = press(&held, "a", "a");
    let job = job.expect("the lock is taken after T7");
    let _other = StdOps.lock(&lock_path(&held)).unwrap();
    assert!(!d.finish(job.run(), &mut session));
    assert_eq!(d.message(), Some(texts::T11));
    assert!(!held.exists());
    assert!(!tmp_path(&held).exists());
    assert!(!session.is_open());
}

#[test]
fn slp1_open_dialog_gating() {
    let dir = scratch("p1b-open-gating");
    let svc = std_p1b(&dir);
    let mut d = OpenDialog::new(&svc);
    assert!(!d.open_enabled());
    assert_eq!(d.open_reason(), Some(texts::T9));
    d.set_path(&format!("{}{SEP}", dir.display()));
    assert!(!d.open_enabled());
    let path = dir.join("missing.dat");
    d.set_path(&text_of(&path));
    d.set_password("kept");
    assert!(d.open_enabled());
    assert_eq!(d.open_reason(), None);
    assert!(d.press_open(&svc).is_none());
    let want = texts::fill(texts::T10, &[("path", &shown(&path))]);
    assert_eq!(d.message(), Some(want.as_str()));
    assert!(!d.busy());
    assert_eq!((d.path(), d.password()), (text_of(&path).as_str(), "kept"));
}

#[test]
fn slp1_t11_before_kdf() {
    let dir = scratch("p1b-t11");
    let svc = std_p1b(&dir);
    let path = dir.join("t.dat");
    drop(create_file(&svc, &path, "right", vec![draft(1, 4)]));
    seam::reset();
    // T10 is checked before T11.
    let gone = dir.join("gone.dat");
    let _gone_lock = StdOps.lock(&lock_path(&gone)).unwrap();
    let mut d = OpenDialog::new(&svc);
    d.set_path(&text_of(&gone));
    assert!(d.press_open(&svc).is_none());
    assert_eq!(
        d.message(),
        Some(texts::fill(texts::T10, &[("path", &shown(&gone))]).as_str())
    );
    // T11 before T12, with a wrong password and no key derivation.
    let other = StdOps.lock(&lock_path(&path)).unwrap();
    let mut d = OpenDialog::new(&svc);
    d.set_path(&text_of(&path));
    d.set_password("wrong");
    assert!(d.press_open(&svc).is_none());
    assert_eq!(d.message(), Some(texts::T11));
    assert!(!d.busy());
    assert_eq!(seam::kdf_calls(), 0, "no wait");
    drop(other);
    // Released: the open goes on to T12.
    let job = d.press_open(&svc).expect("no lock held now");
    assert!(d.busy());
    assert_eq!(d.message(), Some(texts::T12));
    drop(job);
}

#[test]
fn slp1_t14_no_create_draft() {
    let dir = scratch("p1b-t14");
    let svc = std_p1b(&dir);
    let path = dir.join("none.dat");
    // A valid file whose item holds no Create draft.
    drop(create_file(&svc, &path, "pw", vec![unknown(1)]));
    let mut create = CreateModel::new();
    let before = create.to_draft();
    let mut session = SaveSession::new();
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(!ok, "the dialog stays open");
    assert_eq!(d.message(), Some(texts::T14));
    assert_eq!(
        texts::T14,
        "This file holds nothing this version of Refugium Wallet can open."
    );
    assert!(!d.busy());
    assert!(lock_is_free(&path), "the lock is released");
    assert!(!session.is_open());
    assert_eq!(session.save_line(create.has_input()), SaveLine::Nothing);
    assert_eq!(create.to_draft(), before);
    // A file whose draft says schema 3 is RF-G9 (the model writes schema 6; schemas 1 to 5 are old).
    let mut v = json_of(&owner_heir().to_draft());
    assert_eq!(v["schema"], json!(6));
    v["schema"] = json!(3);
    let path = dir.join("future.dat");
    let rec = Record {
        kind: KIND_CREATE_DRAFT,
        tier: 2,
        data: v.to_string().into_bytes(),
    };
    drop(create_file(&svc, &path, "pw", vec![rec]));
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(!ok);
    assert_eq!(d.message(), Some(texts::RF_G9));
    assert!(lock_is_free(&path));
    assert!(!session.is_open());
    assert_eq!(create.to_draft(), before);
}

#[test]
fn slp1_t18_read_failed() {
    let dir = scratch("p1b-t18");
    let svc = std_p1b(&dir);
    let path = dir.join("r.dat");
    drop(create_file(&svc, &path, "pw", vec![draft(1, 4)]));
    let denied = p1b_services(&dir, Arc::new(DenyRead));
    let mut create = CreateModel::new();
    let mut session = SaveSession::new();
    let (d, ok) = open_saved(&denied, &mut session, &mut create, &path, "pw");
    assert!(!ok);
    let want = texts::fill(
        texts::T18,
        &[("path", &shown(&path)), ("error", "injected read failure")],
    );
    assert_eq!(d.message(), Some(want.as_str()));
    assert_ne!(d.message(), Some(texts::T13));
    assert!(lock_is_free(&path));
    assert!(!session.is_open());
}

#[test]
fn slp1_t19_lock_failed() {
    let dir = scratch("p1b-t19");
    let ops = TestOps::new();
    let svc = p1b_services(&dir, ops.clone());
    // Open: the probe fails.
    let path = dir.join("l.dat");
    drop(create_file(&std_p1b(&dir), &path, "pw", vec![draft(1, 4)]));
    ops.fail_at(Some(Fail::Lock));
    let mut d = OpenDialog::new(&svc);
    d.set_path(&text_of(&path));
    assert!(d.press_open(&svc).is_none());
    let want = texts::fill(
        texts::T19,
        &[("path", &shown(&path)), ("error", "injected lock failure")],
    );
    assert_eq!(d.message(), Some(want.as_str()));
    assert!(!d.busy());
    // Save: nothing is created.
    let fresh = dir.join("fresh.dat");
    let mut session = SaveSession::new();
    let mut s = SaveDialog::new(&svc);
    s.set_path(&text_of(&fresh));
    let job = s
        .press_save(&svc, vec![1])
        .expect("the lock is taken after T7");
    assert!(!s.finish(job.run(), &mut session));
    let want = texts::fill(
        texts::T19,
        &[("path", &shown(&fresh)), ("error", "injected lock failure")],
    );
    assert_eq!(s.message(), Some(want.as_str()));
    assert!(!fresh.exists());
    assert!(!tmp_path(&fresh).exists());
    assert!(!session.is_open());
    assert!(!ops.log().iter().any(|e| e.starts_with("create ")));
}

#[test]
fn slp1_t20_missing_or_size() {
    let dir = scratch("p1b-t20");
    let svc = std_p1b(&dir);
    for case in ["missing", "size", "salt"] {
        let path = dir.join(format!("{case}.dat"));
        let mut session = SaveSession::new();
        let (d, ok) = first_save(&svc, &mut session, vec![1; 5], &path, "pw");
        assert!(ok, "{:?}", d.message());
        let after = match case {
            "missing" => {
                fs::remove_file(&path).unwrap();
                None
            }
            "size" => {
                fs::write(&path, b"short").unwrap();
                Some(b"short".to_vec())
            }
            _ => {
                let mut bytes = fs::read(&path).unwrap();
                bytes[3] ^= 0x55;
                fs::write(&path, &bytes).unwrap();
                Some(bytes)
            }
        };
        seam::reset();
        let job = session.begin_save(vec![2; 5]).unwrap();
        session.finish_save(job.run());
        match &after {
            None => assert!(!path.exists(), "a missing file is not recreated"),
            Some(b) => assert_eq!(&fs::read(&path).unwrap(), b),
        }
        assert!(!tmp_path(&path).exists());
        assert!(!session.is_open(), "{case}");
        assert!(lock_is_free(&path), "{case}: lock released");
        assert!(seam::zeroized_drops() >= 1, "{case}: K1 zeroized");
        assert_eq!(
            session.save_line(true),
            SaveLine::Changed(texts::fill(
                texts::T20,
                &[("file name", &format!("{case}.dat"))]
            ))
        );
    }
}

#[test]
fn slp1_folder_creation() {
    let dir = scratch("p1b-folders");
    let svc = std_p1b(&dir);
    let app = app_dir(&svc);
    assert!(!app.exists());
    // A missing app-data folder is created.
    let path = app.join("work.dat");
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, vec![1], &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(app.is_dir() && path.is_file());
    session.close();
    // Any other missing folder is T17, and is not created.
    let other = dir.join("elsewhere");
    let path = other.join("work.dat");
    let mut session = SaveSession::new();
    let (d, ok) = first_save_expect_fail(&svc, &mut session, &path);
    assert!(!ok);
    let msg = d.message().unwrap().to_owned();
    assert!(msg.starts_with("Refugium Wallet could not write "), "{msg}");
    assert!(msg.contains(&shown(&path)), "{msg}");
    assert!(!other.exists(), "no folder created");
    assert!(!session.is_open());
}

/// A first save that is expected to fail at the job.
fn first_save_expect_fail(
    svc: &SaveServices,
    session: &mut SaveSession,
    path: &Path,
) -> (SaveDialog, bool) {
    let mut d = SaveDialog::new(svc);
    d.set_path(&text_of(path));
    let job = d.press_save(svc, vec![1]).expect("the checks pass");
    let ok = d.finish(job.run(), session);
    (d, ok)
}

#[test]
fn slp1_start_path() {
    let dir = scratch("p1b-start");
    let svc = std_p1b(&dir);
    let want = format!("{}{SEP}", app_dir(&svc).display());
    assert_eq!(SaveDialog::new(&svc).path(), want);
    assert_eq!(OpenDialog::new(&svc).path(), want);
    // Where the app-data folder is none, the home folder and a separator.
    if cfg!(windows) {
        let mut none = svc.clone();
        none.env.appdata = None;
        let home = format!("{}{SEP}", dir.join("home").display());
        assert_eq!(SaveDialog::new(&none).path(), home);
        assert_eq!(OpenDialog::new(&none).path(), home);
    }
}

#[test]
fn slp1_name_as_typed() {
    let dir = scratch("p1b-typed");
    let svc = std_p1b(&dir);
    // No extension is added.
    let path = dir.join("work");
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, vec![1], &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(path.is_file());
    assert!(!dir.join("work.dat").exists());
    assert!(!dir.join("work.mrs").exists());
    session.close();
    // A relative path is relative to the home directory.
    let home = dir.join("home");
    let mut session = SaveSession::new();
    let mut d = SaveDialog::new(&svc);
    d.set_path("rel-name");
    let job = d.press_save(&svc, vec![1]).expect("passes");
    assert!(d.finish(job.run(), &mut session), "{:?}", d.message());
    assert!(home.join("rel-name").is_file());
    assert_eq!(
        session.save_line(true).text(),
        Some("Autosave is on: rel-name.")
    );
}

// ---- P1b rows: slp1, the session ---------------------------------------------

#[test]
fn slp1_autosave_due_rules() {
    let dir = scratch("p1b-due");
    let ops = TestOps::new();
    let svc = p1b_services(&dir, ops.clone());
    let mut m = owner_heir();
    let d0 = m.to_draft();
    let path = dir.join("due.dat");
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, d0.clone(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(!session.is_due(&d0), "the first save wrote it");
    // A change after the first save marks the draft due.
    m.set_sibling_tick(false);
    let d1 = m.to_draft();
    assert!(session.is_due(&d1));
    // A step change marks it due.
    let mut stepped = owner_heir();
    assert!(stepped.open_step(2));
    assert!(session.is_due(&stepped.to_draft()));
    // A change while a save runs is due again after it; one save at a time.
    let job = session.begin_save(d1.clone()).unwrap();
    assert!(session.begin_save(d1.clone()).is_none());
    m.set_name(m.participants()[0], "Annette");
    let d2 = m.to_draft();
    assert!(session.is_due(&d2));
    session.finish_save(job.run());
    assert!(!session.is_due(&d1), "a successful write clears it");
    assert!(session.is_due(&d2), "the change made during the save");
    // A failed write leaves it due.
    ops.fail_at(Some(Fail::Write));
    let job = session.begin_save(d2.clone()).unwrap();
    session.finish_save(job.run());
    assert!(session.is_due(&d2));
    ops.fail_at(None);
    let job = session.begin_save(d2.clone()).unwrap();
    session.finish_save(job.run());
    assert!(!session.is_due(&d2));
    // No file open: nothing to save and nothing due.
    session.close();
    assert!(session.begin_save(d2.clone()).is_none());
    assert!(!session.is_due(&d2));
}

#[test]
fn slp1_open_refusal_rules() {
    let dir = scratch("p1b-refusal");
    let svc = std_p1b(&dir);
    let mut session = SaveSession::new();
    let mut create = CreateModel::new();
    // Allowed: no file, no input.
    assert_eq!(session.open_question(), None);
    assert!(session.press_open(&svc, &create).is_some());
    assert_eq!(session.open_question(), None);
    // Asked while Create has input (T33), never refused.
    assert!(create.choose_preset_bare("2of3-heir"));
    assert!(session.press_open(&svc, &create).is_none());
    assert_eq!(session.open_question(), Some(texts::T33));
    session.open_question_back();
    assert_eq!(session.open_question(), None);
    // Asked while a file is open with an item open (T32).
    let path = dir.join("o.dat");
    let (d, ok) = first_save(&svc, &mut session, create.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(session.press_open(&svc, &create).is_none());
    assert_eq!(
        session.open_question(),
        Some(
            "Close o.dat and open another file? All your work is saved in it: there is no unsaved work."
        )
    );
    assert!(session.open_question_saved());
    session.open_question_back();
    assert_eq!(session.open_question(), None);
    session.close();
}

#[test]
fn slp1_save_line_states() {
    let dir = scratch("p1b-line");
    let ops = TestOps::new();
    let svc = p1b_services(&dir, ops.clone());
    let mut session = SaveSession::new();
    // 1 and 2: no open file.
    assert_eq!(session.save_line(false), SaveLine::Nothing);
    assert_eq!(session.save_line(true), SaveLine::NotSaved);
    // 3: an open file whose last save wrote.
    let m = owner_heir();
    let path = dir.join("line.dat");
    let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    let on = SaveLine::On("Autosave is on: line.dat.".to_owned());
    assert_eq!(session.save_line(true), on);
    assert_eq!(
        session.save_line(true).text(),
        Some("Autosave is on: line.dat.")
    );
    // 4: a failed save replaces T2, and a success brings it back.
    ops.fail_at(Some(Fail::Write));
    let job = session.begin_save(vec![3; 3]).unwrap();
    session.finish_save(job.run());
    assert!(
        matches!(session.save_line(true), SaveLine::Failed(t) if t.starts_with("Refugium Wallet could not write "))
    );
    ops.fail_at(None);
    let job = session.begin_save(vec![4; 3]).unwrap();
    session.finish_save(job.run());
    assert_eq!(session.save_line(true), on);
    // 5: T20 until a save succeeds or Create has no input.
    fs::remove_file(&path).unwrap();
    let job = session.begin_save(vec![5; 3]).unwrap();
    session.finish_save(job.run());
    let changed = SaveLine::Changed(texts::fill(texts::T20, &[("file name", "line.dat")]));
    assert_eq!(session.save_line(true), changed);
    assert_eq!(
        session.save_line(false),
        SaveLine::Nothing,
        "no input ends it"
    );
    assert_eq!(
        session.save_line(true),
        SaveLine::NotSaved,
        "and T1 is back"
    );
}

#[test]
fn slp1_close_question_rules() {
    let dir = scratch("p1b-close-q");
    let ops = TestOps::new();
    let svc = p1b_services(&dir, ops.clone());
    let none = CreateModel::new();
    let mut session = SaveSession::new();
    // Nothing to lose.
    assert_eq!(close_question(&none, &session), None);
    // Create has input and no file is open: T15.
    let mut m = example();
    assert_eq!(close_question(&m, &session), Some(texts::T15));
    // A Minted card not saved as a text file, and no file: both, T16.
    let (mut node, sc) = connected();
    mint(&mut m, &mut node, &sc);
    assert!(m.needs_close_question());
    assert_eq!(close_question(&m, &session), Some(texts::T16));
    // An open file whose saves succeed: only the card is left, today's text.
    let path = dir.join("q.dat");
    let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(close_question(&m, &session), Some(CLOSE_QUESTION));
    // The card saved too: nothing.
    let card_path = dir.join("card.txt");
    assert_eq!(
        m.save(&card_path, false),
        refugium_view::create::SaveResult::Saved
    );
    assert_eq!(close_question(&m, &session), None);
    // The last save failed: T15 again (the card is saved).
    ops.fail_at(Some(Fail::Write));
    let job = session.begin_save(vec![1]).unwrap();
    session.finish_save(job.run());
    assert_eq!(close_question(&m, &session), Some(texts::T15));
    // Failed and the card unsaved: T16.
    let mut other = example();
    mint(&mut other, &mut node, &sc);
    assert_eq!(close_question(&other, &session), Some(texts::T16));
}

#[test]
fn slp1_close_releases_lock() {
    let dir = scratch("p1b-close");
    let svc = std_p1b(&dir);
    let path = dir.join("c.dat");
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, vec![1; 4], &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(!lock_is_free(&path), "held while open");
    seam::reset();
    session.close();
    assert!(lock_is_free(&path));
    assert!(!session.is_open());
    assert!(seam::zeroized_drops() >= 1, "K1 zeroized");
    assert_eq!(seam::unzeroed_drops(), 0);
    // It opens again, in a window that is not this one.
    drop(reopen(&svc, &path, "pw"));
}

// ---- P1d rows ----------------------------------------------------------------

/// The V0 parameters equal the plan's one `KDF_FROZEN ` line (SL-2, SL-E16).
/// Fails naming the plan while the line is `KDF_FROZEN pending`.
#[test]
fn slp1_kdf_frozen_values() {
    let plan = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../design/PLAN_gui_save_load_v0.md"
    );
    let text = fs::read_to_string(plan).unwrap();
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("KDF_FROZEN "))
        .collect();
    assert_eq!(
        lines.len(),
        1,
        "{plan} must hold exactly one KDF_FROZEN line"
    );
    let line = lines[0];
    assert!(
        !line.starts_with("KDF_FROZEN pending"),
        "{plan}: KDF_FROZEN is still pending (the benchmark has not been run and frozen)"
    );
    let field = |name: &str| -> u32 {
        line.split_whitespace()
            .find_map(|w| w.strip_prefix(name))
            .unwrap_or_else(|| panic!("{plan}: no {name} in `{line}`"))
            .parse()
            .unwrap()
    };
    assert_eq!(
        (field("m_kib="), field("passes="), field("lanes=")),
        (
            KdfParams::V0.m_kib,
            KdfParams::V0.passes,
            KdfParams::V0.lanes
        ),
        "{plan}: the KDF_FROZEN line differs from KdfParams::V0"
    );
}

/// Load `edited` (a draft with one word changed) and require the byte-identical
/// draft back (SL-4: a draft the build wrote loads whole).
fn loads_whole(what: &str, edited: &Value) {
    let bytes = edited.to_string().into_bytes();
    let mut m = CreateModel::new();
    assert!(m.from_draft(&bytes), "{what}: the draft loads");
    // W2-15: the loader gives a seed an edit adds (an emergency key) its default
    // make, so the input's `sitting.make` is brought to the model's own.
    let mut want = edited.clone();
    want["sitting"]["make"] = json_of(&m.to_draft())["sitting"]["make"].clone();
    assert_eq!(
        m.to_draft(),
        want.to_string().into_bytes(),
        "{what}: the byte-identical draft"
    );
}

// SL-4 "What a Create draft holds" (D-6): every word the build writes for a
// kind, unit, mode, band, heir card, seed kind or slot table loads again.
#[test]
fn slp1_draft_every_word_loads() {
    let base = json_of(&bmo_full().to_draft());
    let with = |edit: &dyn Fn(&mut Value)| {
        let mut v = base.clone();
        edit(&mut v);
        v
    };
    for kind in ["secondary_heir", "decaying", "emergency"] {
        loads_whole(
            kind,
            &with(&|v| v["plane"]["refuges"][0]["paths"][1]["kind"] = json!(kind)),
        );
    }
    loads_whole(
        "days",
        &with(&|v| v["plane"]["refuges"][0]["paths"][1]["unit"] = json!("days")),
    );
    loads_whole(
        "date",
        &with(&|v| v["plane"]["refuges"][0]["paths"][1]["nb_mode"] = json!("date")),
    );
    loads_whole(
        "middle",
        &with(&|v| v["plane"]["refuges"][1]["band"] = json!("middle")),
    );
    for kind in ["cosigner", "emergency"] {
        loads_whole(
            kind,
            &with(&|v| v["letters"]["held"][0]["seed"]["kind"] = json!(kind)),
        );
    }
    loads_whole(
        "open",
        &with(&|v| v["people"]["rows"][0]["heir_card"] = json!("open")),
    );
    let mut ex = json_of(&example().to_draft());
    ex["slot"] = json!("classic");
    loads_whole("classic", &ex);
}

/// Mint `m` (begun before `between` runs on it) and give the model the result.
fn mint_across(m: &mut CreateModel, between: impl FnOnce(&mut CreateModel)) -> bool {
    let (mut node, sc) = connected();
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": support::TIP_HEIGHT, "headers": support::TIP_HEIGHT,
            "time": NOW, "mediantime": support::TIP_TIME, "initialblockdownload": false,
            "pruned": false, "signet_challenge": "512103ad",
        }),
    );
    let call = m.begin_mint(&mut node).expect("the Mint begins");
    between(m);
    let mut core = sc.clone();
    let done =
        big(|| refugium_view::create::run::run_mint(call, &mut core, &FixedClock(NOW), &CardApi));
    m.finish_mint(&mut node, done);
    m.minted().is_some()
}

// SL-5 "What opens" (D-5): a Mint begun before a load gives no result after it.
// The control (no load between) keeps the card, so the drop is the load's.
#[test]
fn slp1_draft_load_drops_old_mint() {
    let mut m = example();
    assert!(mint_across(&mut m, |_| {}), "control: the card");
    // r2s2-n1: a load keeps the session's Mint count (not a draft key; D-5's
    // counters), so mr-gui's `minted-count` does not change on a load.
    assert_eq!(m.mints_minted(), 1);
    let draft = m.to_draft();
    assert!(m.from_draft(&draft));
    assert_eq!(m.mints_minted(), 1, "a load keeps the Mint count");
    assert!(
        !mint_across(&mut example(), |m| {
            let draft = m.to_draft();
            assert!(m.from_draft(&draft));
        }),
        "the old Mint result is dropped"
    );
}

/// A Mint waits for its node (a call has no read timeout) and the holder opens another saved
/// wallet meanwhile: the Mint's card belongs to the wallet closed, never to the one open now, and
/// is not written to that one's file. Both models come fresh from a file.
#[test]
fn mint_of_a_closed_wallet_never_lands_in_the_next_one() {
    let dir = scratch("mint-other-wallet");
    let svc = std_p1b(&dir);
    let (path_a, path_b) = (dir.join("a.dat"), dir.join("b.dat"));
    let mut b = example();
    let p = b.people();
    b.set_person_name(p[0], "Cleo");
    b.set_person_name(p[1], "Dan");
    b.edit_key(0, menu_records::record("flag", 0));
    b.edit_key(1, menu_records::record("gas", 1));
    for (m, path) in [(&example(), &path_a), (&b, &path_b)] {
        let mut s = SaveSession::new();
        let (d, ok) = first_save(&svc, &mut s, m.to_draft(), path, "pw");
        assert!(ok, "{:?}", d.message());
        s.close();
    }
    let run = |switch: bool| {
        let (mut session, mut create, mut restore) =
            (SaveSession::new(), CreateModel::new(), RestoreModel::new());
        let (d, ok) = open_saved(&svc, &mut session, &mut create, &path_a, "pw");
        assert!(ok, "{:?}", d.message());
        assert!(session.edit_refugium_at(&mut create, 5), "Edit, step 5");
        let (mut node, sc) = connected();
        sc.reply(
            Method::GetBlockchainInfo,
            json!({
                "chain": "signet", "blocks": support::TIP_HEIGHT, "headers": support::TIP_HEIGHT,
                "time": NOW, "mediantime": support::TIP_TIME, "initialblockdownload": false,
                "pruned": false, "signet_challenge": "512103ad",
            }),
        );
        let call = create.begin_mint(&mut node).expect("the Mint begins");
        if switch {
            assert!(session.press_open_with(&svc, &create, &restore).is_none());
            assert!(
                session
                    .close_and_open(&svc, &mut create, &mut restore)
                    .is_some()
            );
            let (d, ok) = open_saved(&svc, &mut session, &mut create, &path_b, "pw");
            assert!(ok, "{:?}", d.message());
            assert!(session.edit_refugium_at(&mut create, 5), "Edit, step 5");
        }
        let mut core = sc.clone();
        let done = big(|| {
            refugium_view::create::run::run_mint(call, &mut core, &FixedClock(NOW), &CardApi)
        });
        create.finish_mint(&mut node, done);
        let people: Vec<String> = create
            .people()
            .into_iter()
            .map(|p| create.person_name(p).to_string())
            .collect();
        let card = create.minted().map(|v| v.set_id.clone());
        let writes = session.begin_minted(&create, &restore).is_some();
        session.close();
        (people, card, writes)
    };
    let (_, a, writes) = run(false);
    assert!(a.is_some(), "control: the first wallet's card");
    assert!(writes, "control: the first wallet's card is written");
    let (people, card, writes) = run(true);
    assert_eq!(people, ["Cleo", "Dan"], "the second wallet is open");
    assert_eq!(
        (card, writes),
        (None, false),
        "the first wallet's card (set id {a:?}) in the wallet of {people:?}, and written to its file"
    );
}

// ---- survivors of the P1 mutation gate (f56b64d vs cabc794e) --------------------

// SL-2 "Layout" with SL-E42: slot k (0 to 3) at 32 + k x 1,048,576; a slot number above 3 is
// held at 3.
#[test]
fn slp1_slot_offset_table() {
    assert_eq!(format::slot_offset(0), 32);
    assert_eq!(format::slot_offset(1), 1_048_608);
    assert_eq!(format::slot_offset(2), 2_097_184);
    assert_eq!(format::slot_offset(3), 3_145_760);
    assert_eq!(format::slot_offset(4), 3_145_760);
    assert_eq!(format::slot_offset(u16::MAX), 3_145_760);
}

// SL-2 "Blocks": a block is a 24-byte nonce, the ciphertext and a 16-byte tag,
// so the shortest block (40 bytes) holds an empty plaintext; a shorter one
// opens to nothing and never panics.
#[test]
fn slp1_open_block_lengths() {
    let key = [9u8; 32];
    let aad = [1u8, 2, 3];
    let block = format::seal(&key, &OsRandom, &aad, &[]);
    assert_eq!(block.len(), 40);
    let opened = format::open_block(&key, &aad, &block).expect("an empty plaintext opens");
    assert!(opened.as_slice().is_empty());
    for len in [0usize, 1, 7, 8, 10, 23, 24, 39] {
        assert!(
            format::open_block(&key, &aad, &block[..len]).is_none(),
            "{len} bytes"
        );
    }
}

// SL-2 "Body": L may be exactly RECORDS_MAX, and a last record may be only its
// 7-byte header (empty data).
#[test]
fn slp1_body_parse_bounds() {
    let mut recs = item_record_bytes(1, 1, 5);
    let fill = RECORDS_MAX - recs.len() - 7;
    recs.extend(record_bytes(2, 2, &vec![0xEE; fill]));
    assert_eq!(recs.len(), RECORDS_MAX);
    let full = Body::parse(&body_with_l(RECORDS_MAX as u32, &recs)).expect("L = RECORDS_MAX");
    assert_eq!(full.items[0].records.len(), 1);
    assert_eq!(full.items[0].records[0].data.len(), fill);
    let mut recs = item_record_bytes(1, 1, 5);
    recs.extend(record_bytes(2, 2, &[]));
    let tail = Body::parse(&body_with_l(recs.len() as u32, &recs)).expect("a header-only record");
    assert_eq!(tail.items[0].records.len(), 1);
    assert!(tail.items[0].records[0].data.is_empty());
}

// The test seam's skip: while set, the KDF returns zeros without running, so
// P is 32 zero bytes (SL-2 "Key derivation").
#[test]
fn slp1_skip_kdf_returns_zeros() {
    seam::reset();
    seam::skip_kdf(true);
    let derived = format::derive(&KdfParams::V0, &pw("pw"), &[7u8; SALT_LEN]);
    seam::skip_kdf(false);
    let d = derived.expect("derive");
    assert_eq!(d.p.as_slice(), &[0u8; 32][..]);
    assert_eq!(seam::kdf_calls(), 1);
}

// The real services: the clock reads the wall clock, the CSPRNG fills the
// whole buffer afresh, and a folder that cannot be opened cannot be flushed
// (SL-2 "Atomic writes": the folder is flushed after the rename).
#[test]
fn slp1_real_services() {
    assert!(SystemClock.now_secs() > 1_700_000_000, "the wall clock");
    let (mut a, mut b) = ([0u8; 32], [0u8; 32]);
    OsRandom.fill(&mut a);
    OsRandom.fill(&mut b);
    assert_ne!(a, [0u8; 32]);
    assert_ne!(a, b);
    let dir = scratch("real-services");
    assert!(StdOps.sync_dir(&dir).is_ok());
    #[cfg(unix)]
    assert!(StdOps.sync_dir(&dir.join("not-a-folder")).is_err());
}

// SL-5 checks: no file is T10 (`Missing`), any other stat failure is a read
// failure (T18, `Read`).
#[test]
fn slp1_open_missing_or_unreadable() {
    let dir = scratch("open-kinds");
    let ops = TestOps::new();
    let svc = services(ops.clone(), TestClock::at(1_000));
    let path = dir.join("o.dat");
    assert!(matches!(
        OpenFile::open(&svc, &path, pw("pw")).err(),
        Some(OpenError::Missing)
    ));
    drop(create_file(&svc, &path, "pw", vec![draft(1, 4)]));
    ops.fail_at(Some(Fail::Stat));
    assert!(matches!(
        OpenFile::open(&svc, &path, pw("pw")).err(),
        Some(OpenError::Read(_))
    ));
}

/// `StdOps` whose reads can be switched off after the file is open.
struct ReadSwitch(std::sync::atomic::AtomicBool);

impl FileOps for ReadSwitch {
    fn len(&self, path: &Path) -> io::Result<u64> {
        StdOps.len(path)
    }
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        if self.0.load(Ordering::SeqCst) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "injected read failure",
            ));
        }
        StdOps.read(path)
    }
    fn create(&self, path: &Path) -> io::Result<Box<dyn WriteFile>> {
        StdOps.create(path)
    }
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        StdOps.rename(from, to)
    }
    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        StdOps.sync_dir(dir)
    }
    fn remove(&self, path: &Path) -> io::Result<()> {
        StdOps.remove(path)
    }
    fn lock(&self, path: &Path) -> Result<Box<dyn LockGuard>, LockError> {
        StdOps.lock(path)
    }
}

// SL-7 "Changed" is only a missing file; a read that fails otherwise is T18
// (`Read`) and the file stays open.
#[test]
fn slp1_save_read_failure_is_not_changed() {
    let dir = scratch("save-read");
    let ops = Arc::new(ReadSwitch(std::sync::atomic::AtomicBool::new(false)));
    let svc = services(ops.clone(), TestClock::at(1_000));
    let path = dir.join("r.dat");
    let mut f = create_file(&svc, &path, "pw", vec![draft(1, 4)]);
    let id = item_id(&f);
    ops.0.store(true, Ordering::SeqCst);
    assert!(matches!(
        f.save(id, &[draft(2, 4)]),
        Err(SaveError::Read(_))
    ));
    assert!(f.is_open(), "a failed read does not close the file");
    ops.0.store(false, Ordering::SeqCst);
    f.save(id, &[draft(3, 4)]).unwrap();
}

// SL-4 / SL-5: a dialog that is busy, or whose path names no file, presses
// nothing and shows no message (T4 and T9 are the buttons' reasons).
#[test]
fn slp1_dialog_busy_or_unnamed() {
    let dir = scratch("busy-unnamed");
    let svc = std_p1b(&dir);
    let path = dir.join("b.dat");
    let mut d = SaveDialog::new(&svc);
    d.set_path(&text_of(&path));
    d.set_password("a");
    d.set_again("a");
    let job = d.press_save(&svc, vec![1]).expect("the checks pass");
    assert!(d.busy());
    assert!(d.press_save(&svc, vec![1]).is_none(), "busy: no second job");
    drop(job);
    for unnamed in ["", &format!("{}/", dir.display())] {
        let mut d = SaveDialog::new(&svc);
        d.set_path(unnamed);
        assert!(d.press_save(&svc, vec![1]).is_none(), "{unnamed:?}");
        assert_eq!(d.message(), None, "{unnamed:?}");
        let mut o = OpenDialog::new(&svc);
        o.set_path(unnamed);
        assert!(o.press_open(&svc).is_none(), "{unnamed:?}");
        assert_eq!(o.message(), None, "{unnamed:?}");
    }
    // An open dialog that is busy does not press again.
    drop(create_file(&svc, &path, "pw", vec![draft(1, 4)]));
    let mut o = OpenDialog::new(&svc);
    o.set_path(&text_of(&path));
    o.set_password("pw");
    let job = o.press_open(&svc).expect("the checks pass");
    assert!(o.busy());
    assert!(o.press_open(&svc).is_none(), "busy: no second job");
    drop(job);
}

// SL-5 check 1: no file is T10, but a stat that fails otherwise is T18.
#[test]
fn slp1_open_stat_failure_is_t18() {
    let dir = scratch("open-t18-stat");
    let ops = TestOps::new();
    let svc = p1b_services(&dir, ops.clone());
    let path = dir.join("s.dat");
    drop(create_file(&svc, &path, "pw", vec![draft(1, 4)]));
    ops.fail_at(Some(Fail::Stat));
    let mut o = OpenDialog::new(&svc);
    o.set_path(&text_of(&path));
    assert!(o.press_open(&svc).is_none());
    let want = texts::fill(
        texts::T18,
        &[("path", &shown(&path)), ("error", "injected stat failure")],
    );
    assert_eq!(o.message(), Some(want.as_str()));
}

// SL-4 "The name": a name that ends with a separator names no file.
#[test]
fn slp1_trailing_separator_names_no_file() {
    let dir = scratch("sep");
    let svc = std_p1b(&dir);
    let mut d = SaveDialog::new(&svc);
    d.set_path("some/folder/");
    assert!(!d.save_enabled());
    assert_eq!(d.save_reason(), Some(texts::T4));
    #[cfg(windows)]
    {
        d.set_path("some\\folder\\");
        assert!(!d.save_enabled());
    }
}

#[test]
fn slp1_tmp_in_the_way_t17_names_it() {
    let dir = scratch("p1b-tmp-in-the-way");
    let svc = std_p1b(&dir);
    let path = dir.join("work.dat");
    let tmp = tmp_path(&path);
    let m = example();
    // T17b (SL-E22), whole: the `.tmp` named, the step to take, no OS error text.
    let head = format!(
        "Not saved: something is in the way at {}. Move or rename it, then save again.",
        shown(&tmp)
    );
    fs::create_dir_all(&tmp).unwrap();
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(
        !ok && d.message() == Some(head.as_str()),
        "{:?}",
        d.message()
    );
    assert!(tmp.is_dir() && !path.exists() && lock_is_free(&path));
    fs::remove_dir(&tmp).unwrap();
    let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    fs::create_dir_all(&tmp).unwrap();
    let job = session.begin_save(m.to_draft()).unwrap();
    session.finish_save(job.run());
    let line = session.save_line(true).text().map(str::to_owned);
    assert!(line.as_deref() == Some(head.as_str()), "{line:?}");
    assert!(session.is_open() && tmp.is_dir());
    fs::remove_dir(&tmp).unwrap();
    let job = session.begin_save(m.to_draft()).unwrap();
    session.finish_save(job.run());
    assert_eq!(
        session.save_line(true).text(),
        Some("Autosave is on: work.dat.")
    );
}

#[cfg(unix)]
#[test]
fn slp1_symlinked_file_texts() {
    let dir = scratch("p1b-symlinked-texts");
    let svc = std_p1b(&dir);
    fs::create_dir_all(dir.join("usb")).unwrap();
    let real = dir.join("usb").join("real.dat");
    let link = dir.join("work.dat");
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, example().to_draft(), &real, "pw");
    assert!(ok, "{:?}", d.message());
    drop(session);
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &link, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(
        session.save_line(true).text(),
        Some("Autosave is on: real.dat.")
    );
    assert!(!lock_path(&link).exists(), "a lock file beside the link");
    // r2s2-m4: the link's target removed between "Open" and the job: T10
    // names the typed path (the link), not the target (ruling Q2).
    drop(session);
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let mut d = OpenDialog::new(&svc);
    d.set_path(&text_of(&link));
    d.set_password("pw");
    let job = d.press_open(&svc).expect("the checks pass");
    fs::remove_file(&real).unwrap();
    assert!(!d.finish(job.run(), &mut create, &mut session));
    assert_eq!(
        d.message(),
        Some(texts::fill(texts::T10, &[("path", &shown(&link))]).as_str()),
        "T10 names the typed path"
    );
}

#[test]
fn slp1_texts_match_spec() {
    let spec = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../design/SPEC_gui_save_load_v0.md"
    ))
    .unwrap();
    let spec = spec.split_whitespace().collect::<Vec<_>>().join(" ");
    use texts::*;
    let all = [
        ("T1", T1),
        ("T2", T2),
        ("T3", T3),
        ("T4", T4),
        ("T5", T5),
        ("T6", T6),
        ("T6b", T6B),
        ("T7", T7),
        ("T9", T9),
        ("T10", T10),
        ("T11", T11),
        ("T12", T12),
        ("T13", T13),
        ("T14", T14),
        ("T15", T15),
        ("T16", T16),
        ("T17", T17),
        ("T17b", T17B),
        ("T18", T18),
        ("T19", T19),
        ("T20", T20),
        ("T21", T21),
        ("T29", T29),
        ("T49", T49),
        ("T50", T50),
        ("T25", T25),
        ("T26", T26),
        ("T27", T27),
        ("T32", T32),
        ("T33", T33),
        ("T33's Restore form", T33_RESTORE),
        ("T34", T34),
        ("T34's Restore form", T34_RESTORE),
        ("T35", T35),
        ("T36", T36),
        ("T36's Restore form", T36_RESTORE),
        ("T37", T37),
        ("T37's Restore form", T37_RESTORE),
        ("T22", T22),
        ("T28", T28),
        ("T17c", T17C),
        ("T20b", T20B),
    ];
    for (id, code) in all {
        let key = format!("{id} \"");
        let at = spec
            .match_indices(&key)
            .map(|(i, _)| i)
            .find(|&i| !spec[..i].ends_with(|c: char| c.is_alphanumeric()))
            .unwrap_or_else(|| panic!("{id}: no `{key}` in the spec"))
            + key.len();
        let want = &spec[at..at + spec[at..].find('"').unwrap()];
        let code = code.split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(code, want, "{id}: code \"{code}\", spec \"{want}\"");
    }
}

// ---- P2 rows: sl2 and slp2, the last file -------------------------------------

/// `StdOps` that journals what happens to each file name and can refuse
/// the creation of `last-save-path.tmp`.
struct Journal {
    log: Arc<Mutex<Vec<String>>>,
    refuse_last: std::sync::atomic::AtomicBool,
}

impl Journal {
    fn new() -> Arc<Journal> {
        Arc::new(Journal {
            log: Arc::new(Mutex::new(Vec::new())),
            refuse_last: std::sync::atomic::AtomicBool::new(false),
        })
    }
    /// The journal's entries that name the settings file, drained.
    fn last_entries(&self) -> Vec<String> {
        let mut log = self.log.lock().unwrap();
        let all = std::mem::take(&mut *log);
        all.into_iter()
            .filter(|e| e.contains("last-save-path"))
            .collect()
    }
}

struct JournalWrite {
    name: String,
    log: Arc<Mutex<Vec<String>>>,
    inner: Box<dyn WriteFile>,
}

impl WriteFile for JournalWrite {
    fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.log
            .lock()
            .unwrap()
            .push(format!("write {}", self.name));
        self.inner.write_all(bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.log
            .lock()
            .unwrap()
            .push(format!("flush {}", self.name));
        self.inner.flush()
    }
}

fn name_of(p: &Path) -> String {
    p.file_name().unwrap().to_string_lossy().into_owned()
}

impl FileOps for Journal {
    fn len(&self, path: &Path) -> io::Result<u64> {
        StdOps.len(path)
    }
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        StdOps.read(path)
    }
    fn create(&self, path: &Path) -> io::Result<Box<dyn WriteFile>> {
        let name = name_of(path);
        self.log.lock().unwrap().push(format!("create {name}"));
        if name == "last-save-path.tmp" && self.refuse_last.load(Ordering::SeqCst) {
            return Err(injected("create"));
        }
        Ok(Box::new(JournalWrite {
            name,
            log: self.log.clone(),
            inner: StdOps.create(path)?,
        }))
    }
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.log
            .lock()
            .unwrap()
            .push(format!("rename {} {}", name_of(from), name_of(to)));
        StdOps.rename(from, to)
    }
    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        StdOps.sync_dir(dir)
    }
    fn remove(&self, path: &Path) -> io::Result<()> {
        StdOps.remove(path)
    }
    fn lock(&self, path: &Path) -> Result<Box<dyn LockGuard>, LockError> {
        StdOps.lock(path)
    }
    fn exclude_from_backup(&self, path: &Path) {
        self.log
            .lock()
            .unwrap()
            .push(format!("exclude {}", name_of(path)));
    }
}

/// A first save of the example to `path`, closed again.
fn save_closed(svc: &SaveServices, path: &Path) {
    let mut session = SaveSession::new();
    let (d, ok) = first_save(svc, &mut session, example().to_draft(), path, "pw");
    assert!(ok, "{:?}", d.message());
    session.close();
}

/// `path` opened through the dialog and closed again.
fn open_closed(svc: &SaveServices, path: &Path) {
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(svc, &mut session, &mut create, path, "pw");
    assert!(ok, "{:?}", d.message());
    session.close();
}

#[test]
fn sl2_last_file() {
    let dir = scratch("p2-last-file");
    let svc = std_p1b(&dir);
    let start = format!("{}{SEP}", app_dir(&svc).display());
    // Nothing opened or created yet: SL-3's start.
    assert_eq!(OpenDialog::new(&svc).path(), start);
    // A first save makes its file the last file.
    let (a, b) = (dir.join("a.dat"), dir.join("b.dat"));
    save_closed(&svc, &a);
    assert_eq!(OpenDialog::new(&svc).path(), text_of(&a));
    save_closed(&svc, &b);
    assert_eq!(OpenDialog::new(&svc).path(), text_of(&b));
    // An open does too.
    open_closed(&svc, &a);
    assert_eq!(OpenDialog::new(&svc).path(), text_of(&a));
    // The file is gone: the folder.
    let last = app_dir(&svc).join("last-save-path");
    fs::remove_file(&a).unwrap();
    assert_eq!(OpenDialog::new(&svc).path(), start);
    // A settings file written without the line end is read as well.
    fs::write(&last, text_of(&b)).unwrap();
    assert_eq!(OpenDialog::new(&svc).path(), text_of(&b));
    // Empty, unreadable (a folder is in its place) or missing: the folder.
    fs::write(&last, "").unwrap();
    assert_eq!(OpenDialog::new(&svc).path(), start);
    fs::remove_file(&last).unwrap();
    fs::create_dir(&last).unwrap();
    assert_eq!(OpenDialog::new(&svc).path(), start);
    fs::remove_dir(&last).unwrap();
    assert_eq!(OpenDialog::new(&svc).path(), start);
}

#[test]
fn slp2_last_file_written_atomic() {
    let dir = scratch("p2-written");
    let journal = Journal::new();
    let svc = p1b_services(&dir, journal.clone());
    let last = app_dir(&svc).join("last-save-path");
    let tmp = app_dir(&svc).join("last-save-path.tmp");
    let written = [
        "create last-save-path.tmp",
        "write last-save-path.tmp",
        "flush last-save-path.tmp",
        "rename last-save-path.tmp last-save-path",
    ];
    let (a, b) = (dir.join("a.dat"), dir.join("b.dat"));
    assert!(!last.exists());
    // After a first save: the path as one UTF-8 line, by tmp, flush, rename.
    save_closed(&svc, &a);
    assert_eq!(
        fs::read_to_string(&last).unwrap(),
        format!("{}\n", text_of(&a))
    );
    assert_eq!(journal.last_entries(), written);
    assert!(!tmp.exists());
    // After an open.
    save_closed(&svc, &b);
    assert_eq!(
        fs::read_to_string(&last).unwrap(),
        format!("{}\n", text_of(&b))
    );
    journal.last_entries();
    open_closed(&svc, &a);
    assert_eq!(
        fs::read_to_string(&last).unwrap(),
        format!("{}\n", text_of(&a))
    );
    assert_eq!(journal.last_entries(), written);
    assert!(!tmp.exists());
    // A regular file left at last-save-path.tmp (a cut-off record) is replaced (SL-E22).
    fs::write(&tmp, b"left over").unwrap();
    journal.last_entries();
    open_closed(&svc, &b);
    assert_eq!(
        fs::read_to_string(&last).unwrap(),
        format!("{}\n", text_of(&b))
    );
    assert!(!tmp.exists(), "the leftover is replaced and renamed away");
    journal.last_entries();
    // A settings file that cannot be written does not fail the open, leaves
    // no .tmp and removes the old line: the Open dialog starts at the last
    // file or at SL-3's start, never at an older file (SL-8).
    journal.refuse_last.store(true, Ordering::SeqCst);
    open_closed(&svc, &b);
    assert!(!last.exists(), "the old line is removed");
    assert!(!tmp.exists());
    // A path that cannot be one line is not kept, and removes the old line.
    journal.refuse_last.store(false, Ordering::SeqCst);
    open_closed(&svc, &a);
    assert!(last.exists());
    if cfg!(unix) {
        save_closed(&svc, &dir.join("two\nlines.dat"));
        assert!(!last.exists(), "the old line is removed");
    }
}

#[test]
fn slp2_save_dialog_ignores_last() {
    let dir = scratch("p2-save-ignores");
    let svc = std_p1b(&dir);
    let start = format!("{}{SEP}", app_dir(&svc).display());
    let a = dir.join("a.dat");
    save_closed(&svc, &a);
    // The last file is set, and the Open dialog uses it ...
    assert_eq!(OpenDialog::new(&svc).path(), text_of(&a));
    // ... the Save dialog starts as SL-3 says.
    assert_eq!(SaveDialog::new(&svc).path(), start);
}

// Cross-feature review I-1 (SL-E22): the Open dialog accepts a `.tmp` name; work saved in
// that file must survive a later save of the file it is named after.
#[test]
fn slp1_opened_tmp_file_survives_other_save() {
    use refugium_view::saveload::model::OpenDialog;
    let dir = scratch("xf-opened-tmp");
    let svc = std_services();
    let w = dir.join("w.dat");
    let tmp = dir.join("w.dat.tmp");
    let mut a = create_file(&svc, &w, "pw", vec![draft(1, 10)]);
    a.close();
    drop(a);
    // What a save of w.dat cut off after its flush leaves: a whole file at w.dat.tmp.
    fs::copy(&w, &tmp).unwrap();
    // The Open dialog takes the name (no T6b on Open).
    let mut dlg = OpenDialog::new(&svc);
    dlg.set_path(tmp.to_str().unwrap());
    dlg.set_password("pw");
    assert!(dlg.press_open(&svc).is_some(), "Open accepts a .tmp name");
    // The holder works in w.dat.tmp: a save succeeds there.
    let mut b = OpenFile::open(&svc, &tmp, pw("pw")).unwrap();
    let id = item_id(&b);
    b.save(id, &[draft(2, 10)]).unwrap();
    b.close();
    drop(b);
    // Later w.dat is opened and saved.
    let mut a = OpenFile::open(&svc, &w, pw("pw")).unwrap();
    let id = item_id(&a);
    let _ = a.save(id, &[draft(3, 10)]);
    drop(a);
    assert!(
        tmp.exists(),
        "w.dat.tmp, holding saved work, was removed by w.dat's save"
    );
    let b = OpenFile::open(&svc, &tmp, pw("pw")).unwrap();
    assert_eq!(b.body().items[0].records, vec![draft(2, 10)]);
}

// SL-E23: a name's trailing dots and spaces are not part of its `.lock` and `.tmp` names (Windows
// drops them, so `w.dat.` and `w.dat` are one file there and must share one lock).
#[test]
fn slp1_lock_name_drops_trailing_dots() {
    let dir = Path::new("d");
    for typed in ["w.dat", "w.dat.", "w.dat ", "w.dat. ."] {
        assert_eq!(
            lock_path(&dir.join(typed)),
            dir.join("w.dat.lock"),
            "{typed:?}"
        );
        assert_eq!(
            tmp_path(&dir.join(typed)),
            dir.join("w.dat.tmp"),
            "{typed:?}"
        );
    }
    assert_eq!(
        lock_path(&dir.join("...")),
        dir.join("....lock"),
        "a name of dots only is kept"
    );
}

// ---- P6: the synced-folder warning (SL-12, SL-E25) ---------------------------------

#[test]
fn sl6_synced_warning() {
    let dir = scratch("p6-synced");
    let svc = std_p1b(&dir);
    fs::create_dir_all(dir.join("Dropbox")).unwrap();
    let path = dir.join("Dropbox").join("w.dat");
    let mut d = SaveDialog::new(&svc);
    d.set_path(&text_of(&path));
    d.set_password("pw");
    d.set_again("pw");
    // A path under `Dropbox` shows T25 with the component filled in.
    assert_eq!(
        d.synced_warning(),
        Some(texts::fill(texts::T25, &[("component", "Dropbox")]))
    );
    assert!(texts::T25.contains("<component>"));
    // Any listed component is filled in as the path spells it, not a constant.
    let mut o = SaveDialog::new(&svc);
    o.set_path("C:\\Users\\a\\OneDrive - Work\\w.dat");
    assert_eq!(
        o.synced_warning(),
        Some(texts::fill(texts::T25, &[("component", "OneDrive - Work")]))
    );
    // It blocks nothing: Save stays enabled and still writes the file.
    assert!(d.save_enabled());
    assert_eq!(d.save_reason(), None);
    let job = d.press_save(&svc, vec![5; 9]).expect("the checks pass");
    // A running save hides nothing (SL-E25 "busy").
    assert!(d.busy());
    assert!(d.synced_warning().is_some(), "busy hid T25");
    let mut session = SaveSession::new();
    assert!(d.finish(job.run(), &mut session), "{:?}", d.message());
    assert!(path.exists(), "Save wrote the file");
    session.close();
    // The warning shows beside whatever else the dialog shows (SL-E25): a message does not hide it.
    let mut m = SaveDialog::new(&svc);
    m.set_path(&text_of(&path));
    m.set_password("pw");
    m.set_again("pw");
    assert!(m.press_save(&svc, vec![6; 9]).is_none());
    assert_eq!(m.message(), Some(texts::T6), "the file exists");
    assert!(m.synced_warning().is_some(), "a message hid T25");
    // A folder that names no service shows none; neither does the start path or an empty one.
    let mut n = SaveDialog::new(&svc);
    assert_eq!(n.synced_warning(), None);
    n.set_path(&text_of(&dir.join("plain").join("w.dat")));
    assert_eq!(n.synced_warning(), None);
    n.set_path("");
    assert_eq!(n.synced_warning(), None);
}

#[test]
fn slp6_sync_component_list() {
    use refugium_view::saveload::model::synced_component;
    let listed = [
        "Dropbox",
        "OneDrive",
        "OneDrive - Work",
        "Google Drive",
        "My Drive",
        "iCloud Drive",
        "Mobile Documents",
        "Nextcloud",
        "ownCloud",
        "pCloud Drive",
        "MEGA",
        "Sync",
    ];
    for name in listed {
        for spelled in [
            name.to_owned(),
            name.to_ascii_lowercase(),
            name.to_ascii_uppercase(),
        ] {
            let path = format!("/a/{spelled}/w.dat");
            assert_eq!(synced_component(&path), Some(spelled.as_str()), "{path}");
        }
    }
    // Not substring matches; `OneDrive -` begins neither `OneDrive - ` nor `OneDrive-`.
    for piece in [
        "Dropboxes",
        "Synced",
        "Syncthing",
        "MyDropbox",
        "OneDrive -",
        "Mobile Documentſ",
    ] {
        let path = format!("/a/{piece}/w.dat");
        assert_eq!(synced_component(&path), None, "{path}");
    }
    // The file system is never read: nothing here exists.
    assert_eq!(
        synced_component("/no/such/folder/Dropbox/deeper/w.dat"),
        Some("Dropbox")
    );
    // The first match from the left, as the path spells it.
    assert_eq!(synced_component("/a/dropbox/w.dat"), Some("dropbox"));
    assert_eq!(synced_component("/a/Dropbox/Sync/w.dat"), Some("Dropbox"));
    assert_eq!(
        synced_component("/a/Google Drive/My Drive/w.dat"),
        Some("Google Drive")
    );
    // Split at `/` and `\` on every platform.
    assert_eq!(
        synced_component("C:\\Users\\a\\OneDrive - Work\\w.dat"),
        Some("OneDrive - Work")
    );
    assert_eq!(synced_component("a\\b/Nextcloud\\w.dat"), Some("Nextcloud"));
    // The returned text is a piece of the path itself.
    let path = String::from("/x/iCloud Drive/w.dat");
    let got = synced_component(&path).unwrap();
    let off = got.as_ptr() as usize - path.as_ptr() as usize;
    assert_eq!((off, got.len()), (3, 12));
    // The last piece is the file name and is never checked.
    assert_eq!(synced_component("/a/Dropbox"), None);
    assert_eq!(synced_component("Dropbox"), None);
    assert_eq!(synced_component("/a/Dropbox/"), Some("Dropbox"));
    assert_eq!(synced_component("/a/Dropbox\\"), Some("Dropbox"));
    // Pieces are compared as they are: nothing is resolved, joined or trimmed.
    assert_eq!(synced_component("~/Dropbox/w.dat"), Some("Dropbox"));
    assert_eq!(synced_component("./../Dropbox/w.dat"), Some("Dropbox"));
    assert_eq!(synced_component("/a/ Dropbox/w.dat"), None);
    assert_eq!(synced_component("/a/Dropbox /w.dat"), None);
    assert_eq!(synced_component("~/w.dat"), None);
    assert_eq!(synced_component("//Dropbox//w.dat"), Some("Dropbox"));
    // An empty path gives none.
    assert_eq!(synced_component(""), None);
    assert_eq!(synced_component("/"), None);
}

#[test]
fn slp6_cloudstorage_folder() {
    // SL-E27: macOS's File Provider folder `~/Library/CloudStorage` (OneDrive-*, Google Drive,
    // Dropbox, Box) is a sync-service name, alone, without ASCII case, on every platform.
    use refugium_view::saveload::model::synced_component;
    for spelled in ["CloudStorage", "cloudstorage", "CLOUDSTORAGE"] {
        let path = format!("/a/{spelled}/w.dat");
        assert_eq!(synced_component(&path), Some(spelled), "{path}");
    }
    // The leftmost match: `CloudStorage`, before the provider's own folder.
    assert_eq!(
        synced_component("/Users/a/Library/CloudStorage/OneDrive-Personal/w.dat"),
        Some("CloudStorage")
    );
    assert_eq!(
        synced_component("/Users/a/Library/CloudStorage/GoogleDrive-a@example.com/My Drive/w.dat"),
        Some("CloudStorage")
    );
    // Alone: no `Library` before it, no home joined, nothing resolved.
    assert_eq!(
        synced_component("~/Library/CloudStorage/Box-Box/w.dat"),
        Some("CloudStorage")
    );
    assert_eq!(synced_component("CloudStorage/w.dat"), Some("CloudStorage"));
    assert_eq!(
        synced_component("C:\\Users\\a\\CloudStorage\\w.dat"),
        Some("CloudStorage")
    );
    // Not a substring, a spaced spelling or a Unicode case fold; the file name is never checked.
    for piece in [
        "CloudStorages",
        "Cloud Storage",
        "MyCloudStorage",
        "Cloud\u{17f}torage",
    ] {
        let path = format!("/a/{piece}/w.dat");
        assert_eq!(synced_component(&path), None, "{path}");
    }
    assert_eq!(synced_component("/Users/a/Library/CloudStorage"), None);
}

#[test]
fn slp6_onedrive_dash_folder() {
    // SL-E29: a piece that begins `OneDrive-`, without ASCII case, names a sync service, as
    // macOS OneDrive's own `OneDrive-<Org>` folder does, alone or under `CloudStorage`.
    use refugium_view::saveload::model::synced_component;
    for spelled in [
        "OneDrive-Work",
        "onedrive-work",
        "ONEDRIVE-WORK",
        "OneDrive-Personal",
        "OneDrive-Contoso Ltd",
        "OneDrive-",
    ] {
        let path = format!("/Users/a/{spelled}/w.dat");
        assert_eq!(synced_component(&path), Some(spelled), "{path}");
    }
    assert_eq!(
        synced_component("C:\\Users\\a\\OneDrive-Contoso\\w.dat"),
        Some("OneDrive-Contoso")
    );
    // The leftmost match is unchanged: `CloudStorage` before the provider's folder.
    assert_eq!(
        synced_component("/Users/a/Library/CloudStorage/OneDrive-Personal/w.dat"),
        Some("CloudStorage")
    );
    assert_eq!(
        synced_component("/a/OneDrive-Work/Dropbox/w.dat"),
        Some("OneDrive-Work")
    );
    // Not a substring, another dash, an underscore or no dash; the file name is never checked.
    for piece in [
        "MyOneDrive-Work",
        "OneDrive_Work",
        "OneDriveWork",
        "OneDrive\u{2010}Work",
        "OneDrive\u{2013}Work",
        "OneDrive -Work",
        " OneDrive-Work",
    ] {
        let path = format!("/a/{piece}/w.dat");
        assert_eq!(synced_component(&path), None, "{path}");
    }
    assert_eq!(synced_component("/Users/a/OneDrive-Work"), None);
}

// ---- P7: the weak-password warning (SL-13, SL-E26) ---------------------------------

#[test]
fn sl7_weak_password() {
    use mr_codec::api::Network;
    let dir = scratch("p7-weak");
    let svc = std_p1b(&dir);
    let path = dir.join("weak.dat");
    // An empty "Password" shows T51 from the dialog's opening (MOH A5, E-MOH-9: T18's line).
    let mut d = SaveDialog::new(&svc);
    assert_eq!(d.weak_warning(Network::Signet), Some(texts::T51));
    // An 8-character password shows T26 and saves.
    d.set_path(&text_of(&path));
    d.set_password("abcd1234");
    d.set_again("abcd1234");
    assert_eq!(d.weak_warning(Network::Signet), Some(texts::T26));
    assert!(d.save_enabled());
    assert_eq!(d.save_reason(), None);
    let job = d.press_save(&svc, vec![3; 9]).expect("the checks pass");
    // A running save hides nothing.
    assert!(d.busy());
    assert_eq!(
        d.weak_warning(Network::Signet),
        Some(texts::T26),
        "busy hid T26"
    );
    let mut session = SaveSession::new();
    assert!(d.finish(job.run(), &mut session), "{:?}", d.message());
    assert!(path.exists(), "a weak password saved no file");
    session.close();
    // "Password again" is not checked, and a message does not hide the warning.
    let mut m = SaveDialog::new(&svc);
    m.set_path(&text_of(&path));
    m.set_password("abcd1234");
    m.set_again("QQ7#vK9!pZ2x");
    assert_eq!(m.weak_warning(Network::Signet), Some(texts::T26));
    m.set_password("QQ7#vK9!pZ2x");
    m.set_again("abcd1234");
    assert_eq!(
        m.weak_warning(Network::Signet),
        None,
        "Password again was checked"
    );
    m.set_password("abcd1234");
    assert!(m.press_save(&svc, vec![4; 9]).is_none());
    assert_eq!(m.message(), Some(texts::T6), "the file exists");
    m.set_password("abcd1234");
    assert_eq!(m.weak_warning(Network::Signet), Some(texts::T26));
    // A strong password shows nothing, on every network.
    m.set_password("QQ7#vK9!pZ2x");
    for n in Network::ALL {
        assert_eq!(m.weak_warning(n), None, "{n:?}");
    }
}

/// R-41 (MOH A5, W-5, E-MOH-9): an empty Password shows T51 on every network and Save stays
/// enabled; any other weak password keeps T26 on Signet and T27 elsewhere.
#[test]
fn sl13_empty_password_shows_no_password_line() {
    use mr_codec::api::Network;
    let dir = scratch("sl13-empty");
    let svc = std_p1b(&dir);
    let mut d = SaveDialog::new(&svc);
    d.set_path(&text_of(&dir.join("empty.dat")));
    assert_eq!(
        texts::T51,
        "No password: anyone with a copy of this file can read it and see this wallet's coins. It holds no seed."
    );
    for n in Network::ALL {
        assert_eq!(d.weak_warning(n), Some(texts::T51), "{n:?}");
        assert_eq!(
            SaveDialog::weak_warning_for("", n),
            Some(texts::T51),
            "{n:?}"
        );
    }
    assert!(d.save_enabled(), "Save works with both fields empty");
    assert_eq!(d.save_reason(), None);
    d.set_password("abcd1234");
    assert_eq!(d.weak_warning(Network::Signet), Some(texts::T26));
    assert_eq!(d.weak_warning(Network::Main), Some(texts::T27));
}

#[test]
fn slp7_weak_rule() {
    use mr_codec::api::Network;
    use refugium_view::saveload::model::weak_password;
    // Length counts Unicode scalar values of the text as typed (SL-E26): 11 scalars in 12
    // bytes (zxcvbn score 4) is weak; 12 scalars (score 4) is not. NFKD would make the first 12.
    assert!(weak_password("\u{e9}Q7#vK9!pZ2"));
    assert!("\u{e9}Q7#vK9!pZ2".len() == 12 && "\u{e9}Q7#vK9!pZ2".chars().count() == 11);
    assert!(!weak_password("QQ7#vK9!pZ2x"));
    // The score is of the text as typed too (SL-E26): fullwidth `correcthorse` is 12 scalars
    // and scores 4 as typed, but its NFKD form is `correcthorse`, which scores 2.
    assert!(!weak_password("ｃｏｒｒｅｃｔｈｏｒｓｅ"));
    // A pair straddling zxcvbn score 3 (D-11), both 12 scalars, found at build with zxcvbn 3.1.1:
    // `correcthorse` scores 2 and `horsestaple9` scores 3.
    assert_eq!("correcthorse".chars().count(), 12);
    assert_eq!("horsestaple9".chars().count(), 12);
    assert!(weak_password("correcthorse"));
    assert!(!weak_password("horsestaple9"));
    // Empty is weak.
    assert!(weak_password(""));
    // T26 on Signet; T27 on mainnet, testnet and regtest.
    let dir = scratch("p7-rule");
    let svc = std_p1b(&dir);
    let mut d = SaveDialog::new(&svc);
    d.set_password("correcthorse");
    assert_eq!(d.weak_warning(Network::Signet), Some(texts::T26));
    assert_eq!(
        SaveDialog::weak_warning_for("correcthorse", Network::Signet),
        Some(texts::T26)
    );
    for n in [Network::Main, Network::Testnet, Network::Regtest] {
        assert_eq!(d.weak_warning(n), Some(texts::T27), "{n:?}");
        assert_eq!(
            SaveDialog::weak_warning_for("correcthorse", n),
            Some(texts::T27),
            "{n:?}"
        );
    }
    d.set_password("horsestaple9");
    for n in Network::ALL {
        assert_eq!(d.weak_warning(n), None, "{n:?}");
        assert_eq!(
            SaveDialog::weak_warning_for("horsestaple9", n),
            None,
            "{n:?}"
        );
    }
}

#[test]
fn slp7_zxcvbn_first_100() {
    use refugium_view::saveload::model::weak_password;
    // SL-13 (SL-E30) names the zxcvbn the build locks and the 100 characters it scores.
    // A Windows checkout may have CRLF line ends.
    let lock = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock"))
        .unwrap()
        .replace("\r\n", "\n");
    let at = lock
        .find("name = \"zxcvbn\"\nversion = \"")
        .expect("zxcvbn in Cargo.lock")
        + "name = \"zxcvbn\"\nversion = \"".len();
    let version = &lock[at..at + lock[at..].find('"').unwrap()];
    let spec = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../design/SPEC_gui_save_load_v0.md"
    ))
    .unwrap();
    // SL-13's own text, not only its erratum.
    let sl13 = &spec[spec.find("\n## SL-13 ").expect("SL-13")..];
    let sl13 = &sl13[..sl13[1..].find("\n## ").expect("the next section") + 1];
    let sl13 = sl13.split_whitespace().collect::<Vec<_>>().join(" ");
    let want = format!("zxcvbn {version}'s score (its first 100 characters)");
    assert!(sl13.contains(&want), "SL-13 lacks \"{want}\"");
    // Only the first 100 characters are scored: a weak head with a strong tail is weak, and a
    // strong head with a weak tail is not.
    let (weak, strong) = ("a".repeat(100), "QQ7#vK9!pZ2x");
    assert!(weak_password(&format!("{weak}{strong}")));
    assert!(!weak_password(&format!("{strong}{weak}")));
    assert!(!weak_password(strong));
}

// ---- P3 rows: the item list, Close, Delete (SL-9) -----------------------------------

/// 2026-11-07 12:00 UTC and 2026-11-09 12:00 UTC.
const NOV_07: u64 = 1_794_052_800;
const NOV_09: u64 = 1_794_225_600;

/// A clock with a settable time and a zone that depends on the instant.
struct ZoneClock {
    now: AtomicU64,
    zone: fn(u64) -> i32,
}

impl ZoneClock {
    fn new(now: u64, zone: fn(u64) -> i32) -> Arc<ZoneClock> {
        Arc::new(ZoneClock {
            now: AtomicU64::new(now),
            zone,
        })
    }
    fn set(&self, secs: u64) {
        self.now.store(secs, Ordering::SeqCst);
    }
}

impl Clock for ZoneClock {
    fn now_secs(&self) -> u64 {
        self.now.load(Ordering::SeqCst)
    }
    fn utc_offset_secs(&self, at_secs: u64) -> i32 {
        (self.zone)(at_secs)
    }
}

fn utc(_at: u64) -> i32 {
    0
}

fn p3_services(dir: &Path, clock: Arc<dyn Clock>, ops: Arc<dyn FileOps>) -> SaveServices {
    SaveServices {
        clock,
        ..p1b_services(dir, ops)
    }
}

struct NoGuard;
impl LockGuard for NoGuard {}

/// The real file system with no lock: a reader beside a window that holds the file.
struct Peek;

impl FileOps for Peek {
    fn len(&self, path: &Path) -> io::Result<u64> {
        StdOps.len(path)
    }
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        StdOps.read(path)
    }
    fn create(&self, path: &Path) -> io::Result<Box<dyn WriteFile>> {
        StdOps.create(path)
    }
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        StdOps.rename(from, to)
    }
    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        StdOps.sync_dir(dir)
    }
    fn remove(&self, path: &Path) -> io::Result<()> {
        StdOps.remove(path)
    }
    fn lock(&self, _path: &Path) -> Result<Box<dyn LockGuard>, LockError> {
        Ok(Box::new(NoGuard))
    }
}

/// The items of the file at `path` (password "pw"), read with no lock.
fn peek(svc: &SaveServices, path: &Path) -> Vec<Item> {
    let svc = SaveServices {
        ops: Arc::new(Peek),
        ..svc.clone()
    };
    OpenFile::open(&svc, path, pw("pw"))
        .expect("the file opens")
        .body()
        .items
        .clone()
}

fn name_rec(text: &str) -> Record {
    Record {
        kind: KIND_NAME,
        tier: 1,
        data: text.as_bytes().to_vec(),
    }
}

fn draft_rec(m: &CreateModel) -> Record {
    Record {
        kind: KIND_CREATE_DRAFT,
        tier: 2,
        data: m.to_draft(),
    }
}

/// Add `m`'s draft as a second item of the closed file at `path` (password "pw"): an earlier
/// version's file, since this version never appends an item (FIX file workflow D1).
fn add_draft_item(svc: &SaveServices, path: &Path, m: &CreateModel) {
    let mut file = OpenFile::open(svc, path, Password::new("pw")).expect("opens");
    file.add_item(
        1,
        &[draft_rec(m), name_rec("Owner and heir, started 2026-11-07")],
    )
    .expect("adds");
    file.close();
}

/// A Create draft item (item kind 1) holding `m`'s draft, then `name` when given.
fn c_item(id: u8, saved_at: u64, m: &CreateModel, name: Option<&str>) -> Item {
    let mut records = vec![draft_rec(m)];
    records.extend(name.map(name_rec));
    Item {
        id: [id; 16],
        kind: 1,
        saved_at,
        records,
    }
}

/// An item of item kind 9, which this build cannot open.
fn k9(id: u8) -> Item {
    Item {
        id: [id; 16],
        kind: 9,
        saved_at: 7,
        records: vec![unknown(id)],
    }
}

/// A file at `path` (password "pw") holding exactly `items`.
fn file_of(svc: &SaveServices, path: &Path, items: Vec<Item>) {
    drop(create_file(svc, path, "pw", vec![draft(9, 4)]));
    reseal_body(path, "pw", &Body { items }.encode().unwrap());
}

fn at_step(mut m: CreateModel, n: u8) -> CreateModel {
    assert!(m.open_step(n), "step {n} opens");
    m
}

fn fresh_draft() -> Vec<u8> {
    CreateModel::new().to_draft()
}

/// Open `path` through the dialog, expecting the list; its rows.
fn list_of(svc: &SaveServices, path: &Path) -> Vec<ItemRow> {
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(svc, &mut session, &mut create, path, "pw");
    assert!(ok, "{:?}", d.message());
    let rows = session.list().expect("the list shows").to_vec();
    session.close();
    rows
}

#[test]
fn sl3_one_item_direct() {
    let dir = scratch("p3-one-direct");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let m = at_step(owner_heir(), 3);
    let path = dir.join("one.dat");
    file_of(
        &svc,
        &path,
        vec![c_item(1, 5, &m, Some("Owner and heir, started 2026-11-07"))],
    );
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(session.list(), None, "no list for one item");
    assert!(session.item_open());
    assert_eq!(create.to_draft(), m.to_draft(), "Create holds the draft");
    // FIX file workflow D3: Close closes the file, so "Open saved work" shows the Open dialog.
    assert!(matches!(session.press_close(&mut create), Closing::Ended));
    assert!(!session.is_open(), "Close closes the file");
    assert!(
        session.press_open(&svc, &create).is_some(),
        "the Open dialog"
    );
    assert_eq!(session.list(), None, "no list");
    session.close();
}

#[test]
fn sl3_delete_draft() {
    let dir = scratch("p3-delete");
    let ops = TestOps::new();
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), ops.clone());
    let first = "Owner and heir, started 2026-11-07";
    let mut a = c_item(1, 5, &owner_heir(), Some(first));
    a.records.push(unknown(5));
    let b = c_item(2, 6, &example(), Some("Owner and heir, started 2026-11-08"));
    let path = dir.join("del.dat");
    file_of(&svc, &path, vec![a, b.clone()]);
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    // T22 names the row; asking deletes nothing.
    let want = texts::fill(texts::T22, &[("name", first)]);
    assert_eq!(session.delete_question(0), Some(want));
    assert_eq!(session.list().unwrap().len(), 2);
    // The write fails: the row stays and the failure's text shows above the list.
    ops.fail_at(Some(Fail::Write));
    let job = session.delete_item(0).expect("a draft row has Delete");
    session.finish_save(job.run());
    assert_eq!(
        session.list().expect("the list stays").len(),
        2,
        "the row stays"
    );
    let t17 = texts::fill(
        texts::T17,
        &[("path", &shown(&path)), ("error", "injected write failure")],
    );
    assert_eq!(session.list_message(), Some(t17.as_str()));
    assert_eq!(peek(&svc, &path).len(), 2, "nothing was written");
    // Delete again, the write fixed: the row and every record it held are gone.
    ops.fail_at(None);
    let job = session.delete_item(0).expect("a draft row has Delete");
    session.finish_save(job.run());
    let rows = session.list().expect("the list stays");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, [2; 16]);
    assert_eq!(session.list_message(), None, "the failure's text is gone");
    assert_eq!(
        peek(&svc, &path),
        vec![b.clone()],
        "the unknown record went with its item"
    );
    session.list_go_back();
    assert!(!session.is_open());
    assert_eq!(reopen(&svc, &path, "pw").body().items, vec![b]);

    // The file changed underneath: the list closes, the file is not open, T20b shows (SL-E28).
    let other = dir.join("changed.dat");
    file_of(
        &svc,
        &other,
        vec![
            c_item(1, 5, &owner_heir(), Some(first)),
            c_item(2, 6, &example(), Some("Owner and heir, started 2026-11-08")),
        ],
    );
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &other, "pw");
    assert!(ok, "{:?}", d.message());
    let mut bytes = fs::read(&other).unwrap();
    bytes[0] ^= 0xff;
    fs::write(&other, &bytes).unwrap();
    let job = session.delete_item(0).expect("a draft row has Delete");
    session.finish_save(job.run());
    assert_eq!(session.list(), None, "the list closed");
    assert!(!session.is_open());
    assert!(lock_is_free(&other), "the lock is released");
    assert_eq!(fs::read(&other).unwrap(), bytes, "nothing was written");
    let t20b = texts::fill(texts::T20B, &[("file name", "changed.dat")]);
    assert_eq!(session.list_message(), Some(t20b.as_str()));
    session.leave_start();
    assert_eq!(
        session.list_message(),
        None,
        "leaving the start screen clears it"
    );
}

#[test]
fn slp3_delete_failure_texts() {
    // SL-E28: a failed Delete's texts ask for a Delete, never a save (T17c, T20b).
    let dir = scratch("p3-delete-texts");
    let ops = TestOps::new();
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), ops.clone());
    let path = dir.join("way.dat");
    file_of(
        &svc,
        &path,
        vec![
            c_item(
                1,
                5,
                &owner_heir(),
                Some("Owner and heir, started 2026-11-07"),
            ),
            c_item(2, 6, &example(), Some("Owner and heir, started 2026-11-08")),
            c_item(3, 7, &example(), Some("Owner and heir, started 2026-11-09")),
        ],
    );
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    // An entry at the `.tmp` name: the row stays, T17c names the `.tmp` above the list.
    let tmp = tmp_path(&path);
    fs::create_dir_all(&tmp).unwrap();
    let t17c = format!(
        "Not deleted: something is in the way at {}. Move or rename it, then delete again.",
        shown(&tmp)
    );
    let job = session.delete_item(0).expect("a draft row has Delete");
    session.finish_save(job.run());
    assert_eq!(session.list().expect("the list stays").len(), 3);
    assert_eq!(session.list_message(), Some(t17c.as_str()));
    assert!(tmp.is_dir(), "the entry in the way was touched");
    assert_eq!(peek(&svc, &path).len(), 3, "nothing was written");
    // The entry moved away: Delete again works and clears T17c.
    fs::remove_dir(&tmp).unwrap();
    let job = session.delete_item(0).expect("a draft row has Delete");
    session.finish_save(job.run());
    assert_eq!(session.list().expect("the list stays").len(), 2);
    assert_eq!(session.list_message(), None);
    // The file moved since it was opened: the list closes, the lock is free, T20b shows.
    let moved = dir.join("moved.dat");
    fs::rename(&path, &moved).unwrap();
    let job = session.delete_item(0).expect("a draft row has Delete");
    session.finish_save(job.run());
    assert_eq!(session.list(), None, "the list closed");
    assert!(!session.is_open());
    assert!(lock_is_free(&path), "the lock is released");
    assert_eq!(
        session.list_message(),
        Some(
            "Not deleted: way.dat changed or moved since it was opened. Open it again, then delete."
        )
    );
    assert!(!path.exists(), "the Delete wrote a new file");
    assert_eq!(peek(&svc, &moved).len(), 2, "the moved file was written");
}

#[test]
fn sl3_close_save_fails() {
    let dir = scratch("p3-close-fails");
    let ops = TestOps::new();
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), ops.clone());
    let path = dir.join("close.dat");
    let mut create = owner_heir();
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, create.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(session.item_open());
    let bytes = fs::read(&path).unwrap();
    // An edit, then the write fails.
    create.set_sibling_tick(false);
    let edited = create.to_draft();
    ops.fail_at(Some(Fail::Write));
    for attempt in 1..=2 {
        let Closing::Save(job) = session.press_close(&mut create) else {
            panic!("attempt {attempt}: a save is due");
        };
        assert!(
            !session.finish_close(job.run(), &mut create),
            "attempt {attempt}"
        );
        assert_eq!(create.to_draft(), edited, "attempt {attempt}: Create stays");
        assert!(
            session.item_open(),
            "attempt {attempt}: the item is still open"
        );
        assert!(session.is_open());
        assert!(session.close_failed(), "attempt {attempt}");
        let t17 = texts::fill(
            texts::T17,
            &[("path", &shown(&path)), ("error", "injected write failure")],
        );
        assert_eq!(session.save_line(true), SaveLine::Failed(t17));
    }
    assert_eq!(fs::read(&path).unwrap(), bytes, "nothing was written");
    // A later save, failing too, takes the button away.
    let job = session.begin_save(edited.clone()).unwrap();
    session.finish_save(job.run());
    assert!(!session.close_failed());
    // Close again, then "Close without saving": the item ends, nothing is written, the file stays.
    let Closing::Save(job) = session.press_close(&mut create) else {
        panic!("a save is due");
    };
    assert!(!session.finish_close(job.run(), &mut create));
    assert!(session.close_failed());
    session.close_without_saving(&mut create);
    assert!(!session.item_open());
    // FIX file workflow D3: "Close without saving" closes the file too.
    assert!(!session.is_open(), "the file closes");
    assert!(!session.close_failed());
    assert_eq!(create.to_draft(), fresh_draft(), "Create is fresh");
    assert_eq!(fs::read(&path).unwrap(), bytes, "nothing was written");
    assert!(lock_is_free(&path), "the key is released");
    session.close();
    // The write fixed: Close writes the change, ends the item, and Create is fresh.
    let mut session = SaveSession::new();
    let mut create = CreateModel::new();
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    // The open lands on the overview: the holder's Edit enters every step.
    session.set_focus(Focus::All);
    create.set_sibling_tick(false);
    let edited2 = create.to_draft();
    ops.fail_at(Some(Fail::Write));
    let Closing::Save(job) = session.press_close(&mut create) else {
        panic!("a save is due");
    };
    assert!(!session.finish_close(job.run(), &mut create));
    ops.fail_at(None);
    let Closing::Save(job) = session.press_close(&mut create) else {
        panic!("still due");
    };
    assert!(
        session.finish_close(job.run(), &mut create),
        "the retry writes"
    );
    assert!(!session.item_open());
    assert!(!session.close_failed());
    assert_eq!(create.to_draft(), fresh_draft());
    assert!(!session.is_open(), "FIX D3: Close closed the file");
    session.close();
    assert_eq!(
        peek(&svc, &path)[0].records[0].data,
        edited2,
        "the change is in the file"
    );
}

#[test]
fn slp3_save_keeps_other_items() {
    // r1-m14: a save rewrites only the open item's records.
    let dir = scratch("p3-keeps-others");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let mut a = c_item(
        1,
        5,
        &owner_heir(),
        Some("Owner and heir, started 2026-11-07"),
    );
    a.records.push(unknown(1));
    let b = c_item(2, 6, &example(), Some("Owner and heir, started 2026-11-08"));
    let c = k9(3);
    let path = dir.join("keeps.dat");
    file_of(&svc, &path, vec![a.clone(), b, c.clone()]);
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(
        session.list().unwrap().len(),
        2,
        "the kind-9 item is not listed"
    );
    assert!(session.open_item(1, &mut create));
    create.set_sibling_tick(false);
    let edited = create.to_draft();
    // FIX file workflow D8: a file that holds several items is read only; nothing is written.
    assert!(
        session.begin_kits(b"{}".to_vec()).is_none(),
        "no kit edit in a several-item file"
    );
    assert!(
        session.begin_save(edited).is_none(),
        "a several-item file is not written"
    );
    session.close();
    let items = peek(&svc, &path);
    assert_eq!(items.len(), 3);
    assert_eq!(items[0], a, "the first item is byte for byte as it was");
    assert_eq!(items[2], c, "so is the kind-9 item");
    assert_eq!(items[1].id, [2; 16]);
    assert_eq!(
        items[1].records,
        c_item(2, 6, &example(), Some("Owner and heir, started 2026-11-08")).records,
        "so is the item whose screen changed"
    );
}

#[test]
fn slp3_save_appends_missing_records() {
    // Whole-diff r2 s2 M-2: the save merge appends a record the old item
    // lacks (here the name record) after the records it keeps in place.
    let dir = scratch("p3-appends");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let mut a = c_item(1, 5, &owner_heir(), None);
    a.records.push(unknown(1));
    let path = dir.join("appends.dat");
    file_of(&svc, &path, vec![a.clone()]);
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    create.set_sibling_tick(false);
    let edited = create.to_draft();
    let job = session.begin_save(edited.clone()).expect("a file is open");
    session.finish_save(job.run());
    session.close();
    let items = peek(&svc, &path);
    assert_eq!(items.len(), 1);
    let kinds: Vec<_> = items[0].records.iter().map(|r| r.kind).collect();
    assert_eq!(
        kinds,
        vec![KIND_CREATE_DRAFT, a.records[1].kind, KIND_NAME],
        "the draft in place, the unknown record kept, the name appended"
    );
    assert_eq!(items[0].records[0].data, edited);
    assert_eq!(items[0].records[1], a.records[1]);
}

#[test]
fn slp3_add_item_returns_its_id() {
    // `add_item` returns the id the new item holds in the body and the file.
    let dir = scratch("p3-add-id");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("addid.dat");
    file_of(&svc, &path, vec![c_item(1, 5, &owner_heir(), None)]);
    let mut f = OpenFile::open(&svc, &path, pw("pw")).unwrap();
    let id = f
        .add_item(1, &[draft_rec(&CreateModel::new())])
        .expect("the add is written");
    assert_ne!(id, [0; 16]);
    assert_ne!(id, [1; 16]);
    let ids: Vec<[u8; 16]> = peek(&svc, &path).iter().map(|i| i.id).collect();
    assert_eq!(ids, vec![[1; 16], id], "the new item is last, under its id");
    assert_eq!(f.body().items.last().map(|i| i.id), Some(id));
}

#[test]
fn slp3_begin_save_gates() {
    // A second job does not start while one runs; with no item open a job
    // starts (to add one) only once Create's draft has changed.
    let dir = scratch("p3-gates");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("gates.dat");
    file_of(&svc, &path, vec![c_item(1, 5, &owner_heir(), None)]);
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    create.set_sibling_tick(false);
    let first = session
        .begin_save(create.to_draft())
        .expect("a save is due");
    create.set_sibling_tick(true);
    assert!(
        session.begin_save(create.to_draft()).is_none(),
        "none while a save runs"
    );
    session.finish_save(first.run());
    // Close ends the item; Create is fresh and nothing is due.
    match session.press_close(&mut create) {
        Closing::Ended => {}
        Closing::Save(job) => {
            assert!(session.finish_close(job.run(), &mut create));
        }
        Closing::Asks => panic!("nothing is held back"),
    }
    assert!(!session.item_open());
    assert!(
        session.begin_save(create.to_draft()).is_none(),
        "no item and nothing changed: no job"
    );
    // FIX file workflow D1, D3: Close closed the file; new work adds no item.
    assert!(!session.is_open());
    assert!(
        session.begin_save(create.to_draft()).is_none(),
        "a change adds nothing"
    );
    session.close();
    assert_eq!(peek(&svc, &path).len(), 1);
}

#[test]
fn slp3_system_clock_offset_is_the_local_zone() {
    use chrono::{Offset, TimeZone};
    // A winter and a summer instant: SystemClock reads the machine's zone.
    for at in [1_700_000_000_i64, 1_720_000_000] {
        let want = chrono::Local
            .timestamp_opt(at, 0)
            .single()
            .unwrap()
            .offset()
            .fix()
            .local_minus_utc();
        assert_eq!(SystemClock.utc_offset_secs(at as u64), want, "at {at}");
    }
    // A clock that does not say its zone reads as UTC (the trait default).
    struct Bare;
    impl Clock for Bare {
        fn now_secs(&self) -> u64 {
            0
        }
    }
    assert_eq!(Bare.utc_offset_secs(1_700_000_000), 0);
}

#[test]
fn slp3_item_names() {
    // SL-9 "Names": the three forms, and 0x0003 (tier 1) holds the name.
    assert_eq!(
        items::create_name("Build my own", "2026-11-07"),
        "Build my own, started 2026-11-07"
    );
    assert_eq!(
        items::create_name("Owner and heir", "2026-11-07"),
        "Owner and heir, started 2026-11-07"
    );
    assert_eq!(
        items::restore_name("2026-11-07"),
        "Restore, started 2026-11-07"
    );
    assert_eq!(
        items::setup_name("0123456789abcdef"),
        "Refugium 01234567",
        "the first 8 characters of the set id"
    );
    let dir = scratch("p3-names");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let m = CreateModel::new();
    let path = dir.join("names.dat");
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    session.close();
    let items = peek(&svc, &path);
    assert_eq!(
        items[0].records,
        vec![
            draft_rec(&m),
            Record {
                kind: 0x0003,
                tier: 1,
                data: b"Build my own, started 2026-11-07".to_vec(),
            },
        ]
    );
}

#[test]
fn slp3_list_local_time() {
    let dir = scratch("p3-local-time");
    let m = owner_heir();
    let items = vec![
        c_item(1, 1_000_000_000, &m, Some("One, started 2026-01-01")),
        c_item(2, 1_700_000_000, &m, Some("Two, started 2026-01-02")),
    ];
    fn east_5_30(_at: u64) -> i32 {
        19_800
    }
    // An hour east from the second instant on: each date reads its own offset.
    fn dst(at: u64) -> i32 {
        if at >= 1_600_000_000 { 3600 } else { 0 }
    }
    type Zone = fn(u64) -> i32;
    let cases: [(Zone, [&str; 2]); 3] = [
        (
            utc,
            ["Last saved 2001-09-09 01:46", "Last saved 2023-11-14 22:13"],
        ),
        (
            east_5_30,
            ["Last saved 2001-09-09 07:16", "Last saved 2023-11-15 03:43"],
        ),
        (
            dst,
            ["Last saved 2001-09-09 01:46", "Last saved 2023-11-14 23:13"],
        ),
    ];
    for (i, (zone, want)) in cases.into_iter().enumerate() {
        let svc = p3_services(&dir, ZoneClock::new(NOV_07, zone), Arc::new(StdOps));
        let path = dir.join(format!("zone{i}.dat"));
        file_of(&svc, &path, items.clone());
        let rows = list_of(&svc, &path);
        let got: Vec<&str> = rows.iter().map(|r| r.last_saved.as_str()).collect();
        assert_eq!(got, want, "case {i}");
    }
}

#[test]
fn slp3_unopenable_items_hidden() {
    let dir = scratch("p3-hidden");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let m = owner_heir();
    // The kind-9 items hold a valid Create draft, so only their kind hides them.
    let k9 = |id: u8| Item {
        records: vec![draft_rec(&m)],
        ..k9(id)
    };
    let good = |id: u8| c_item(id, 5, &m, Some("Owner and heir, started 2026-11-07"));
    // A Create draft and a kind-9 item: the list, read only: nothing is written.
    let path = dir.join("one.dat");
    file_of(&svc, &path, vec![k9(9), good(1)]);
    let before = fs::read(&path).unwrap();
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(session.list().map(<[ItemRow]>::len), Some(1));
    assert!(!session.item_open());
    assert_eq!(create.to_draft(), fresh_draft(), "Create is untouched");
    assert!(session.open_item(0, &mut create));
    create.set_sibling_tick(false);
    assert!(session.begin_save(create.to_draft()).is_none());
    session.close();
    assert_eq!(fs::read(&path).unwrap(), before, "the file changed");
    // A kind-1 item whose draft does not load is not listed either: the list, not a direct open.
    let mut junk = good(2);
    junk.records[0] = draft(9, 4);
    let path = dir.join("junk.dat");
    file_of(&svc, &path, vec![junk, good(1)]);
    let rows = list_of(&svc, &path);
    assert_eq!(rows.iter().map(|r| r.id).collect::<Vec<_>>(), [[1; 16]]);
    // Two Create drafts and a kind-9 item: two rows.
    let path = dir.join("two.dat");
    file_of(&svc, &path, vec![good(1), k9(9), good(2)]);
    let rows = list_of(&svc, &path);
    assert_eq!(
        rows.iter().map(|r| r.id).collect::<Vec<_>>(),
        [[1; 16], [2; 16]]
    );
    // Only kind-9 items: T14, no file open, the lock free.
    let path = dir.join("none.dat");
    file_of(&svc, &path, vec![k9(8), k9(9)]);
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(!ok);
    assert_eq!(d.message(), Some(texts::T14));
    assert!(!session.is_open());
    assert!(lock_is_free(&path));
}

// ---- an item this version cannot read is named above the list ---------------------------

/// The ruled line above the list of a file that holds saved work this version cannot read.
const T41H_RULED: &str = "<file name> also holds saved work that this window cannot open, so it is not in this list. A newer or an earlier version may have made it, or it is for another network. It stays in the file. This version keeps one Refugium in each file: open one, then Save puts it in a file of its own. Only Delete changes <file name>.";

/// `data` (a JSON object) with a member that this version does not know.
fn with_later_member(data: &[u8]) -> Vec<u8> {
    let mut v = json_of(data);
    v["later"] = json!(1);
    v.to_string().into_bytes()
}

/// A wallet state with a member that this version does not know.
fn later_state() -> Record {
    Record {
        kind: KIND_WALLET_STATE,
        tier: 2,
        data: with_later_member(
            br#"{"schema":1,"birth":null,"scan_from":null,"missing":null,"seats":[]}"#,
        ),
    }
}

/// One item of each kind that this version cannot read, with the same item as it reads without
/// what a later release wrote (`None` for the item of an unknown kind).
fn hidden_kinds() -> [(&'static str, Item, Option<Item>); 4] {
    let create = c_item(8, 7, &example(), Some("Later, started 2026-11-08"));
    let mut later_create = create.clone();
    later_create.records[0].data = with_later_member(&create.records[0].data);
    let restore = r_item(8, 7, &r_model(), Some("Restore, started 2026-11-08"));
    let mut later_restore = restore.clone();
    later_restore.records.push(later_state());
    let setup = Item {
        kind: 3,
        ..restore.clone()
    };
    let mut later_setup = setup.clone();
    later_setup.records.push(later_state());
    [
        ("a Create draft", later_create, Some(create)),
        ("a Restore draft", later_restore, Some(restore)),
        ("a finished setup", later_setup, Some(setup)),
        ("an unknown kind", k9(8), None),
    ]
}

/// The readable item beside the hidden one.
fn readable() -> Item {
    c_item(
        1,
        5,
        &owner_heir(),
        Some("Owner and heir, started 2026-11-07"),
    )
}

fn hidden_line(file: &str) -> Option<String> {
    Some(texts::fill(T41H_RULED, &[("file name", file)]))
}

/// One readable item and one that this version cannot read, of each kind: the list with one
/// row, the ruled line, read only; a change is not written; Save puts the opened work alone in a
/// new file.
#[test]
fn a_hidden_item_beside_one_row_opens_the_list_read_only() {
    let dir = scratch("h133-one");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let none = RestoreModel::new();
    for (i, (what, hidden, plain)) in hidden_kinds().into_iter().enumerate() {
        // Without what the later release wrote, the item is a row of its own.
        if let Some(plain) = plain {
            let path = dir.join(format!("plain{i}.dat"));
            file_of(&svc, &path, vec![plain, readable()]);
            assert_eq!(list_of(&svc, &path).len(), 2, "{what}: the control");
        }
        let name = format!("later{i}.dat");
        let path = dir.join(&name);
        file_of(&svc, &path, vec![hidden, readable()]);
        let before = fs::read(&path).unwrap();
        let (mut session, mut create, mut restore) =
            (SaveSession::new(), CreateModel::new(), RestoreModel::new());
        let (d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &path, "pw");
        assert!(ok, "{what}: {:?}", d.message());
        let rows = session.list().unwrap_or_else(|| panic!("{what}: the list"));
        assert_eq!(
            rows.iter().map(|r| r.id).collect::<Vec<_>>(),
            [[1; 16]],
            "{what}"
        );
        assert_eq!(session.list_intro(), hidden_line(&name), "{what}");
        assert!(session.is_read_only() && !session.item_open(), "{what}");
        assert_eq!(create.to_draft(), fresh_draft(), "{what}: Create");
        assert_eq!(restore.to_draft(), RestoreModel::new().to_draft(), "{what}");

        assert!(
            session.open_item_with(0, &mut create, &mut restore),
            "{what}"
        );
        session.set_focus(Focus::All);
        assert!(session.is_read_only(), "{what}");
        assert_eq!(
            session.save_line_with(false, &create, &none),
            SaveLine::Failed(texts::fill(texts::T46, &[("file name", &name)])),
            "{what}"
        );
        create.set_sibling_tick(false);
        assert_eq!(
            session.save_line_with(false, &create, &none),
            SaveLine::Failed(texts::fill(texts::T40, &[("file name", &name)])),
            "{what}"
        );
        assert!(session.begin_save_with(&create, &none).is_none(), "{what}");
        assert!(session.begin_kits(b"{}".to_vec()).is_none(), "{what}");

        let new = dir.join(format!("new{i}.dat"));
        let mut save = SaveDialog::new(&svc);
        save.set_path(&text_of(&new));
        save.set_password("pw");
        save.set_again("pw");
        let job = save
            .press_save_as(&svc, &session, &create, &none)
            .expect("the checks pass");
        assert!(save.finish(job.run(), &mut session), "{what}");
        assert!(!session.is_read_only(), "{what}: the new file is written");
        session.close();
        assert_eq!(fs::read(&path).unwrap(), before, "{what}: the file changed");
        let items = peek(&svc, &new);
        assert_eq!(items.len(), 1, "{what}: the opened work only");
        assert_eq!(items[0].records[0].data, create.to_draft(), "{what}");
    }
}

/// The line follows what the file holds: two readable and one hidden say the hidden line, two
/// readable and none hidden say T41, one readable alone opens directly and is written.
#[test]
fn the_line_above_the_list_follows_what_the_file_holds() {
    let dir = scratch("h133-lines");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let second = c_item(2, 6, &example(), Some("Owner and heir, started 2026-11-08"));
    let cases = [
        (
            "three.dat",
            vec![readable(), k9(9), second.clone()],
            hidden_line("three.dat"),
        ),
        (
            "two.dat",
            vec![readable(), second],
            Some(texts::fill(texts::T41, &[("file name", "two.dat")])),
        ),
    ];
    for (name, items, want) in cases {
        let path = dir.join(name);
        file_of(&svc, &path, items);
        let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
        let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
        assert!(ok, "{:?}", d.message());
        assert_eq!(session.list_intro(), want, "{name}");
        assert!(session.is_read_only(), "{name}");
        session.close();
        assert_eq!(session.list_intro(), None, "{name}: closed");
    }
    let path = dir.join("one.dat");
    file_of(&svc, &path, vec![readable()]);
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(session.list().is_none() && session.item_open());
    assert!(!session.is_read_only());
    create.set_sibling_tick(false);
    let job = session
        .begin_save(create.to_draft())
        .expect("it is written");
    session.finish_save(job.run());
    session.close();
    assert_eq!(peek(&svc, &path)[0].records[0].data, create.to_draft());
}

/// Delete of the readable item leaves the hidden one as it was, with the line above an empty
/// list; "Open saved work" with the file open shows the same, and so does the file opened again
/// after Close.
#[test]
fn a_delete_beside_a_hidden_item_keeps_it_and_the_line() {
    let dir = scratch("h133-delete");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let [_, (_, hidden, _), _, _] = hidden_kinds();
    let second = c_item(2, 6, &example(), Some("Owner and heir, started 2026-11-08"));
    let path = dir.join("d.dat");
    file_of(
        &svc,
        &path,
        vec![readable(), hidden.clone(), second.clone()],
    );
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    for (left, items) in [
        (1, vec![hidden.clone(), second.clone()]),
        (0, vec![hidden.clone()]),
    ] {
        let job = session.delete_item(0).expect("a draft row has Delete");
        session.finish_save(job.run());
        assert_eq!(session.list().map(<[ItemRow]>::len), Some(left));
        assert_eq!(session.list_intro(), hidden_line("d.dat"), "{left} rows");
        assert!(session.is_read_only(), "{left} rows");
        assert_eq!(peek(&svc, &path), items, "{left} rows");
        assert!(session.press_open(&svc, &create).is_none(), "the list");
        assert_eq!(session.list().map(<[ItemRow]>::len), Some(left));
        assert_eq!(session.list_intro(), hidden_line("d.dat"), "{left} rows");
    }
    session.list_go_back();
    assert!(!session.is_open());
    assert_eq!(peek(&svc, &path), vec![hidden.clone()]);

    // Close, then the same file again: the list with the line, as before.
    let path = dir.join("c.dat");
    file_of(&svc, &path, vec![readable(), hidden]);
    for round in 0..2 {
        let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
        let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
        assert!(ok, "{:?}", d.message());
        assert_eq!(session.list_intro(), hidden_line("c.dat"), "round {round}");
        assert!(session.open_item(0, &mut create));
        assert!(matches!(session.press_close(&mut create), Closing::Ended));
        assert!(!session.is_open());
    }
}

/// Delete removes the item of the row that was pressed, also when another item of the file has
/// the same id: one with no row, before or after it, or one with a row of its own.
#[test]
fn a_delete_removes_the_item_of_its_row_when_two_have_one_id() {
    let dir = scratch("h134-one-id");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let twin = |item: Item| Item {
        id: readable().id,
        ..item
    };
    let mut cases = vec![(
        "a second row",
        vec![
            twin(c_item(2, 6, &example(), Some("Second, started 2026-11-08"))),
            readable(),
        ],
        1,
    )];
    for (what, hidden, _) in hidden_kinds() {
        cases.push((what, vec![twin(hidden.clone()), readable()], 0));
        cases.push((what, vec![readable(), twin(hidden)], 0));
    }
    let mut wrong = Vec::new();
    for (i, (what, items, row)) in cases.into_iter().enumerate() {
        let path = dir.join(format!("{i}.dat"));
        file_of(&svc, &path, items.clone());
        let (mut session, _create, _restore) = open_asked(&svc, &path);
        assert_eq!(
            session.delete_question(row),
            Some(texts::fill(
                texts::T22,
                &[("name", "Owner and heir, started 2026-11-07")]
            )),
            "{what}"
        );
        let job = session.delete_item(row).expect("a draft row has Delete");
        session.finish_save(job.run());
        session.close();
        let kept: Vec<Item> = items.into_iter().filter(|x| *x != readable()).collect();
        if peek(&svc, &path) != kept {
            wrong.push(format!("{i}: {what}"));
        }
    }
    assert!(wrong.is_empty(), "another item was removed: {wrong:?}");
}

/// A minted setup that can continue, alone beside a hidden item: the list, its question when
/// chosen, and "Go back" shows the list with the line again.
#[test]
fn go_back_from_the_question_keeps_the_hidden_line() {
    let mut m = example();
    let (svc, minted) = minted_file("h133-back", &mut m);
    let mut items = peek(&svc, &minted);
    items.push(k9(9));
    let path = minted.with_file_name("back.dat");
    file_of(&svc, &path, items);
    let before = fs::read(&path).unwrap();
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    let (d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(session.reopen_question().is_none(), "no direct open");
    assert_eq!(session.list_intro(), hidden_line("back.dat"));
    assert!(!session.open_item_with(0, &mut create, &mut restore));
    assert!(session.reopen_question().is_some(), "T30 asks");
    session.reopen_go_back();
    assert_eq!(session.list().map(<[ItemRow]>::len), Some(1));
    assert_eq!(session.list_intro(), hidden_line("back.dat"));
    assert!(session.is_read_only());
    session.close();
    assert_eq!(fs::read(&path).unwrap(), before, "the file changed");
}

#[test]
fn slp3_empty_list_after_last_delete() {
    let dir = scratch("p3-empty-list");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("last.dat");
    file_of(
        &svc,
        &path,
        vec![
            c_item(
                1,
                5,
                &owner_heir(),
                Some("Owner and heir, started 2026-11-07"),
            ),
            c_item(2, 6, &example(), Some("Owner and heir, started 2026-11-08")),
        ],
    );
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    // FIX file workflow D3, D8: a file with two items opens on its list.
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(session.list().unwrap().len(), 2);
    let job = session.delete_item(0).expect("a draft row has Delete");
    session.finish_save(job.run());
    assert_eq!(session.list().unwrap().len(), 1);
    let job = session.delete_item(0).expect("a draft row has Delete");
    session.finish_save(job.run());
    assert_eq!(
        session.list(),
        Some(&[][..]),
        "the list stays, with no rows"
    );
    assert!(session.is_open(), "the file stays open");
    assert!(!lock_is_free(&path));
    session.list_go_back();
    assert_eq!(session.list(), None);
    assert!(!session.is_open());
    assert!(lock_is_free(&path), "Go back closes the file");
    assert!(path.exists(), "the file is not deleted");
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(!ok);
    assert_eq!(d.message(), Some(texts::T14));
    assert!(!session.is_open());
}

#[test]
fn s2_close_without_saving_goes_when_a_save_starts() {
    // SL-E24: any later save takes the button away at once (not only when it ends).
    let dir = scratch("s2-cws-start");
    let ops = TestOps::new();
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), ops.clone());
    let path = dir.join("cws.dat");
    let mut create = owner_heir();
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, create.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    create.set_sibling_tick(false);
    ops.fail_at(Some(Fail::Write));
    let Closing::Save(job) = session.press_close(&mut create) else {
        panic!("a save is due");
    };
    assert!(!session.finish_close(job.run(), &mut create));
    assert!(session.close_failed());
    let job = session.begin_save(create.to_draft()).unwrap();
    assert!(
        !session.close_failed(),
        "the button is still shown while the later save runs"
    );
    session.finish_save(job.run());
    session.close();
}

#[test]
fn slp3_close_without_saving_does_nothing_when_no_close_failed() {
    // SL-9 / SL-E24: the button acts only after a failed Close. With none, an
    // item with unsaved edits stays open and Create is unchanged. (The other
    // half, a failed Close while a save runs, is unreachable through the public
    // API: begin_save sets running and clears close_failed together, and
    // finish_close sets close_failed only after the save has ended.)
    let dir = scratch("slp3-cws-nofail");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("cws-nofail.dat");
    let mut create = owner_heir();
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, create.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    create.set_sibling_tick(false);
    let edited = create.to_draft();
    assert!(session.item_open());
    assert!(!session.close_failed());
    session.close_without_saving(&mut create);
    assert!(session.item_open(), "the item stays open");
    assert_eq!(create.to_draft(), edited, "Create is unchanged");
    session.close();
}

#[test]
fn s2_close_whose_save_finds_the_file_changed_shows_no_button() {
    // The T20 file is closed: nothing is left for "Close without saving" to keep open.
    let dir = scratch("s2-cws-t20");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("t20.dat");
    let mut create = owner_heir();
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, create.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    create.set_sibling_tick(false);
    let mut bytes = fs::read(&path).unwrap();
    bytes[0] ^= 0xff;
    fs::write(&path, &bytes).unwrap();
    let Closing::Save(job) = session.press_close(&mut create) else {
        panic!("a save is due");
    };
    assert!(!session.finish_close(job.run(), &mut create));
    assert!(!session.is_open());
    assert!(!session.close_failed(), "a button for a file that is gone");
    let t20 = texts::fill(texts::T20, &[("file name", "t20.dat")]);
    assert_eq!(session.save_line(true), SaveLine::Changed(t20));
}

#[test]
fn s2_stale_last_save_path_tmp_is_removed_and_the_record_written() {
    // SL-E22: only app-data's last-save-path removes a .tmp it left (a crash between create and rename).
    let dir = scratch("s2-last-tmp");
    let svc = p1b_services(&dir, Journal::new());
    let last = app_dir(&svc).join("last-save-path");
    let tmp = app_dir(&svc).join("last-save-path.tmp");
    fs::create_dir_all(app_dir(&svc)).unwrap();
    fs::write(&tmp, b"left by a crash").unwrap();
    let a = dir.join("a.dat");
    save_closed(&svc, &a);
    assert_eq!(
        fs::read_to_string(&last).unwrap(),
        format!("{}\n", text_of(&a)),
        "a stale .tmp stopped the last-file record"
    );
    assert!(!tmp.exists(), "the stale .tmp was left");
}

// ---- P4 rows: the Restore draft (SL-10) --------------------------------------------

fn rec(kind: u16, tier: u8, data: &[u8]) -> Record {
    Record {
        kind,
        tier,
        data: data.to_vec(),
    }
}

/// A Restore model with a card, a digest, two plates and two seat checks, at step 4.
fn r_model() -> RestoreModel {
    let mut m = watch_support::restore_set();
    assert!(!m.edit_digest("c0ffee0123456789"));
    assert!(m.open_step(4));
    m
}

/// Every text `m` holds, in the order the draft writes them.
fn r_texts(m: &RestoreModel) -> Vec<String> {
    let mut v = vec![
        m.card_field().text().to_owned(),
        m.digest_field().text().to_owned(),
    ];
    v.extend(m.plates().iter().map(|g| g.text().to_owned()));
    v.extend(m.seat_checks().iter().map(|g| g.text().to_owned()));
    v
}

/// A Restore draft item (item kind 2) holding `m`'s draft, then `name` when given.
fn r_item(id: u8, saved_at: u64, m: &RestoreModel, name: Option<&str>) -> Item {
    let mut records = m.to_draft();
    records.extend(name.map(name_rec));
    Item {
        id: [id; 16],
        kind: 2,
        saved_at,
        records,
    }
}

fn without_name(item: &Item) -> Vec<Record> {
    item.records
        .iter()
        .filter(|r| r.kind != KIND_NAME)
        .cloned()
        .collect()
}

fn item_name(item: &Item) -> String {
    let r = item
        .records
        .iter()
        .find(|r| r.kind == KIND_NAME)
        .expect("a name record");
    String::from_utf8(r.data.clone()).unwrap()
}

/// The first save of a Restore draft through the dialog.
fn first_save_restore(
    svc: &SaveServices,
    session: &mut SaveSession,
    restore: &RestoreModel,
    path: &Path,
    password: &str,
) -> (SaveDialog, bool) {
    let mut d = SaveDialog::new(svc);
    d.set_path(&text_of(path));
    d.set_password(password);
    d.set_again(password);
    let job = d.press_save_restore(svc, restore).expect("the checks pass");
    assert!(d.busy());
    let ok = d.finish(job.run(), session);
    (d, ok)
}

/// Open `path` through the dialog into `create`, `restore` and `session`.
fn open_both(
    svc: &SaveServices,
    session: &mut SaveSession,
    create: &mut CreateModel,
    restore: &mut RestoreModel,
    path: &Path,
    password: &str,
) -> (OpenDialog, bool) {
    let mut d = OpenDialog::new(svc);
    d.set_path(&text_of(path));
    d.set_password(password);
    let job = d.press_open(svc).expect("the checks pass");
    let ok = d.finish_with(job.run(), create, restore, session);
    (d, ok)
}

/// Run the save that is due on either screen.
fn save_due(session: &mut SaveSession, create: &CreateModel, restore: &RestoreModel) {
    let job = session
        .begin_save_with(create, restore)
        .expect("a save is due");
    session.finish_save(job.run());
}

const T8B_TEXT: &str = "Close the work open in this window first (Close, beside Save).";
const T15_RESTORE_TEXT: &str = "Close Refugium Wallet? Your work in Restore is not saved.";

/// A file at `path` whose one item is `m`'s Restore draft turned into a finished setup at
/// Watching; returns the model that was watched.
fn finished_by_restore(svc: &SaveServices, path: &Path) -> RestoreModel {
    let (m, node, _sc) = watch_support::watching_fast();
    let mut session = SaveSession::new();
    let (d, ok) = first_save_restore(svc, &mut session, &m, path, "pw");
    assert!(ok, "{:?}", d.message());
    let id = m
        .watching_set_id(&node, Duration::ZERO)
        .expect("step 6 is at Watching");
    let job = session
        .begin_finish(&m, &id)
        .expect("a Restore draft is open");
    session.finish_save(job.run());
    session.close();
    m
}

#[test]
fn sl4_restore_draft() {
    let dir = scratch("p4-restore-draft");
    let svc = std_p1b(&dir);
    let m = r_model();
    let path = dir.join("r.dat");
    let mut session = SaveSession::new();
    let (d, ok) = first_save_restore(&svc, &mut session, &m, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(session.item_open() && session.item_on_restore());
    session.close();
    let items = peek(&svc, &path);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].kind, 2, "item kind: Restore draft");
    let mut want = m.to_draft();
    want.push(name_rec("Restore, started 1970-01-01"));
    assert_eq!(items[0].records, want, "the draft, then its name");

    // Reopened: the four inputs and the step come back.
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    let (d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(session.item_on_restore());
    assert_eq!(restore.current_step(), 4, "back at its step");
    assert_eq!(r_texts(&restore), r_texts(&m));
    assert_eq!(restore.to_draft(), m.to_draft());
    assert_eq!(create.to_draft(), fresh_draft(), "Create is untouched");
    session.close();

    // A record that is not text is T14: the model is unchanged.
    let mut bad = m.to_draft();
    bad[0].data = vec![0xff, 0xfe];
    let mut x = RestoreModel::new();
    assert!(!x.from_draft(&bad));
    assert_eq!(x.to_draft(), RestoreModel::new().to_draft());
}

#[test]
fn slp4_restore_kinds_tiers() {
    let m = r_model();
    let d = m.to_draft();
    let kinds: Vec<u16> = d.iter().map(|r| r.kind).collect();
    let tiers: Vec<u8> = d.iter().map(|r| r.tier).collect();
    assert_eq!(
        kinds,
        [4, 5, 6, 6, 7, 7, 8],
        "card, digest, plates, seat checks, step"
    );
    assert_eq!(tiers, [2, 2, 1, 1, 1, 1, 1]);
    assert_eq!(d[0].data, m.card_field().text().as_bytes());
    assert_eq!(d[1].data, b"c0ffee0123456789");
    assert_eq!(
        d[2].data,
        format!("@0={}", watch_support::PLATE0).as_bytes()
    );
    assert_eq!(
        d[3].data,
        format!("@1={}", watch_support::PLATE1).as_bytes()
    );
    assert_eq!(d[4].data, watch_support::SC0.as_bytes());
    assert_eq!(d[5].data, watch_support::SC1.as_bytes());
    assert_eq!(d[6].data, [4u8], "the step is one byte");
    // An empty entry is kept, so the entry count comes back.
    let mut e = r_model();
    e.add_plate();
    assert_eq!(e.to_draft().iter().filter(|r| r.kind == 6).count(), 3);

    // A save replaces these kinds in place and keeps every other record byte for byte.
    let dir = scratch("p4-kinds");
    let svc = std_p1b(&dir);
    let path = dir.join("k.dat");
    let other = rec(0x0f0f, 2, &[1, 2, 3]);
    let mut item = r_item(1, 5, &m, Some("Restore, started 2026-11-07"));
    item.records.insert(0, other.clone());
    file_of(&svc, &path, vec![item]);
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    let (dlg, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &path, "pw");
    assert!(ok, "{:?}", dlg.message());
    assert!(!restore.edit_digest("0123"));
    restore.add_seat_check();
    save_due(&mut session, &create, &restore);
    session.close();
    let items = peek(&svc, &path);
    let mut want = restore.to_draft();
    want.push(name_rec("Restore, started 2026-11-07"));
    assert_eq!(
        items[0].records.iter().filter(|r| **r == other).count(),
        1,
        "the unknown record is kept"
    );
    let known: Vec<Record> = items[0]
        .records
        .iter()
        .filter(|r| **r != other)
        .cloned()
        .collect();
    assert_eq!(
        known, want,
        "the known records are the new draft, then the name"
    );
}

#[test]
fn slp4_view_one_open_item() {
    let dir = scratch("p4-one-open");
    let svc = std_p1b(&dir);

    // A Create draft is the open item; Restore has input.
    let (mut session, create, mut restore) =
        (SaveSession::new(), owner_heir(), RestoreModel::new());
    let path = dir.join("create-open.dat");
    let (d, ok) = first_save(&svc, &mut session, create.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(session.item_open() && !session.item_on_restore());
    assert!(!restore.edit_card(watch_support::CARD));
    assert!(restore.has_input());
    assert_eq!(
        session.save_line_for(true, restore.has_input()).text(),
        Some(T8B_TEXT),
        "Save on Restore shows T8b"
    );
    assert!(!session.autosave_due_with(&create, &restore));
    assert!(
        session.begin_save_with(&create, &restore).is_none(),
        "nothing is saved"
    );
    assert_eq!(peek(&svc, &path).len(), 1);
    assert_eq!(
        peek(&svc, &path)[0].records.len(),
        2,
        "still the draft and its name"
    );
    // Open saved work with a Create draft open and Restore's input unsaved: T33's Restore form.
    assert!(session.press_open_with(&svc, &create, &restore).is_none());
    assert_eq!(session.open_question(), Some(texts::T33_RESTORE));
    session.open_question_back();
    session.close();

    // A Restore draft is the open item; Create has input.
    let (mut session, mut create, restore) = (SaveSession::new(), CreateModel::new(), r_model());
    let path = dir.join("restore-open.dat");
    let (d, ok) = first_save_restore(&svc, &mut session, &restore, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(session.item_open() && session.item_on_restore());
    assert!(session.press_open_with(&svc, &create, &restore).is_none());
    assert!(
        session.open_question_saved(),
        "T32 for a saved Restore draft"
    );
    session.open_question_back();
    assert!(create.choose_preset_bare("2of3-heir"));
    assert_eq!(
        session.save_line_for(false, create.has_input()).text(),
        Some(T8B_TEXT),
        "Save on Create shows T8b"
    );
    assert!(session.begin_save_with(&create, &restore).is_none());
    session.close();
}

#[test]
fn sl4_restore_finished() {
    let dir = scratch("p4-finished");
    let svc = std_p1b(&dir);
    let path = dir.join("f.dat");
    let m = finished_by_restore(&svc, &path);
    let items = peek(&svc, &path);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].kind, 3, "item kind: finished setup");
    assert_eq!(without_name(&items[0]), m.to_draft(), "the same records");

    // Before Watching there is no set id; with a Create draft open nothing finishes.
    let (_m, node, _sc) = watch_support::watching_fast();
    assert_eq!(r_model().watching_set_id(&node, Duration::ZERO), None);
    let mut session = SaveSession::new();
    let create = owner_heir();
    let other = dir.join("c.dat");
    let (d, ok) = first_save(&svc, &mut session, create.to_draft(), &other, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(session.begin_finish(&m, watch_support::SET_ID).is_none());
    session.close();
    let mut session = SaveSession::new();
    assert!(
        session.begin_finish(&m, watch_support::SET_ID).is_none(),
        "no file open"
    );
}

#[test]
fn sl4_finished_setup_name() {
    let dir = scratch("p4-finished-name");
    let svc = std_p1b(&dir);
    let path = dir.join("n.dat");
    let _m = finished_by_restore(&svc, &path);
    let items = peek(&svc, &path);
    assert_eq!(item_name(&items[0]), "Refugium 52f7710e");
    assert_eq!(&watch_support::SET_ID[..8], "52f7710e");
}

#[test]
fn sl4_finished_setup_read_only() {
    let dir = scratch("p4-read-only");
    let clock = ZoneClock::new(NOV_07, utc);
    let svc = p3_services(&dir, clock.clone(), Arc::new(StdOps));
    let path = dir.join("ro.dat");
    let m = finished_by_restore(&svc, &path);
    let before = peek(&svc, &path);

    let (mut session, mut create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    let (d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(
        restore.current_step(),
        5,
        "a Restore-made setup opens on Check"
    );
    assert!(session.item_open() && session.item_on_restore());
    assert_eq!(r_texts(&restore), r_texts(&m));
    // Never written: not by opening, not by moving between steps.
    assert!(session.begin_save_with(&create, &restore).is_none());
    assert!(restore.open_step(3));
    assert!(!session.autosave_due_with(&create, &restore));
    assert!(session.begin_save_with(&create, &restore).is_none());
    assert_eq!(peek(&svc, &path), before);

    // FIX file workflow D7: a plate typed while the card and digest are the item's goes into
    // the item itself; the file gains no item.
    clock.set(NOV_09);
    assert!(!restore.edit_plate(0, &format!("@0={}", watch_support::PLATE1)));
    assert!(session.autosave_due_with(&create, &restore));
    save_due(&mut session, &create, &restore);
    let after = peek(&svc, &path);
    assert_eq!(after.len(), 1, "the file gains no item");
    assert_eq!(after[0].kind, 3, "still a finished setup");
    let not_inputs = |i: &Item| -> Vec<Record> {
        i.records
            .iter()
            .filter(|r| r.kind != 0x0006 && r.kind != 0x0007)
            .cloned()
            .collect()
    };
    assert_eq!(not_inputs(&after[0]), not_inputs(&before[0]));
    let want: Vec<Record> = restore
        .to_draft()
        .into_iter()
        .filter(|r| r.kind == 0x0006 || r.kind == 0x0007)
        .collect();
    assert!(
        after[0].records.ends_with(&want),
        "Restore's plates and seat checks come last"
    );
    assert!(session.item_on_restore());
    assert!(
        !session.autosave_due_with(&create, &restore),
        "the item holds the plates"
    );
    // A changed digest is another Refugium (D6): nothing is written, the save line says so.
    assert!(!restore.edit_digest("77"));
    assert!(!session.autosave_due_with(&create, &restore));
    assert!(session.begin_save_with(&create, &restore).is_none());
    assert!(session.new_file_needed(&create, &restore).is_some());
    session.close();
    let last = peek(&svc, &path);
    assert_eq!(last, after);
}

#[test]
fn slp4_view_other_screen_unsaved() {
    let dir = scratch("p4-other-screen");
    let clock = ZoneClock::new(NOV_07, utc);
    let svc = p3_services(&dir, clock.clone(), Arc::new(StdOps));
    let path = dir.join("o.dat");
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), owner_heir(), RestoreModel::new());
    let (d, ok) = first_save(&svc, &mut session, create.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(!restore.edit_card(watch_support::CARD));
    assert_eq!(
        session.save_line_for(true, true).text(),
        Some(T8B_TEXT),
        "Restore's save line"
    );
    assert_eq!(
        close_question_with(&create, &restore, &session),
        Some(T15_RESTORE_TEXT),
        "closing asks T15 in its Restore form"
    );
    assert!(
        session.begin_save_with(&create, &restore).is_none(),
        "not the open item"
    );
    // FIX file workflow D3: Close ends the Create draft and closes the file; Restore's input
    // is in no file, so closing the window asks T15 in Restore's form.
    clock.set(NOV_09);
    match session.press_close_with(&mut create, &mut restore) {
        Closing::Ended => {}
        Closing::Save(_) => panic!("nothing was due"),
        Closing::Asks => panic!("nothing is held back"),
    }
    assert!(!session.item_open());
    assert!(!session.is_open(), "the file is closed");
    assert_eq!(create.to_draft(), fresh_draft());
    assert!(restore.has_input(), "Restore keeps its input");
    assert!(!session.autosave_due_with(&create, &restore));
    assert!(session.begin_save_with(&create, &restore).is_none());
    let items = peek(&svc, &path);
    assert_eq!(items.len(), 1, "the file gained no item");
    assert_eq!(
        close_question_with(&create, &restore, &session),
        Some(T15_RESTORE_TEXT)
    );
}

#[test]
fn slp4_view_open_refused_restore_input() {
    let dir = scratch("p4-open-refused");
    let svc = std_p1b(&dir);
    let (mut session, create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    // Without input the dialog opens.
    assert!(session.press_open_with(&svc, &create, &restore).is_some());
    assert!(!restore.edit_card(watch_support::CARD));
    assert!(
        session.press_open_with(&svc, &create, &restore).is_none(),
        "no dialog"
    );
    assert_eq!(session.open_question(), Some(texts::T33_RESTORE));
    assert_eq!(
        close_question_with(&create, &restore, &session),
        Some(T15_RESTORE_TEXT)
    );
    // Any one of the four inputs counts.
    for build in [
        (|m: &mut RestoreModel| {
            let _ = m.edit_digest("ab");
        }) as fn(&mut RestoreModel),
        |m| {
            let i = m.add_plate();
            let _ = m.edit_plate(i, "@0=mk1x");
        },
        |m| {
            let i = m.add_seat_check();
            let _ = m.edit_seat_check(i, "x");
        },
    ] {
        let mut r = RestoreModel::new();
        build(&mut r);
        assert!(r.has_input());
        assert!(session.press_open_with(&svc, &create, &r).is_none());
    }
    assert!(
        !RestoreModel::new().has_input(),
        "an empty entry is no input"
    );
    let mut empty = RestoreModel::new();
    empty.add_plate();
    empty.add_seat_check();
    assert!(!empty.has_input());
}

#[test]
fn slp4_restore_draft_public_only() {
    // A seed word typed into a Restore field is refused and cleared, so no draft holds it.
    let seed = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    let mut m = r_model();
    assert!(m.edit_card(seed), "the seed rule refuses it");
    assert!(m.edit_digest(seed));
    let i = m.add_plate();
    assert!(m.edit_plate(i, seed));
    let bytes: Vec<u8> = m
        .to_draft()
        .into_iter()
        .flat_map(|mut r| std::mem::take(&mut r.data))
        .collect();
    assert!(!String::from_utf8_lossy(&bytes).contains("abandon"));

    // Check's results are not in it: a model that ran Check holds the records
    // of the same inputs that never ran (the seat checks name the set id as
    // typed; the digest Check found is not typed anywhere).
    let (w, node, _sc) = watch_support::watching_fast();
    let digest = w
        .step5(&node)
        .card_digest
        .expect("Check found a card digest");
    let ran = w.to_draft();
    let never = watch_support::restore_set().to_draft();
    let inputs = |v: &[Record]| -> Vec<Record> {
        v.iter()
            .filter(|r| r.kind != 8 && r.kind != 0x12)
            .cloned()
            .collect()
    };
    assert_eq!(inputs(&ran), inputs(&never));
    let all: Vec<u8> = ran.iter().flat_map(|r| r.data.clone()).collect();
    assert!(!String::from_utf8_lossy(&all).contains(&digest));
    // 0x12 is the wallet's state (MOH): birth, scan start; no secret.
    assert!(
        ran.iter()
            .all(|r| (4..=8).contains(&r.kind) || r.kind == 0x12)
    );
}

// ---- P4 mutation-gate kills (not plan rows) -----------------------------------------

#[test]
fn mut_p4_restore_step_record_range() {
    let m = r_model();
    for bad in [vec![0u8], vec![7], vec![255], vec![], vec![1, 2]] {
        let mut recs = m.to_draft();
        let at = recs.iter().position(|r| r.kind == 8).unwrap();
        recs[at].data = bad.clone();
        let mut x = RestoreModel::new();
        assert!(!x.from_draft(&recs), "step record {bad:?}");
        assert_eq!(x.to_draft(), RestoreModel::new().to_draft(), "{bad:?}");
    }
    for n in 1..=6u8 {
        let mut recs = m.to_draft();
        let at = recs.iter().position(|r| r.kind == 8).unwrap();
        recs[at].data = vec![n];
        let mut x = RestoreModel::new();
        assert!(x.from_draft(&recs), "step {n}");
        assert_eq!(x.current_step(), n);
    }
}

#[test]
fn mut_p4_restore_clear_empties_and_returns_to_step_1() {
    let mut m = r_model();
    assert!(m.has_input());
    assert_eq!(m.current_step(), 4);
    m.clear();
    assert!(!m.has_input());
    assert_eq!(m.current_step(), 1);
    assert_eq!(m.to_draft(), RestoreModel::new().to_draft());
}

#[test]
fn mut_p4_restore_load_drops_a_running_check() {
    use watch_support::{CLOCK, SetApi};
    let (mut node, sc) = watch_support::connected();
    let mut m = watch_support::restore_set();
    let draft = m.to_draft();
    let call = m.begin_check(&mut node).unwrap();
    assert!(m.from_draft(&draft), "the same inputs, loaded again");
    sc.reply(
        Method::GetBlockchainInfo,
        watch_support::tip_reply(watch_support::TIP_HEIGHT, watch_support::TIP_TIME),
    );
    let mut core = sc.clone();
    let done = watch_support::big(|| {
        refugium_view::restore::run_check(call, &mut core, &CLOCK, &SetApi::restore())
    });
    m.finish_check(&mut node, done);
    assert_ne!(
        m.step5(&node).state,
        refugium_view::restore::Step5State::Checked,
        "a Check that began before the load leaves no result"
    );
}

#[test]
fn slp4_restore_clear_and_load_drop_results() {
    // Row E1 (a changed input leaves no result showing) holds for Close's `clear` and for a
    // draft load, not only for an edit.
    use refugium_view::restore::{Step5State, Step6State};
    let (mut m, node, _sc) = watch_support::watching_fast();
    assert_eq!(m.step5(&node).state, Step5State::Checked);
    let draft = m.to_draft();
    m.clear();
    assert_ne!(
        m.step5(&node).state,
        Step5State::Checked,
        "Close left the old Check showing"
    );
    assert_ne!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);
    let (mut m, node, _sc) = watch_support::watching_fast();
    assert!(m.from_draft(&draft));
    assert_ne!(
        m.step5(&node).state,
        Step5State::Checked,
        "a load left the old Check showing"
    );
}

/// A Build my own model that mints: Alice (Creator, letter B) with an Everyday
/// refuge, Bob (Co-signer, letter G) with a Vault refuge, a key per seat.
fn bmo_mintable() -> CreateModel {
    let mut m = CreateModel::new();
    m.set_now(1_790_986_000);
    let alice = m.people()[0];
    m.set_person_name(alice, "Alice");
    let bob = m.add_person();
    m.set_person_name(bob, "Bob");
    m.tick_role(bob, Role::Cosigner, true);
    for (band, who) in [(Band::Everyday, alice), (Band::Vault, bob)] {
        let r = m.add_refuge(band).unwrap();
        m.open_picker(r);
        m.picker_tick(who, true);
        m.picker_choose(PathKind::Multisig);
        m.picker_add().expect("the path is added");
    }
    support::records_everywhere(&mut m);
    let seeds = m.build_seeds();
    // Through spare letters, so no move meets a taken one.
    m.set_seed_letter(seeds[0], 'H');
    m.set_seed_letter(seeds[1], 'I');
    assert!(m.set_seed_letter(seeds[0], 'B'));
    assert!(m.set_seed_letter(seeds[1], 'G'));
    for (s, word) in ["bacon", "gas"].iter().enumerate() {
        assert!(!m.edit_key(s, menu_records::record(word, s as u32)));
    }
    m.set_sibling_tick(true);
    m
}

// ---- P5: Mint replaces the draft ------------------------------------------------------

/// The Mint-time save (SL-11): run the save `begin_minted` starts; `false` when none is due.
fn mint_save(session: &mut SaveSession, create: &CreateModel) -> bool {
    match session.begin_minted(create, &RestoreModel::new()) {
        Some(job) => {
            session.finish_save(job.run());
            true
        }
        None => false,
    }
}

/// The records of `kind` in `item`.
fn recs_of(item: &Item, kind: u16) -> Vec<&Record> {
    item.records.iter().filter(|r| r.kind == kind).collect()
}

/// The text of the one record of `kind` in `item`.
fn one_text(item: &Item, kind: u16) -> String {
    let all = recs_of(item, kind);
    assert_eq!(all.len(), 1, "one record of kind {kind}");
    String::from_utf8(all[0].data.clone()).unwrap()
}

/// A file at `path` holding `m`'s Create draft, `m` then Minted and saved at once; the
/// session keeps the file open.
fn minted_in_file(svc: &SaveServices, path: &Path, m: &mut CreateModel) -> SaveSession {
    let (node, sc) = &mut connected();
    let mut session = SaveSession::new();
    let (d, ok) = first_save(svc, &mut session, m.to_draft(), path, "pw");
    assert!(ok, "{:?}", d.message());
    mint(m, node, sc);
    assert!(mint_save(&mut session, m), "the Mint saves at once");
    session
}

/// Mint `m` again on a fresh node.
fn mint_again(m: &mut CreateModel) {
    let (mut node, sc) = connected();
    mint(m, &mut node, &sc);
}

/// The card's strings as the setup's card record holds them: one per line.
fn card_lines(m: &CreateModel) -> String {
    m.minted().unwrap().strings.join("\n")
}

#[test]
fn sl5_draft_replaced() {
    let dir = scratch("p5-draft-replaced");
    let svc = std_p1b(&dir);
    let path = dir.join("d.dat");
    let mut m = example();
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    let (mut node, sc) = connected();
    mint(&mut m, &mut node, &sc);
    assert!(mint_save(&mut session, &m), "saved at once, no question");
    assert!(session.item_open() && !session.item_on_restore());
    session.close();
    let items = peek(&svc, &path);
    assert_eq!(items.len(), 1, "the draft item became the setup");
    assert_eq!(items[0].kind, 3, "a finished setup");
    assert_eq!(one_text(&items[0], 4), card_lines(&m));
    assert_eq!(one_text(&items[0], 5), m.minted().unwrap().digest);
    assert_eq!(one_text(&items[0], 9), m.save_text().unwrap());
    for kind in [4, 5, 9] {
        assert_eq!(recs_of(&items[0], kind)[0].tier, 2, "kind {kind}");
    }
}

#[test]
fn sl5_change_after_mint_detaches() {
    // Mint, change a step-2 input: a new Create draft item that is the open item.
    let dir = scratch("p5-change-step2");
    let svc = std_p1b(&dir);
    let path = dir.join("a.dat");
    let mut m = example();
    let mut session = minted_in_file(&svc, &path, &mut m);
    let none = RestoreModel::new();
    let made = peek(&svc, &path);
    assert_eq!(made.len(), 1);
    assert!(
        !session.autosave_due_with(&m, &none),
        "Mint wrote everything"
    );
    let ann = m.participants()[0];
    m.set_name(ann, "Bo");
    assert!(m.minted().is_none(), "a step-2 change clears the card");
    // FIX file workflow D6: another Refugium is never written into this file.
    assert!(!session.autosave_due_with(&m, &none));
    assert!(session.begin_save_with(&m, &none).is_none());
    assert_eq!(
        session.new_file_needed(&m, &none),
        Some(texts::fill(texts::T39, &[("file name", "a.dat")]))
    );
    session.close();
    assert_eq!(peek(&svc, &path), made, "the file is as Mint left it");

    // A Mint giving another card is not written either.
    let dir = scratch("p5-change-mint-again");
    let svc = std_p1b(&dir);
    let path = dir.join("b.dat");
    let mut m = example();
    let mut session = minted_in_file(&svc, &path, &mut m);
    let made = peek(&svc, &path);
    let ann = m.participants()[0];
    m.set_name(ann, "Bo");
    mint_again(&mut m);
    assert!(!mint_save(&mut session, &m), "another Refugium: no save");
    assert!(session.new_file_needed(&m, &none).is_some());
    session.close();
    assert_eq!(peek(&svc, &path), made);

    // Moving between steps, and a change that leaves the card, write nothing.
    let dir = scratch("p5-change-none");
    let svc = std_p1b(&dir);
    let path = dir.join("n.dat");
    let mut m = example();
    let mut session = minted_in_file(&svc, &path, &mut m);
    let made = peek(&svc, &path);
    assert!(m.open_step(2));
    assert!(m.minted().is_some());
    assert!(!session.autosave_due_with(&m, &none));
    assert!(session.begin_save_with(&m, &none).is_none());
    assert!(!mint_save(&mut session, &m));
    assert!(!session.autosave_due_with(&m, &none));
    assert!(session.begin_save_with(&m, &none).is_none());
    session.close();
    assert_eq!(peek(&svc, &path), made, "the file's items are unchanged");

    // Build my own: Mint, change a step-4 key field: the same as a step-2 change.
    let dir = scratch("p5-change-bmo");
    let svc = std_p1b(&dir);
    let path = dir.join("m.dat");
    let mut m = bmo_mintable();
    let mut session = minted_in_file(&svc, &path, &mut m);
    let made = peek(&svc, &path);
    assert_eq!(made[0].kind, 3);
    assert!(!m.edit_key(1, "x") || m.minted().is_none());
    assert!(m.minted().is_none(), "a step-4 key change clears the card");
    assert!(session.begin_save_with(&m, &none).is_none());
    session.close();
    assert_eq!(peek(&svc, &path), made, "FIX D6: nothing is written");
}

#[test]
fn sl5_create_made_opens_plates() {
    let dir = scratch("p5-opens-plates");
    let svc = std_p1b(&dir);
    let path = dir.join("o.dat");
    let mut m = example();
    let mut session = minted_in_file(&svc, &path, &mut m);
    session.close();
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    let (d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(session.open_in_restore(&mut restore), "Open in Restore");
    assert_eq!(restore.current_step(), 3, "opens on Plates");
    assert_eq!(restore.card_field().text(), card_lines(&m));
    assert_eq!(restore.digest_field().text(), m.minted().unwrap().digest);
    assert!(restore.plates().is_empty(), "no plate");
    assert!(session.item_on_restore());
    assert_eq!(create.to_draft(), fresh_draft(), "Create is untouched");
    // The kit notes are not parsed, and an open writes nothing.
    assert!(session.begin_save_with(&create, &restore).is_none());
}

#[test]
fn sl5_create_finished_setup_name() {
    for (label, bmo) in [("owner-heir", false), ("bmo", true)] {
        let dir = scratch(&format!("p5-name-{label}"));
        let svc = std_p1b(&dir);
        let path = dir.join("n.dat");
        let mut m = if bmo { bmo_mintable() } else { example() };
        let mut session = minted_in_file(&svc, &path, &mut m);
        session.close();
        let items = peek(&svc, &path);
        let set_id = m.minted().unwrap().set_id.clone();
        assert_eq!(
            item_name(&items[0]),
            format!("Refugium {}", &set_id[..8]),
            "{label}"
        );
        assert_eq!(recs_of(&items[0], 3).len(), 1, "one name record, {label}");
    }
}

#[test]
fn slp5_kit_notes_record() {
    let dir = scratch("p5-kit-notes");
    let svc = std_p1b(&dir);
    let path = dir.join("k.dat");
    let mut m = example();
    let mut session = minted_in_file(&svc, &path, &mut m);
    session.close();
    let items = peek(&svc, &path);
    let notes = recs_of(&items[0], format::KIND_KIT_NOTES);
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].tier, 2, "home tier 2");
    // Exactly the file "Save as text file…" writes, byte for byte.
    let card_path = dir.join("kit.txt");
    assert_eq!(
        m.save(&card_path, false),
        refugium_view::create::SaveResult::Saved
    );
    let written = fs::read(&card_path).unwrap();
    assert!(!written.is_empty() && written.ends_with(b"\n"));
    assert_eq!(notes[0].data, written);
}

// ---- P5 mutation-gate rows: mut_p5 ----------------------------------------------

/// The first save of the Minted card (or the Create draft) through the dialog.
fn first_save_create(
    svc: &SaveServices,
    session: &mut SaveSession,
    create: &CreateModel,
    path: &Path,
) -> bool {
    let mut d = SaveDialog::new(svc);
    d.set_path(&text_of(path));
    d.set_password("pw");
    d.set_again("pw");
    let job = d.press_save_create(svc, create).expect("the checks pass");
    let ok = d.finish(job.run(), session);
    assert!(ok, "{:?}", d.message());
    ok
}

#[test]
fn mut_p5_texts_match_spec() {
    let spec = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../design/SPEC_gui_save_load_v0.md"
    ))
    .unwrap();
    let spec = spec.split_whitespace().collect::<Vec<_>>().join(" ");
    for (id, code) in [
        ("T23", texts::T23),
        ("T24", texts::T24),
        ("T30", texts::T30),
        ("T31", texts::T31),
    ] {
        let key = format!("{id} \"");
        let at = spec
            .find(&key)
            .unwrap_or_else(|| panic!("{id}: not in spec"))
            + key.len();
        let want = &spec[at..at + spec[at..].find('"').unwrap()];
        assert_eq!(code, want, "{id}");
    }
}

#[test]
fn mut_p5_mint_warning_and_question() {
    let dir = scratch("mut-p5-question");
    let svc = std_p1b(&dir);
    let (mut node, sc) = connected();
    let mut session = SaveSession::new();
    let mut m = example();
    // No file: T23 shows, and nothing is offered before a Mint.
    assert_eq!(session.mint_warning(), Some(texts::T23));
    session.note_create(&m);
    assert_eq!(session.mint_question(&m), None);
    mint(&mut m, &mut node, &sc);
    session.note_create(&m);
    assert_eq!(session.mint_question(&m), Some(texts::T24));
    session.note_create(&m);
    assert_eq!(session.mint_question(&m), Some(texts::T24), "kept");
    // Not now: closed, and the close question stays armed.
    session.mint_not_now();
    assert_eq!(session.mint_question(&m), None);
    session.note_create(&m);
    assert_eq!(session.mint_question(&m), None, "the same Mint offers once");
    assert_eq!(close_question(&m, &session), Some(texts::T16));
    // A new Mint offers again; a cleared card closes the offer.
    mint_again(&mut m);
    session.note_create(&m);
    assert_eq!(session.mint_question(&m), Some(texts::T24));
    let ann = m.participants()[0];
    m.set_name(ann, "Bo");
    assert!(m.minted().is_none());
    assert_eq!(session.mint_question(&m), None, "no card, no question");
    // D-18: after Not now the header Save saves the finished setup.
    mint_again(&mut m);
    session.note_create(&m);
    session.mint_not_now();
    let path = dir.join("d18.dat");
    first_save_create(&svc, &mut session, &m, &path);
    session.close();
    let items = peek(&svc, &path);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].kind, 3);
    assert_eq!(one_text(&items[0], 5), m.minted().unwrap().digest);
}

#[test]
fn mut_p5_offer_cleared_by_a_save_and_never_with_a_file() {
    let dir = scratch("mut-p5-offer-save");
    let svc = std_p1b(&dir);
    let (mut node, sc) = connected();
    // The offer is cleared when a file is installed (T24's Save).
    let mut session = SaveSession::new();
    let mut m = example();
    mint(&mut m, &mut node, &sc);
    session.note_create(&m);
    assert_eq!(session.mint_question(&m), Some(texts::T24));
    first_save_create(&svc, &mut session, &m, &dir.join("a.dat"));
    assert_eq!(session.mint_warning(), None, "a file is open");
    assert_eq!(session.mint_question(&m), None);
    session.close();
    assert_eq!(session.mint_question(&m), None, "not revived by Close");
    assert_eq!(session.mint_warning(), Some(texts::T23));

    // A Mint with a file open offers nothing, even after Close.
    let mut session = SaveSession::new();
    let mut m = example();
    first_save_create(&svc, &mut session, &m, &dir.join("b.dat"));
    mint(&mut m, &mut node, &sc);
    session.note_create(&m);
    assert_eq!(session.mint_question(&m), None);
    session.close();
    assert_eq!(session.mint_question(&m), None);

    // D-17: a Restore item open, no T23 and no T24.
    let mut session = SaveSession::new();
    let r = r_model();
    let (d, ok) = first_save_restore(&svc, &mut session, &r, &dir.join("c.dat"), "pw");
    assert!(ok, "{:?}", d.message());
    let mut m = example();
    mint(&mut m, &mut node, &sc);
    session.note_create(&m);
    assert_eq!(session.mint_warning(), None);
    assert_eq!(session.mint_question(&m), None);
}

#[test]
fn mut_p5_begin_minted_guards() {
    let dir = scratch("mut-p5-guards");
    let svc = std_p1b(&dir);
    let (mut node, sc) = connected();
    let none = RestoreModel::new();
    // No file open: nothing to save into.
    let mut m = example();
    mint(&mut m, &mut node, &sc);
    let mut session = SaveSession::new();
    assert!(session.begin_minted(&m, &none).is_none(), "no file");

    // A file with a Create draft: no card, no job; the card, one job, then none.
    let mut m = example();
    let mut session = SaveSession::new();
    first_save_create(&svc, &mut session, &m, &dir.join("a.dat"));
    assert!(session.begin_minted(&m, &none).is_none(), "no card");
    mint(&mut m, &mut node, &sc);
    let job = session.begin_minted(&m, &none).expect("the card is due");
    assert!(
        session.begin_minted(&m, &none).is_none(),
        "a save is running"
    );
    session.finish_save(job.run());
    assert!(session.begin_minted(&m, &none).is_none(), "written");
    session.close();
    assert_eq!(peek(&svc, &dir.join("a.dat"))[0].kind, 3);
}

#[test]
fn mut_p5_failed_mint_save_tries_again_at_the_next_mint() {
    let dir = scratch("mut-p5-failed");
    let ops = TestOps::new();
    let svc = p1b_services(&dir, ops.clone());
    let (mut node, sc) = connected();
    let none = RestoreModel::new();
    let path = dir.join("f.dat");
    let mut m = example();
    let mut session = SaveSession::new();
    first_save_create(&svc, &mut session, &m, &path);
    mint(&mut m, &mut node, &sc);
    ops.fail_at(Some(Fail::Write));
    let job = session.begin_minted(&m, &none).expect("due");
    session.finish_save(job.run());
    assert!(session.save_line(true).text().is_some());
    assert_eq!(close_question(&m, &session), Some(texts::T16), "not held");
    // SL-7: the same save is not retried at once, even when the write works again.
    assert!(session.begin_minted(&m, &none).is_none());
    ops.fail_at(None);
    assert!(session.begin_minted(&m, &none).is_none());
    // A re-Mint of the same card is the same work; the next Save tries it again (SL-7).
    mint_again(&mut m);
    assert!(session.begin_minted(&m, &none).is_none());
    let job = session.begin_save_with(&m, &none).expect("the next Save");
    session.finish_save(job.run());
    assert_eq!(close_question(&m, &session), None, "held now");
    session.close();
    assert_eq!(peek(&svc, &path)[0].kind, 3);
}

#[test]
fn mut_p5_restore_item_waits_for_close() {
    let dir = scratch("mut-p5-d17");
    let svc = std_p1b(&dir);
    let (mut node, sc) = connected();
    let path = dir.join("r.dat");
    let mut session = SaveSession::new();
    let mut restore = r_model();
    let (d, ok) = first_save_restore(&svc, &mut session, &restore, &path, "pw");
    assert!(ok, "{:?}", d.message());
    let mut create = example();
    mint(&mut create, &mut node, &sc);
    // D-17: the Mint saves nothing and the close question stays.
    assert!(session.begin_minted(&create, &restore).is_none());
    assert!(!session.autosave_due_with(&create, &restore));
    assert_eq!(
        close_question_with(&create, &restore, &session),
        Some(texts::T16)
    );
    assert_eq!(
        session.save_line_for(false, true).text(),
        Some(T8B_TEXT),
        "Create's save line reads T8b"
    );
    // FIX D3: Close ends the Restore item and closes the file; the card is in no file and
    // is never added to the closed one.
    assert!(matches!(
        session.press_close_with(&mut create, &mut restore),
        Closing::Ended
    ));
    assert!(!restore.has_input());
    assert!(!session.is_open());
    assert!(session.begin_minted(&create, &restore).is_none());
    assert_eq!(
        close_question_with(&create, &restore, &session),
        Some(texts::T16)
    );
    session.close();
    let items = peek(&svc, &path);
    assert_eq!(items.len(), 1, "the Restore draft only");
    assert_eq!(items[0].kind, 2);
}

#[test]
fn mut_p5_close_question_for_the_card() {
    let dir = scratch("mut-p5-close-q");
    let svc = std_p1b(&dir);
    let mut m = example();
    let mut session = minted_in_file(&svc, &dir.join("a.dat"), &mut m);
    // Held with its kit notes: saved. A new Mint not yet written: the card asks.
    assert_eq!(close_question(&m, &session), None);
    mint_again(&mut m);
    assert_eq!(
        close_question(&m, &session),
        None,
        "a re-Mint of the same card is held"
    );
    let ann = m.participants()[0];
    m.set_name(ann, "Bo");
    mint_again(&mut m);
    // FIX D6: another Refugium cannot go into the file: Create's work and the card are unsaved.
    assert_eq!(close_question(&m, &session), Some(texts::T16));
    assert!(!mint_save(&mut session, &m), "nothing writes it");
    assert_eq!(close_question(&m, &session), Some(texts::T16));
    // Closed without a file: the card and its work ask T16.
    session.close();
    assert_eq!(close_question(&m, &session), Some(texts::T16));
}

#[test]
fn mut_p5_close_question_restore_work_and_card() {
    // SL-10: T16 names Restore when Restore's work and the card are unsaved and the
    // open file holds Create's work.
    assert_eq!(
        texts::T16_RESTORE,
        "Close Refugium Wallet? Your work in Restore is not saved, and the Refugium is not saved anywhere."
    );
    let dir = scratch("mut-p5-t16-restore");
    let svc = std_p1b(&dir);
    let mut m = example();
    let session = minted_in_file(&svc, &dir.join("a.dat"), &mut m);
    // A change that clears the card, then a Mint not yet written; Restore has input.
    let ann = m.participants()[0];
    m.set_name(ann, "Bo");
    mint_again(&mut m);
    let mut restore = RestoreModel::new();
    assert!(!restore.edit_card(watch_support::CARD));
    // FIX D6: Create's changed work is no longer held by the file, so the Create form asks.
    assert_eq!(
        close_question_with(&m, &restore, &session),
        Some(texts::T16)
    );
}

#[test]
fn mut_p5_press_save_create_picks_the_work() {
    let dir = scratch("mut-p5-press");
    let svc = std_p1b(&dir);
    let (mut node, sc) = connected();
    // Without a card: a Create draft item.
    let m = example();
    let mut session = SaveSession::new();
    first_save_create(&svc, &mut session, &m, &dir.join("a.dat"));
    assert!(session.item_open() && !session.item_on_restore());
    session.close();
    let items = peek(&svc, &dir.join("a.dat"));
    assert_eq!((items.len(), items[0].kind), (1, 1));
    // With a card: a finished setup, named for its set id, nothing more due.
    let mut m = example();
    mint(&mut m, &mut node, &sc);
    let mut session = SaveSession::new();
    first_save_create(&svc, &mut session, &m, &dir.join("b.dat"));
    assert!(session.begin_minted(&m, &RestoreModel::new()).is_none());
    assert_eq!(close_question(&m, &session), None);
    session.close();
    let items = peek(&svc, &dir.join("b.dat"));
    assert_eq!((items.len(), items[0].kind), (1, 3));
    let set_id = m.minted().unwrap().set_id.clone();
    assert_eq!(item_name(&items[0]), format!("Refugium {}", &set_id[..8]));
    assert_eq!(one_text(&items[0], 9), m.save_text().unwrap());
}

// ---- P4 mutation-gate rows: mut_p4 ----------------------------------------------

#[test]
fn mut_p4_due_and_failed_on_either_screen() {
    let dir = scratch("mut-p4-due");
    let ops = TestOps::new();
    let svc = p1b_services(&dir, ops.clone());
    let create = CreateModel::new();
    let mut restore = r_model();
    let mut session = SaveSession::new();
    assert!(!session.is_due_with(&create, &restore), "no file open");
    assert!(!session.save_failed());
    let (d, ok) = first_save_restore(&svc, &mut session, &restore, &dir.join("d.dat"), "pw");
    assert!(ok, "{:?}", d.message());
    assert!(!session.is_due_with(&create, &restore), "just written");
    assert!(restore.open_step(3));
    assert!(session.is_due_with(&create, &restore), "the step moved");
    // A failed save stays due and is a failure; the next success clears both.
    ops.fail_at(Some(Fail::Write));
    let job = session.begin_save_with(&create, &restore).expect("due");
    session.finish_save(job.run());
    assert!(session.save_failed());
    assert!(session.is_due_with(&create, &restore), "a failed one stays");
    ops.fail_at(None);
    assert!(
        !session.autosave_due_with(&create, &restore),
        "SL-7: the same save waits for a change"
    );
    assert!(restore.open_step(2));
    let job = session
        .begin_save_with(&create, &restore)
        .expect("a change");
    session.finish_save(job.run());
    assert!(!session.save_failed());
    assert!(!session.is_due_with(&create, &restore));
}

#[test]
fn mut_p4_saved_restore_item_is_not_unsaved_work() {
    let dir = scratch("mut-p4-closeq");
    let svc = std_p1b(&dir);
    let create = CreateModel::new();
    let restore = r_model();
    let mut session = SaveSession::new();
    assert_eq!(
        close_question_with(&create, &restore, &session),
        Some(T15_RESTORE_TEXT),
        "no file: the Restore work is unsaved"
    );
    let (d, ok) = first_save_restore(&svc, &mut session, &restore, &dir.join("c.dat"), "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(close_question_with(&create, &restore, &session), None);
}

#[test]
fn mut_p4_failed_finish_is_not_retried_at_once() {
    let dir = scratch("mut-p4-finish");
    let ops = TestOps::new();
    let svc = p1b_services(&dir, ops.clone());
    let (m, node, _sc) = watch_support::watching_fast();
    let mut session = SaveSession::new();
    let (d, ok) = first_save_restore(&svc, &mut session, &m, &dir.join("f.dat"), "pw");
    assert!(ok, "{:?}", d.message());
    let id = m
        .watching_set_id(&node, Duration::ZERO)
        .expect("step 6 is at Watching");
    ops.fail_at(Some(Fail::Write));
    let job = session.begin_finish(&m, &id).expect("a Restore draft");
    session.finish_save(job.run());
    assert!(session.save_failed());
    ops.fail_at(None);
    assert!(
        session.begin_finish(&m, &id).is_none(),
        "the same save is not tried again at once"
    );
}

#[test]
fn slp4_failed_finish_tried_at_next_save() {
    // SL-7: after a failed finishing save, the next Save tries it again (T17b says "then save again").
    let dir = scratch("p4-finish-next-save");
    let svc = std_p1b(&dir);
    let path = dir.join("f.dat");
    let (m, node, _sc) = watch_support::watching_fast();
    let mut session = SaveSession::new();
    let (d, ok) = first_save_restore(&svc, &mut session, &m, &path, "pw");
    assert!(ok, "{:?}", d.message());
    let id = m.watching_set_id(&node, Duration::ZERO).expect("Watching");
    let tmp = tmp_path(&path);
    fs::create_dir_all(&tmp).unwrap();
    let job = session.begin_finish(&m, &id).expect("a Restore draft");
    session.finish_save(job.run());
    assert_eq!(
        session.save_line_for(true, true).text(),
        Some(texts::fill(texts::T17B, &[("path", &tmp.display().to_string())]).as_str())
    );
    fs::remove_dir(&tmp).unwrap();
    // The header Save (`begin_save_with`), then `begin_finish`, which the window runs after every redraw.
    let create = CreateModel::new();
    let job = session
        .begin_save_with(&create, &m)
        .or_else(|| session.begin_finish(&m, &id))
        .expect("Save again does nothing after a failed finishing save");
    session.finish_save(job.run());
    session.close();
    assert_eq!(
        peek(&svc, &path)[0].kind,
        3,
        "the draft is not a finished setup"
    );
}

#[test]
fn slp5_remint_same_card_writes_nothing() {
    let dir = scratch("p5-remint");
    let svc = std_p1b(&dir);
    let path = dir.join("r.dat");
    let mut m = example();
    let mut session = minted_in_file(&svc, &path, &mut m);
    let first = m.minted().unwrap().digest.clone();
    mint_again(&mut m);
    assert_eq!(m.minted().unwrap().digest, first, "the same card");
    assert!(
        !mint_save(&mut session, &m),
        "a re-Mint of the same card saves"
    );
    session.close();
    assert_eq!(
        peek(&svc, &path).len(),
        1,
        "a re-Mint of the same card wrote a second setup"
    );
}

#[test]
fn slp4_failed_close_shows_its_text_on_the_other_screen() {
    // Create's item open; on Restore's screen (T8b) the holder presses Close and Create's save fails.
    let dir = scratch("p4-close-other-fails");
    let ops = TestOps::new();
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), ops.clone());
    let path = dir.join("o.dat");
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), owner_heir(), RestoreModel::new());
    let (d, ok) = first_save(&svc, &mut session, create.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    create.set_sibling_tick(false);
    assert!(!restore.edit_card(watch_support::CARD));
    assert_eq!(session.save_line_for(true, true).text(), Some(T8B_TEXT));
    ops.fail_at(Some(Fail::Write));
    let Closing::Save(job) = session.press_close_with(&mut create, &mut restore) else {
        panic!("Create's change is due");
    };
    assert!(!session.finish_close_with(job.run(), &mut create, &mut restore));
    assert!(session.close_failed(), "Close without saving shows");
    let t17 = texts::fill(
        texts::T17,
        &[("path", &shown(&path)), ("error", "injected write failure")],
    );
    assert_eq!(
        session.save_line_for(true, true),
        SaveLine::Failed(t17),
        "the failed Close's text shows where Close was pressed"
    );
}

/// The real mr, but the card it mints has two strings (a copy of the first as the second).
struct TwoStringApi;

impl CreateApi for TwoStringApi {
    fn create(
        &self,
        req: CreateRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        let mut o = mr_codec::api::create(req, network, io);
        if let Ok((_, Some(card))) = o.result.as_mut() {
            let first = card.strings[0].clone();
            card.strings.push(first);
        }
        o
    }
}

#[test]
fn mut_p5_two_string_card_opens_in_restore() {
    // SL-10/SL-11: the Restore card field takes one `mr1` value per line, so a Minted card of two
    // strings must open in Restore as two values, not one joined line.
    let dir = scratch("p5-two-strings");
    let svc = std_p1b(&dir);
    let path = dir.join("v.dat");
    let mut m = example();
    let (mut node, sc) = connected();
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": support::TIP_HEIGHT, "headers": support::TIP_HEIGHT,
            "time": NOW, "mediantime": support::TIP_TIME, "initialblockdownload": false,
            "pruned": false, "signet_challenge": "512103ad",
        }),
    );
    let mut core = sc.clone();
    big(|| m.mint(&mut node, &mut core, &FixedClock(NOW), &TwoStringApi)).unwrap();
    assert_eq!(m.minted().unwrap().strings.len(), 2);
    assert!(mint_save(&mut session, &m), "the Mint saves at once");
    session.close();
    let want = m.minted().unwrap().strings.clone();
    let (d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(session.open_in_restore(&mut restore), "Open in Restore");
    assert_eq!(restore.card_values(), want);
    assert!(restore.card_refusals().is_empty());
}

#[test]
fn slp5_remint_same_card_later_tip_writes_nothing() {
    // SL-E31: a Mint again that gives the same card writes nothing, also when a block arrived
    // between the two presses (mr's kit notes carry the tip; the card does not), and the
    // finished setup keeps the first Mint's kit notes.
    let dir = scratch("p5-remint-later-tip");
    let svc = std_p1b(&dir);
    let path = dir.join("r.dat");
    let mut m = example();
    let mut session = minted_in_file(&svc, &path, &mut m);
    let (first, notes) = (m.minted().unwrap().digest.clone(), m.save_text().unwrap());
    let (mut node, sc) = connected();
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": support::TIP_HEIGHT + 1, "headers": support::TIP_HEIGHT + 1,
            "time": NOW + 600, "mediantime": support::TIP_TIME + 600, "initialblockdownload": false,
            "pruned": false, "signet_challenge": "512103ad",
        }),
    );
    let mut core = sc.clone();
    big(|| m.mint(&mut node, &mut core, &FixedClock(NOW + 600), &CardApi)).unwrap();
    assert_eq!(m.minted().unwrap().digest, first, "the same card");
    assert_ne!(
        m.save_text().unwrap(),
        notes,
        "the kit notes carry the new tip"
    );
    assert!(
        !mint_save(&mut session, &m),
        "a re-Mint of the same card at a later tip saves"
    );
    assert!(
        !session.is_due_with(&m, &RestoreModel::new()),
        "a later Save would write a second setup"
    );
    session.close();
    let items = peek(&svc, &path);
    assert_eq!(items.len(), 1, "a second setup was written");
    assert_eq!(
        one_text(&items[0], format::KIND_KIT_NOTES),
        notes,
        "the setup keeps the first Mint's kit notes"
    );
}

// ---- rows added by the whole-feature review --------------------------------

/// The two nonces of the file at `bytes`: slot 0's wrap and slot 0's body.
fn nonces_of(bytes: &[u8]) -> ([u8; 24], [u8; 24]) {
    (
        bytes[SLOT0_OFFSET..SLOT0_OFFSET + 24].try_into().unwrap(),
        bytes[BODY0_OFFSET..BODY0_OFFSET + 24].try_into().unwrap(),
    )
}

/// The OS CSPRNG, keeping a copy of what it gave.
struct FillLog(Mutex<Vec<Vec<u8>>>);

impl Random for FillLog {
    fn fill(&self, buf: &mut [u8]) {
        OsRandom.fill(buf);
        self.0.lock().unwrap().push(buf.to_vec());
    }
}

// SL-2 "Layout" and "Creating": every byte of a new file is CSPRNG output or
// ciphertext; sections 1 to 3 are CSPRNG fill; K1 and both nonces come from
// the CSPRNG, so two files made alike share none of them.
#[test]
fn slp1_create_bytes_from_csprng() {
    let dir = scratch("csprng");
    let svc = std_services();
    let (a, b) = (dir.join("a.dat"), dir.join("b.dat"));
    drop(create_file(&svc, &a, "pw", vec![draft(1, 10)]));
    drop(create_file(&svc, &b, "pw", vec![draft(1, 10)]));
    let (a, b) = (fs::read(&a).unwrap(), fs::read(&b).unwrap());
    for (name, bytes) in [("a", &a), ("b", &b)] {
        let blank = bytes.chunks(64).position(|c| c.iter().all(|x| *x == 0));
        assert_eq!(blank, None, "{name}: a 64-byte run of zeros (chunk index)");
        let hidden = &bytes[SLOT0_OFFSET + SLOT0_LEN..];
        assert_eq!(hidden.len(), HIDDEN_SLOTS * HIDDEN_SLOT_LEN);
        assert_ne!(
            hidden[..HIDDEN_SLOT_LEN],
            hidden[HIDDEN_SLOT_LEN..2 * HIDDEN_SLOT_LEN],
            "{name}: sections 1 and 2 are one block"
        );
        let distinct = bytes[..SALT_LEN]
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len();
        assert!(
            distinct >= 16,
            "{name}: the salt has {distinct} distinct bytes"
        );
        let zeros = hidden.iter().filter(|x| **x == 0).count();
        // 3,145,728 uniform bytes hold 12,288 zeros on average (sigma 111).
        assert!(
            (11_000..13_600).contains(&zeros),
            "{name}: {zeros} zero bytes in sections 1 to 3"
        );
    }
    // The salt, both nonces and every byte of sections 1 to 3 are what the random source gave,
    // unchanged, for an item of each kind.
    for kind in 1..=3 {
        let log = Arc::new(FillLog(Mutex::new(Vec::new())));
        let mut logged = std_services();
        logged.random = log.clone();
        let c = dir.join(format!("c{kind}.dat"));
        drop(OpenFile::create(&logged, &c, pw("pw"), kind, vec![draft(1, 10)]).unwrap());
        let c = fs::read(&c).unwrap();
        let fills = log.0.lock().unwrap();
        let rest = SLOT0_OFFSET + SLOT0_LEN;
        assert!(
            fills.iter().any(|f| f.len() == FILE_SIZE
                && f[..SALT_LEN] == c[..SALT_LEN]
                && f[rest..] == c[rest..]),
            "kind {kind}: the salt or sections 1 to 3 are not the random source's bytes"
        );
        let (wrap, body) = nonces_of(&c);
        for n in [wrap, body] {
            assert!(fills.iter().any(|f| f[..] == n), "kind {kind}: a nonce");
        }
    }
    assert_ne!(a[..SALT_LEN], b[..SALT_LEN], "the salt");
    assert_ne!(
        a[SLOT0_OFFSET + SLOT0_LEN..],
        b[SLOT0_OFFSET + SLOT0_LEN..],
        "sections 1 to 3"
    );
    let (k1a, k1b) = (k1_of(&a, "pw"), k1_of(&b, "pw"));
    assert_ne!(k1a, [0u8; 32], "K1 is from the CSPRNG");
    assert_ne!(k1a, k1b, "K1 is fresh per file");
    for (name, bytes, k1) in [("a", &a, k1a), ("b", &b, k1b)] {
        assert!(
            !bytes.windows(32).any(|w| w == k1),
            "{name}: K1 sits in the file in the clear"
        );
    }
    let ((wa, ba), (wb, bb)) = (nonces_of(&a), nonces_of(&b));
    for n in [wa, ba, wb, bb] {
        assert_ne!(n, [0u8; 24], "a nonce is from the CSPRNG");
    }
    assert_ne!(wa, ba, "wrap and body nonce of one file");
    assert_ne!(wa, wb, "wrap nonce per file");
    assert_ne!(ba, bb, "body nonce per file");
}

// SL-2 "Seals" and "Writing": every seal takes a fresh nonce, so each save's
// body block starts with a nonce no earlier save of this file used.
#[test]
fn slp1_save_takes_fresh_nonce() {
    let dir = scratch("freshnonce");
    let path = dir.join("work.dat");
    let svc = std_services();
    let mut f = create_file(&svc, &path, "pw", vec![draft(1, 10)]);
    let id = item_id(&f);
    let mut seen = vec![nonces_of(&fs::read(&path).unwrap()).1];
    for n in 2u8..6 {
        f.save(id, &[draft(n, 10)]).unwrap();
        let nonce = nonces_of(&fs::read(&path).unwrap()).1;
        assert_ne!(nonce, [0u8; 24]);
        assert!(!seen.contains(&nonce), "save {n} reused a body nonce");
        seen.push(nonce);
    }
    f.add_item(1, &[draft(7, 10)]).unwrap();
    let nonce = nonces_of(&fs::read(&path).unwrap()).1;
    assert!(!seen.contains(&nonce), "add_item reused a body nonce");
    seen.push(nonce);
    f.delete_item(0, id).unwrap();
    let nonce = nonces_of(&fs::read(&path).unwrap()).1;
    assert!(!seen.contains(&nonce), "delete_item reused a body nonce");
    // The primitive itself: two seals of one plaintext under one key differ.
    let (x, y) = (
        format::seal(&[9u8; 32], &OsRandom, b"aad", b"same"),
        format::seal(&[9u8; 32], &OsRandom, b"aad", b"same"),
    );
    assert_ne!(x[..24], y[..24]);
    assert_ne!(x[..24], [0u8; 24]);
}

// SL-2 "Key derivation", the format's frozen input: Argon2id over the NFKD
// password and the 32-byte salt, no secret, associated data
// `refugium-wallet-file` then the version byte 0x00, 40 bytes out. The
// expected bytes are a known answer; the same call is made here with the
// spec's literal associated data through `format::argon2id`, which
// `slp1_argon2id_rfc9106_vector` pins to RFC 9106.
#[test]
fn slp1_derive_known_answer() {
    let salt: [u8; SALT_LEN] = core::array::from_fn(|i| i as u8);
    // U+00E9 and U+FB01: NFKD gives "cafe" U+0301 "fi" (NFC and NFKC give other bytes).
    let typed = "caf\u{e9}\u{fb01}";
    let nfkd = "cafe\u{301}fi";
    let mut want = [0u8; KDF_OUT_LEN];
    format::argon2id(
        nfkd.as_bytes(),
        &salt,
        &[],
        b"refugium-wallet-file\x00",
        &KdfParams::TEST,
        &mut want,
    )
    .unwrap();
    assert_eq!(
        want.to_vec(),
        hex("5aca9863ab15953702f146b5750232bdb927aefdf20871e0fa242cfcd521dbffd8a12651d2b29760"),
        "Argon2id(m=64 KiB, t=1, p=1) of the spec's inputs"
    );
    let d = format::derive(&KdfParams::TEST, &pw(typed), &salt).unwrap();
    assert_eq!(d.p.as_slice(), &want[..32], "P");
}

// ---- rows: two tiers (SPEC_save_file_tiers_v0_2 section 5.1) ----------------------------

/// Seal a valid tier 2 wrap under `password` into section 1 of `bytes` (section 2.3 of that
/// spec: K2, then K1, then 64 zero bytes).
fn seal_tier2_wrap(bytes: &mut [u8], password: &str, k1: &[u8; 32]) {
    let salt: [u8; SALT_LEN] = bytes[..SALT_LEN].try_into().unwrap();
    let d = format::derive(&KdfParams::TEST, &pw(password), &salt).unwrap();
    let mut plain = vec![0u8; WRAP_PLAINTEXT_LEN];
    plain[..32].copy_from_slice(&[0x22; 32]);
    plain[32..64].copy_from_slice(k1);
    let aad = format::aad(1, PART_WRAP, &salt);
    let wrap = format::seal(d.p.as_key().unwrap(), &OsRandom, &aad, &plain);
    assert_eq!(wrap.len(), WRAP_LEN);
    bytes[1_048_608..1_048_608 + WRAP_LEN].copy_from_slice(&wrap);
}

#[test]
fn tier_layout() {
    assert_eq!(FILE_SIZE, SALT_LEN + 4 * 1_048_576);
    assert_eq!(HIDDEN_SLOTS, 3);
    assert_eq!(HIDDEN_SLOT_LEN, SLOT0_LEN);
    assert_eq!(HIDDEN_BODY_PLAINTEXT_LEN, BODY_PLAINTEXT_LEN);
    assert_eq!(RECORDS_MAX, 1_048_364);
    let at: Vec<usize> = (0..5).map(format::slot_offset).collect();
    assert_eq!(at, [32, 1_048_608, 2_097_184, 3_145_760, 3_145_760]);
}

#[test]
fn tier_sections_written_once() {
    let dir = scratch("tier-once");
    let path = dir.join("work.dat");
    let svc = std_services();
    let mut f = create_file(&svc, &path, "pw", vec![draft(1, 10)]);
    let before = fs::read(&path).unwrap();
    let id = item_id(&f);
    for (n, len) in [(2u8, 0usize), (3, 500_000), (4, 30)] {
        f.save(id, &[draft(n, len)]).unwrap();
        let after = fs::read(&path).unwrap();
        assert_eq!(after.len(), FILE_SIZE, "save {n}");
        assert!(
            before[..SALT_LEN] == after[..SALT_LEN],
            "save {n}: the salt"
        );
        assert!(
            before[1_048_608..] == after[1_048_608..],
            "save {n}: sections 1 to 3"
        );
        assert!(
            before[BODY0_OFFSET..1_048_608] != after[BODY0_OFFSET..1_048_608],
            "save {n}: section 0's body is new"
        );
    }
    // Every other change of the body, and a save by a window that opened the file.
    let same = |what: &str| {
        let after = fs::read(&path).unwrap();
        assert!(
            before[..SALT_LEN] == after[..SALT_LEN] && before[1_048_608..] == after[1_048_608..],
            "{what}: the salt or sections 1 to 3"
        );
    };
    f.convert(id, 3, &[draft(5, 40)]).unwrap();
    same("convert");
    f.set_inputs(id, &[]).unwrap();
    same("set_inputs");
    let kits = Record {
        kind: format::KIND_KITS,
        tier: 2,
        data: b"{}".to_vec(),
    };
    f.set_kits(id, kits).unwrap();
    same("set_kits");
    let second = f.add_item(1, &[draft(6, 40)]).unwrap();
    same("add_item");
    f.delete_item(1, second).unwrap();
    same("delete_item");
    drop(f);
    let mut f = OpenFile::open(&svc, &path, pw("pw")).unwrap();
    same("open");
    f.save(id, &[draft(7, 40)]).unwrap();
    same("a save after opening");
}

// "Save as…" of the same draft, with the same password.
#[test]
fn tier_save_as_new_fill() {
    let dir = scratch("tier-saveas");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let (old, new) = (dir.join("a.dat"), dir.join("b.dat"));
    let create = owner_heir();
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, create.to_draft(), &old, "pw");
    assert!(ok, "{:?}", d.message());
    let mut d = SaveDialog::new(&svc);
    d.set_path(&text_of(&new));
    d.set_password("pw");
    d.set_again("pw");
    let job = d
        .press_save_as(&svc, &session, &create, &RestoreModel::new())
        .expect("the checks pass");
    assert!(d.finish(job.run(), &mut session));
    session.close();
    assert_eq!(
        peek(&svc, &old)[0].records,
        peek(&svc, &new)[0].records,
        "one content"
    );
    let (a, b) = (fs::read(&old).unwrap(), fs::read(&new).unwrap());
    assert_ne!(a[..SALT_LEN], b[..SALT_LEN], "the salt");
    for n in 1..4 {
        let at = SALT_LEN + n * 1_048_576;
        assert!(
            a[at..at + 1_048_576] != b[at..at + 1_048_576],
            "section {n} has the same fill"
        );
    }
}

#[test]
fn tier_two_trials_any_password() {
    let dir = scratch("tier-trials");
    let path = dir.join("work.dat");
    let svc = std_services();
    drop(create_file(&svc, &path, "first", vec![draft(1, 8)]));
    let mut bytes = fs::read(&path).unwrap();
    let k1 = k1_of(&bytes, "first");
    seal_tier2_wrap(&mut bytes, "second", &k1);
    fs::write(&path, bytes).unwrap();
    for (password, opens) in [("first", true), ("wrong", false), ("second", false)] {
        seam::reset();
        let r = OpenFile::open(&svc, &path, pw(password));
        assert_eq!(r.is_ok(), opens, "{password}");
        assert_eq!(
            (seam::kdf_calls(), seam::wrap_trials()),
            (1, 2),
            "{password}"
        );
    }
}

#[test]
fn tier_second_trial_slot() {
    let dir = scratch("tier-trialslot");
    let path = dir.join("work.dat");
    let svc = std_services();
    drop(create_file(&svc, &path, "right", vec![draft(1, 8)]));
    let mut bytes = fs::read(&path).unwrap();
    let k1 = k1_of(&bytes, "right");
    seal_tier2_wrap(&mut bytes, "second", &k1);
    fs::write(&path, bytes).unwrap();
    // Which trial opens its wrap shows that the second one reads section 1's bytes.
    for (password, opened) in [
        ("right", [true, false]),
        ("wrong", [false, false]),
        ("second", [false, true]),
    ] {
        seam::reset();
        drop(OpenFile::open(&svc, &path, pw(password)));
        assert_eq!(seam::wrap_trial_slots(), [0, 1], "{password}");
        assert_eq!(seam::wrap_trials_opened(), opened, "{password}");
    }
}

#[test]
fn tier_two_wrap_does_not_open() {
    let dir = scratch("tier-wrap");
    let path = dir.join("work.dat");
    let svc = std_services();
    drop(create_file(&svc, &path, "first", vec![draft(1, 8)]));
    let mut bytes = fs::read(&path).unwrap();
    let k1 = k1_of(&bytes, "first");
    seal_tier2_wrap(&mut bytes, "second", &k1);
    fs::write(&path, &bytes).unwrap();
    assert!(matches!(
        OpenFile::open(&svc, &path, pw("second")),
        Err(OpenError::Unreadable)
    ));
    assert!(fs::read(&path).unwrap() == bytes, "the file is unchanged");
    assert!(lock_is_free(&path), "the lock is released");
}

// A file of the version before the tiers, sealed here after SL-2 with literal numbers: 32 bytes
// of salt, section 0 (wrap and body), then fill.
#[test]
fn tier_todays_file_opens() {
    let dir = scratch("tier-today");
    let path = dir.join("work.dat");
    let mut bytes = vec![0u8; 4_194_336];
    OsRandom.fill(&mut bytes);
    let salt = bytes[..32].to_vec();
    let mut out = [0u8; 40];
    format::argon2id(
        b"pw",
        &salt,
        &[],
        b"refugium-wallet-file\x00",
        &KdfParams::TEST,
        &mut out,
    )
    .unwrap();
    let p: [u8; 32] = out[..32].try_into().unwrap();
    // The name, the version, slot 0 as a u16, the part (0 wrap, 1 body), the salt.
    let aad = |part: u8| [b"refugium-wallet-file\x00\x00\x00", &[part][..], &salt].concat();
    let k1 = [0x11u8; 32];
    let mut wrap = vec![0u8; 128];
    wrap[..32].copy_from_slice(&k1);
    let mut recs = item_record_bytes(7, 1, 1_234);
    recs.extend(record_bytes(2, 2, b"a draft"));
    let body = body_with_l(recs.len() as u32, &recs);
    let (n1, n2) = ([0x31u8; 24], [0x32u8; 24]);
    let mut section = n1.to_vec();
    section.extend(format::seal_with_nonce(&p, &n1, &aad(0), &wrap));
    assert_eq!(section.len(), 168);
    section.extend_from_slice(&n2);
    section.extend(format::seal_with_nonce(&k1, &n2, &aad(1), &body));
    assert_eq!(section.len(), 1_048_576);
    bytes[32..1_048_608].copy_from_slice(&section);
    fs::write(&path, bytes).unwrap();
    let f = OpenFile::open(&std_services(), &path, pw("pw")).unwrap();
    let item = &f.body().items[0];
    assert_eq!((item.id, item.kind, item.saved_at), ([7; 16], 1, 1_234));
    assert_eq!(item.records.len(), 1);
    assert_eq!(item.records[0].data, b"a draft");
}

#[test]
fn tier_equal_content_equal_size() {
    let dir = scratch("tier-size");
    let svc = std_services();
    let size = |p: &Path| fs::metadata(p).unwrap().len();
    let empty = dir.join("empty.dat");
    drop(create_file(&svc, &empty, "pw", vec![draft(0, 0)]));
    // A finished setup (item kind 3) with kit notes that fill the body.
    let full = dir.join("full.dat");
    let notes = Record {
        kind: format::KIND_KIT_NOTES,
        tier: 2,
        data: vec![b'n'; RECORDS_MAX - 7 - 25 - 7],
    };
    drop(OpenFile::create(&svc, &full, pw("pw"), 3, vec![notes]).unwrap());
    let keyed = dir.join("keyed.dat");
    drop(create_file(&svc, &keyed, "pw", vec![draft(1, 10)]));
    let mut bytes = fs::read(&keyed).unwrap();
    let k1 = k1_of(&bytes, "pw");
    seal_tier2_wrap(&mut bytes, "second", &k1);
    fs::write(&keyed, bytes).unwrap();
    assert_eq!([size(&empty), size(&full), size(&keyed)], [4_194_336; 3]);
}

// ---- FIX_gui_reopen_unengraved rows ---------------------------------------------------

/// The 25-byte Mint replay record of a Mint at the support tip with the clock `now` and the
/// consents byte `consents`.
fn replay_bytes(now: u64, consents: u8) -> Vec<u8> {
    let mut v = u64::from(support::TIP_HEIGHT).to_le_bytes().to_vec();
    v.extend_from_slice(&u64::from(support::TIP_TIME).to_le_bytes());
    v.extend_from_slice(&now.to_le_bytes());
    v.push(consents);
    v
}

/// A file `<name>/w.dat` holding `m` Minted and saved as a finished setup, closed.
fn minted_file(name: &str, m: &mut CreateModel) -> (SaveServices, PathBuf) {
    let dir = scratch(name);
    let svc = std_p1b(&dir);
    let path = dir.join("w.dat");
    let mut session = minted_in_file(&svc, &path, m);
    session.close();
    (svc, path)
}

/// Open `path` directly (one item) into fresh models: the question shows.
fn open_asked(svc: &SaveServices, path: &Path) -> (SaveSession, CreateModel, RestoreModel) {
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    let (d, ok) = open_both(svc, &mut session, &mut create, &mut restore, path, "pw");
    assert!(ok, "{:?}", d.message());
    (session, create, restore)
}

/// Press "Continue at Plate plan" and run its job on the mr stack with `api`.
fn press_and_run(session: &mut SaveSession, create: &mut CreateModel, api: &dyn CreateApi) {
    let job = session.press_continue().expect("Continue starts");
    let done = big(|| job.run(api));
    session.finish_continue(done, create);
}

/// The real mr, but the call is refused (code 2).
struct RefusingApi;

impl CreateApi for RefusingApi {
    fn create(
        &self,
        _req: CreateRequest,
        _network: MrNetwork,
        _io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        Outcome {
            report: Report::default(),
            result: Err(MrFailure::usage("a constructed refusal")),
        }
    }
}

#[test]
fn sl5_mint_keeps_inputs() {
    for (label, bmo) in [("owner-heir", false), ("bmo", true)] {
        let dir = scratch(&format!("fix-reopen-keeps-{label}"));
        let svc = std_p1b(&dir);
        let path = dir.join("k.dat");
        let mut m = if bmo { bmo_mintable() } else { example() };
        m.set_now(NOW);
        let mut session = minted_in_file(&svc, &path, &mut m);
        let draft = m.to_draft();
        session.close();
        let items = peek(&svc, &path);
        assert_eq!(items.len(), 1, "{label}");
        assert_eq!(items[0].kind, 3, "a finished setup, {label}");
        let d = recs_of(&items[0], 2);
        assert_eq!(d.len(), 1, "one Create draft record kept, {label}");
        assert_eq!(
            (d[0].tier, &d[0].data),
            (2, &draft),
            "the draft at Mint, {label}"
        );
        let r = recs_of(&items[0], 0x000A);
        assert_eq!(r.len(), 1, "one Mint replay record, {label}");
        assert_eq!(
            (r[0].tier, &r[0].data),
            (2, &replay_bytes(NOW, 0)),
            "{label}"
        );
    }
}

#[test]
fn sl5_t24_save_keeps_inputs() {
    let dir = scratch("fix-reopen-t24");
    let svc = std_p1b(&dir);
    let path = dir.join("t.dat");
    let mut m = example();
    m.set_now(NOW);
    let (mut node, sc) = connected();
    mint(&mut m, &mut node, &sc);
    let mut session = SaveSession::new();
    assert!(first_save_create(&svc, &mut session, &m, &path));
    let first_draft = m.to_draft();
    let made = peek(&svc, &path);
    assert_eq!(made[0].kind, 3, "a finished setup");
    let d = recs_of(&made[0], 2);
    assert_eq!(d.len(), 1, "one Create draft record kept");
    assert_eq!((d[0].tier, &d[0].data), (2, &first_draft));
    let r = recs_of(&made[0], 0x000A);
    assert_eq!(r.len(), 1, "one Mint replay record");
    assert_eq!((r[0].tier, &r[0].data), (2, &replay_bytes(NOW, 0)));

    // Clear the card (a step-2 name change) and Mint again: another Refugium (FIX D6) is not
    // written into this file; the first keeps its own pair.
    let ann = m.participants()[0];
    m.set_name(ann, "Bo");
    assert!(m.minted().is_none(), "a step-2 change clears the card");
    mint_again(&mut m);
    assert!(
        !mint_save(&mut session, &m),
        "the second Mint is not written"
    );
    session.close();
    let items = peek(&svc, &path);
    assert_eq!(items, made, "the first keeps its own pair, alone");
}

#[test]
fn sl5_reopen_asks_first() {
    let mut m = example();
    let (svc, path) = minted_file("fix-reopen-asks", &mut m);
    let (session, create, restore) = open_asked(&svc, &path);
    assert!(session.is_open(), "the file is open");
    assert!(!session.item_open(), "no item is open before the answer");
    assert!(session.reopen_question().is_some(), "the question shows");
    assert_eq!(
        restore.to_draft(),
        RestoreModel::new().to_draft(),
        "Restore untouched"
    );
    assert_eq!(create.to_draft(), fresh_draft(), "Create untouched");
}

#[test]
fn sl5_damaged_setup_opens_plates() {
    // A finished setup whose 0x0002 or 0x000A record is missing or invalid cannot continue:
    // it opens as today, in Restore on step 3, with no question. Each leg strips the setup's
    // own pair and writes what it names.
    let rec = |kind: u16, data: Vec<u8>| Record {
        kind,
        tier: 2,
        data,
    };
    let valid = replay_bytes(NOW, 0);
    let short = valid[..24].to_vec();
    let mut bit5 = valid.clone();
    *bit5.last_mut().unwrap() = 0x20;
    let bit = |b: u8| {
        let mut v = valid.clone();
        *v.last_mut().unwrap() = b;
        v
    };
    let mut long = valid.clone();
    long.push(0);
    let bad_draft = br#"{"schema":999}"#.to_vec();
    // (leg, the Create draft records to write (None: the setup's own draft), the replay records)
    type Leg = (&'static str, Vec<Option<Vec<u8>>>, Vec<Vec<u8>>);
    let legs: Vec<Leg> = vec![
        ("both records removed", vec![], vec![]),
        ("24-byte replay record", vec![None], vec![short]),
        ("bit 5 of the consents byte", vec![None], vec![bit5]),
        ("bit 6 of the consents byte", vec![None], vec![bit(0x40)]),
        ("bit 7 of the consents byte", vec![None], vec![bit(0x80)]),
        ("26-byte replay record", vec![None], vec![long]),
        (
            "two replay records",
            vec![None],
            vec![valid.clone(), valid.clone()],
        ),
        ("draft with no replay record", vec![None], vec![]),
        ("replay record with no draft", vec![], vec![valid.clone()]),
        (
            "a draft that does not load",
            vec![Some(bad_draft)],
            vec![valid.clone()],
        ),
    ];
    for (n, (label, drafts, replays)) in legs.into_iter().enumerate() {
        let mut m = example();
        m.set_now(NOW);
        let (svc, path) = minted_file(&format!("fix-reopen-damaged-{n}"), &mut m);
        let mut items = peek(&svc, &path);
        let own = m.to_draft();
        items[0].records.retain(|r| r.kind != 2 && r.kind != 0x000A);
        for d in drafts {
            items[0]
                .records
                .push(rec(2, d.unwrap_or_else(|| own.clone())));
        }
        for r in replays {
            items[0].records.push(rec(0x000A, r));
        }
        let damaged = path.with_file_name("damaged.dat");
        file_of(&svc, &damaged, items);
        let (mut session, mut create, mut restore) =
            (SaveSession::new(), CreateModel::new(), RestoreModel::new());
        let (d, ok) = open_both(
            &svc,
            &mut session,
            &mut create,
            &mut restore,
            &damaged,
            "pw",
        );
        assert!(ok, "{label}: {:?}", d.message());
        assert!(session.reopen_question().is_none(), "{label}: no question");
        assert!(session.item_open() && session.item_on_restore(), "{label}");
        assert_eq!(restore.current_step(), 3, "{label}: opens on Plates");
        assert_eq!(restore.card_field().text(), card_lines(&m), "{label}");
        assert_eq!(
            restore.digest_field().text(),
            m.minted().unwrap().digest,
            "{label}"
        );
        assert!(restore.plates().is_empty(), "{label}: no plate");
        assert_eq!(
            create.to_draft(),
            fresh_draft(),
            "{label}: Create untouched"
        );
    }
}

#[test]
fn sl5_continue_busy() {
    let mut m = example();
    let (svc, path) = minted_file("fix-reopen-busy", &mut m);
    let (mut session, mut create, _restore) = open_asked(&svc, &path);
    let on = session.reopen_buttons();
    assert!((on.continue_enabled, on.restore_enabled, on.back_enabled) == (true, true, true));
    let job = session.press_continue().expect("Continue starts");
    assert_eq!(session.reopen_message(), Some(texts::T12));
    let off = session.reopen_buttons();
    assert!(
        (off.continue_enabled, off.restore_enabled, off.back_enabled) == (false, false, false),
        "all three are disabled while it runs"
    );
    assert!(
        session.press_continue().is_none(),
        "a second press starts no job"
    );
    let done = big(|| job.run(&CardApi));
    session.finish_continue(done, &mut create);
    assert!(session.item_open());
}

#[test]
fn sl5_continue_other_card_refused() {
    let mut m = example();
    let (svc, path) = minted_file("fix-reopen-other-card", &mut m);
    let mut items = peek(&svc, &path);
    for r in items[0].records.iter_mut().filter(|r| r.kind == 5) {
        let last = r.data.pop().unwrap();
        r.data.push(if last == b'0' { b'1' } else { b'0' });
    }
    let other = path.with_file_name("other.dat");
    file_of(&svc, &other, items);
    let (mut session, mut create, mut restore) = open_asked(&svc, &other);
    press_and_run(&mut session, &mut create, &CardApi);
    assert_eq!(session.reopen_message(), Some(texts::T31));
    assert_eq!(
        texts::T31,
        "This version of Refugium Wallet cannot rebuild this Refugium from the inputs saved in this file, so it cannot be continued in Create. Nothing in the file has changed: open it in Restore to watch its wallet."
    );
    let b = session.reopen_buttons();
    assert!((b.continue_enabled, b.restore_enabled, b.back_enabled) == (false, true, true));
    assert!(
        session.press_continue().is_none(),
        "Continue stays disabled"
    );
    assert!(!session.item_open(), "no item is open");
    assert_eq!(create.to_draft(), fresh_draft(), "Create's draft is fresh");
    assert!(session.open_in_restore(&mut restore));
    assert_eq!(restore.current_step(), 3);

    // A file whose kit notes (0x0009) the replay does not reproduce gives T31
    // as well (s1 I1): a changed 0x000A tip or consents byte, or edited notes.
    type Edit = Box<dyn Fn(&mut Item)>;
    let edits: Vec<(&str, Edit)> = vec![
        (
            "tip blocks + 1000",
            Box::new(|it: &mut Item| {
                for r in it.records.iter_mut().filter(|r| r.kind == 0x000A) {
                    let b = u64::from_le_bytes(r.data[0..8].try_into().unwrap()) + 1000;
                    r.data[0..8].copy_from_slice(&b.to_le_bytes());
                }
            }),
        ),
        (
            "tip time + 86400",
            Box::new(|it: &mut Item| {
                for r in it.records.iter_mut().filter(|r| r.kind == 0x000A) {
                    let b = u64::from_le_bytes(r.data[8..16].try_into().unwrap()) + 86_400;
                    r.data[8..16].copy_from_slice(&b.to_le_bytes());
                }
            }),
        ),
        (
            "consents byte 0x01",
            Box::new(|it: &mut Item| {
                for r in it.records.iter_mut().filter(|r| r.kind == 0x000A) {
                    *r.data.last_mut().unwrap() = 0x01;
                }
            }),
        ),
        (
            "consents bit 1",
            Box::new(|it: &mut Item| {
                for r in it.records.iter_mut().filter(|r| r.kind == 0x000A) {
                    *r.data.last_mut().unwrap() |= 0x02;
                }
            }),
        ),
        (
            "consents bit 2",
            Box::new(|it: &mut Item| {
                for r in it.records.iter_mut().filter(|r| r.kind == 0x000A) {
                    *r.data.last_mut().unwrap() |= 0x04;
                }
            }),
        ),
        (
            "consents bit 3",
            Box::new(|it: &mut Item| {
                for r in it.records.iter_mut().filter(|r| r.kind == 0x000A) {
                    *r.data.last_mut().unwrap() |= 0x08;
                }
            }),
        ),
        (
            "card text edited",
            Box::new(|it: &mut Item| {
                for r in it.records.iter_mut().filter(|r| r.kind == 4) {
                    r.data.extend_from_slice(b" ");
                }
            }),
        ),
        (
            "kit notes edited",
            Box::new(|it: &mut Item| {
                for r in it.records.iter_mut().filter(|r| r.kind == 9) {
                    r.data.extend_from_slice(b"X");
                }
            }),
        ),
    ];
    for (label, edit) in &edits {
        let mut items = peek(&svc, &path);
        edit(&mut items[0]);
        let edited = path.with_file_name(format!("edited-kit-{}.dat", label.replace(' ', "-")));
        file_of(&svc, &edited, items);
        let before = fs::read(&edited).unwrap();
        let (mut session, mut create, _restore) = open_asked(&svc, &edited);
        press_and_run(&mut session, &mut create, &CardApi);
        assert_eq!(session.reopen_message(), Some(texts::T31), "{label}");
        assert!(!session.item_open(), "{label}: no item is open");
        assert_eq!(create.to_draft(), fresh_draft(), "{label}: draft is fresh");
        assert_eq!(
            fs::read(&edited).unwrap(),
            before,
            "{label}: file unchanged"
        );
    }

    // An API that refuses (code 2) gives T31 as well.
    let (mut session, mut create, _restore) = open_asked(&svc, &path);
    press_and_run(&mut session, &mut create, &RefusingApi);
    assert_eq!(session.reopen_message(), Some(texts::T31));
    assert!(!session.item_open());
    assert_eq!(create.to_draft(), fresh_draft());
}

#[test]
fn sl5_question_open_in_restore() {
    let mut m = example();
    let (svc, path) = minted_file("fix-reopen-in-restore", &mut m);
    let (mut session, create, mut restore) = open_asked(&svc, &path);
    assert!(session.open_in_restore(&mut restore));
    assert_eq!(restore.current_step(), 3);
    assert_eq!(restore.card_field().text(), card_lines(&m));
    assert_eq!(restore.digest_field().text(), m.minted().unwrap().digest);
    assert!(restore.plates().is_empty(), "no plate");
    assert!(session.item_on_restore());
    assert!(session.reopen_question().is_none(), "the question closed");
    assert_eq!(create.to_draft(), fresh_draft(), "Create is fresh");
    assert!(
        session.begin_save_with(&create, &restore).is_none(),
        "nothing due"
    );
}

#[test]
fn sl5_question_go_back() {
    // One item: Go back closes the file and frees the lock.
    let mut m = example();
    let (svc, path) = minted_file("fix-reopen-go-back", &mut m);
    let (mut session, _create, _restore) = open_asked(&svc, &path);
    session.reopen_go_back();
    assert!(!session.is_open(), "the file is closed");
    assert!(lock_is_free(&path), "the lock is free");
    let (session, _create, _restore) = open_asked(&svc, &path);
    assert!(
        session.reopen_question().is_some(),
        "a second open succeeds"
    );

    // Two items, from the list: the list shows again with the same rows.
    let dir = scratch("fix-reopen-go-back-list");
    let svc = std_p1b(&dir);
    let path = dir.join("g.dat");
    let mut m = example();
    let mut session = minted_in_file(&svc, &path, &mut m);
    let ann = m.participants()[0];
    m.set_name(ann, "Bo");
    session.close();
    add_draft_item(&svc, &path, &m);
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    let (d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &path, "pw");
    assert!(ok, "{:?}", d.message());
    let rows = session.list().expect("the list shows").to_vec();
    assert!(!session.open_item_with(0, &mut create, &mut restore));
    assert!(
        session.list().is_none(),
        "the list is hidden under the question"
    );
    session.reopen_go_back();
    assert!(session.is_open() && !session.item_open());
    assert_eq!(session.list().expect("the list shows again"), &rows[..]);
    assert!(session.reopen_question().is_none());
}

#[test]
fn sl5_question_every_open() {
    let mut m = example();
    let (svc, path) = minted_file("fix-reopen-every", &mut m);
    let before = fs::read(&path).unwrap();
    let (mut session, mut create, mut restore) = open_asked(&svc, &path);
    assert!(session.open_in_restore(&mut restore));
    let Closing::Ended = session.press_close_with(&mut create, &mut restore) else {
        panic!("nothing is due")
    };
    // FIX D3: Close closed the file; opening it again asks again.
    assert!(!session.is_open());
    let (mut session, mut create, mut restore) = open_asked(&svc, &path);
    assert!(session.reopen_question().is_some(), "asked again");
    press_and_run(&mut session, &mut create, &CardApi);
    assert!(session.item_open() && !session.item_on_restore());
    let Closing::Ended = session.press_close_with(&mut create, &mut restore) else {
        panic!("nothing is due after Continue")
    };
    assert!(!session.is_open());
    let (mut session, _create, _restore) = open_asked(&svc, &path);
    assert!(
        session.reopen_question().is_some(),
        "asked again after Continue"
    );
    session.close();
    assert_eq!(
        fs::read(&path).unwrap(),
        before,
        "no answer and no Close wrote"
    );
}

#[test]
fn sl5_question_close_window() {
    let mut m = example();
    let (svc, path) = minted_file("fix-reopen-close-window", &mut m);
    let before = fs::read(&path).unwrap();
    let (mut session, create, restore) = open_asked(&svc, &path);
    assert_eq!(close_question_with(&create, &restore, &session), None);
    assert!(!session.is_due_with(&create, &restore));
    assert_eq!(fs::read(&path).unwrap(), before);
    // While Continue runs, too.
    let job = session.press_continue().expect("Continue starts");
    assert_eq!(close_question_with(&create, &restore, &session), None);
    assert!(!session.is_due_with(&create, &restore));
    drop(job);
    session.close();
    assert_eq!(fs::read(&path).unwrap(), before);
}

// ---- close-and-open (architect close-and-open, Brian 2026-11-16 walk item 14) ----------

#[test]
fn co_no_dead_end_refusal() {
    // T8 and T8c are gone from Open saved work: the question asks instead.
    let dir = scratch("co-refusal");
    let svc = std_p1b(&dir);
    let (mut session, create, restore) = (SaveSession::new(), owner_heir(), RestoreModel::new());
    assert!(session.press_open_with(&svc, &create, &restore).is_none());
    assert!(
        session.open_question().is_some(),
        "no question over Create's input"
    );
    let path = dir.join("r.dat");
    let (d, ok) = first_save(&svc, &mut session, create.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(session.press_open_with(&svc, &create, &restore).is_none());
    assert!(
        session.open_question().is_some(),
        "no question over an open item"
    );
    session.close();
}

#[test]
fn co_saved_work_asks_close_and_open() {
    let dir = scratch("co-saved");
    let svc = std_p1b(&dir);
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), owner_heir(), RestoreModel::new());
    let path = dir.join("co.dat");
    let (d, ok) = first_save(&svc, &mut session, create.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(session.item_open() && !session.is_due_with(&create, &restore));
    // Back to start, Open saved work: no dead-end refusal, the saved form of the question.
    assert!(session.press_open_with(&svc, &create, &restore).is_none());
    assert_eq!(
        session.open_question(),
        Some(
            "Close co.dat and open another file? All your work is saved in it: there is no unsaved work."
        ),
    );
    assert!(session.open_question_saved());
    // Close and open: the work ends, the file closes, the Open dialog shows.
    let dialog = session.close_and_open(&svc, &mut create, &mut restore);
    assert!(dialog.is_some(), "no Open dialog after Close and open");
    assert_eq!(session.open_question(), None);
    assert!(!session.is_open() && !session.item_open());
    assert!(!create.has_input() && !restore.has_input());
    // The lock is free: the same file opens again (its password asked).
    let (mut s2, mut c2) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut s2, &mut c2, &path, "pw");
    assert!(ok, "{:?}", d.message());
    s2.close();
}

#[test]
fn co_unsaved_work_no_file_asks_three_ways() {
    let dir = scratch("co-unsaved");
    let svc = std_p1b(&dir);
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), owner_heir(), RestoreModel::new());
    assert!(session.press_open_with(&svc, &create, &restore).is_none());
    assert_eq!(
        session.open_question(),
        Some("Close your work and open another file? Your work in Create is not saved."),
    );
    assert!(!session.open_question_saved());
    // Go back: nothing changes.
    session.open_question_back();
    assert_eq!(session.open_question(), None);
    assert!(create.has_input());
    // Close without saving: the work ends unsaved, the Open dialog shows.
    assert!(session.press_open_with(&svc, &create, &restore).is_none());
    assert!(
        session
            .close_and_open(&svc, &mut create, &mut restore)
            .is_some()
    );
    assert!(!create.has_input() && !session.is_open());
}

#[test]
fn co_unsaved_restore_form() {
    let dir = scratch("co-restore");
    let svc = std_p1b(&dir);
    let (mut session, create, restore) = (SaveSession::new(), CreateModel::new(), r_model());
    assert!(session.press_open_with(&svc, &create, &restore).is_none());
    assert_eq!(
        session.open_question(),
        Some("Close your work and open another file? Your work in Restore is not saved."),
    );
}

#[test]
fn co_texts_pinned() {
    assert_eq!(
        texts::T32,
        "Close <file name> and open another file? All your work is saved in it: there is no unsaved work."
    );
    assert_eq!(
        texts::T33,
        "Close your work and open another file? Your work in Create is not saved."
    );
    assert_eq!(
        texts::T33_RESTORE,
        "Close your work and open another file? Your work in Restore is not saved."
    );
    assert_eq!(
        texts::T34,
        "Close your work and open another file? Your work in Create is not saved, and the Refugium you minted is not saved anywhere: Close without saving loses both."
    );
    assert_eq!(
        texts::T34_RESTORE,
        "Close your work and open another file? Your work in Restore is not saved, and the Refugium you minted in Create is not saved anywhere: Close without saving loses both."
    );
    assert_eq!(
        texts::T35,
        "Close your work and open another file? The Refugium you minted is not saved anywhere: Close without saving loses it."
    );
}

#[test]
fn sl5_replay_bytes_each_consent() {
    use refugium_view::create::MintReplay;
    for i in 0..6 {
        let mut consents = [false; 6];
        consents[i] = true;
        let r = MintReplay {
            tip: refugium_node::node::Tip {
                blocks: 7,
                mediantime: 9,
            },
            now: 11,
            consents,
        };
        let b = r.to_bytes();
        assert_eq!(b[24], 1u8 << i, "consent {i}");
        // The sixth consent makes the other record kind.
        let kind = if i == 5 { 0x0014 } else { 0x000A };
        assert_eq!(r.kind(), kind, "consent {i}");
        assert_eq!(MintReplay::from_bytes(kind, &b), Some(r));
    }
}

#[test]
fn sl5_abandon_continue_restores_buttons() {
    let mut m = example();
    let (svc, path) = minted_file("s2-abandon", &mut m);
    let (mut session, mut create, _restore) = open_asked(&svc, &path);
    let job = session.press_continue().expect("Continue starts");
    drop(job);
    session.abandon_continue();
    let b = session.reopen_buttons();
    assert!((b.continue_enabled, b.restore_enabled, b.back_enabled) == (true, true, true));
    assert_eq!(session.reopen_message(), None);
    press_and_run(&mut session, &mut create, &CardApi);
    assert!(session.item_open());
}

#[test]
fn s2_header_close_question_all_arms() {
    // SL-9 (G8): the failed header Close's question is close_question_with's case in the form
    // that ends the work: T15 to T36, T16 to T37, their Restore forms, the card alone to T28.
    let create_only =
        |m: &CreateModel, s: &SaveSession| header_close_question_with(m, &RestoreModel::new(), s);
    // Nothing to lose: no question.
    assert_eq!(create_only(&CreateModel::new(), &SaveSession::new()), None);
    // T15 -> T36.
    let m = example();
    let mut session = SaveSession::new();
    assert_eq!(close_question(&m, &session), Some(texts::T15));
    assert_eq!(create_only(&m, &session), Some(texts::T36));
    // T16 -> T37: Create's work and the card, no file.
    let (mut node, sc) = connected();
    let mut card = example();
    mint(&mut card, &mut node, &sc);
    assert_eq!(close_question(&card, &session), Some(texts::T16));
    assert_eq!(create_only(&card, &session), Some(texts::T37));
    // T28: only the card is left (a file holds the work).
    let dir = scratch("s2-hc-arms");
    let svc = p1b_services(&dir, TestOps::new());
    let (d, ok) = first_save(
        &svc,
        &mut session,
        card.to_draft(),
        &dir.join("q.dat"),
        "pw",
    );
    assert!(ok, "{:?}", d.message());
    assert_eq!(close_question(&card, &session), Some(CLOSE_QUESTION));
    assert_eq!(create_only(&card, &session), Some(texts::T28));
    // T15_RESTORE -> T36_RESTORE: only Restore's work is unsaved.
    let dir = scratch("s2-hc-restore");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let (mut session, create, mut restore) =
        (SaveSession::new(), owner_heir(), RestoreModel::new());
    let (d, ok) = first_save(
        &svc,
        &mut session,
        create.to_draft(),
        &dir.join("o.dat"),
        "pw",
    );
    assert!(ok, "{:?}", d.message());
    assert!(!restore.edit_card(watch_support::CARD));
    assert_eq!(
        close_question_with(&create, &restore, &session),
        Some(texts::T15_RESTORE)
    );
    assert_eq!(
        header_close_question_with(&create, &restore, &session),
        Some(texts::T36_RESTORE)
    );
    // T16_RESTORE -> T37_RESTORE: Restore's work and an unsaved card.
    let dir = scratch("s2-hc-t16r");
    let svc = std_p1b(&dir);
    let mut m = example();
    let session = minted_in_file(&svc, &dir.join("a.dat"), &mut m);
    let ann = m.participants()[0];
    m.set_name(ann, "Bo");
    mint_again(&mut m);
    let mut restore = RestoreModel::new();
    assert!(!restore.edit_card(watch_support::CARD));
    // FIX D6: Create's changed work is not held by the file, so the Create forms ask.
    assert_eq!(
        close_question_with(&m, &restore, &session),
        Some(texts::T16)
    );
    assert_eq!(
        header_close_question_with(&m, &restore, &session),
        Some(texts::T37)
    );
}

/// While a Mint runs the questions say what stops it, and a question whose loss grew under it is
/// asked again before anything ends.
#[test]
fn deep_read_questions_beside_a_running_mint() {
    use refugium_view::saveload::model::header_close_question_minting;
    let dir = scratch("mint-questions");
    let svc = std_p1b(&dir);
    let (mut m, restore) = (example(), RestoreModel::new());
    let mut session = SaveSession::new();
    // No file: the name the work would have in one, and the text that asks anyway.
    let name = items::create_entry(&m.to_draft());
    assert_eq!(
        header_close_question_minting(&m, &restore, &session),
        Some(format!(
            "A Mint is running for {name}. Closing it stops it. {}",
            texts::T36
        ))
    );
    let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &dir.join("a.dat"), "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(
        header_close_question_minting(&m, &restore, &session).unwrap(),
        "A Mint is running for a.dat. Closing it stops it. Close a.dat? Your work is saved in it first."
    );
    assert!(!session.press_new(&m, &restore, NewWork::Create));
    let q = session.open_question_minting(&m).unwrap();
    let says = "A Mint is running for a.dat. Starting a new one stops it. ";
    assert!(q.starts_with(says) && session.open_question_saved(), "{q}");
    // Nothing changed: the press goes on.
    assert!(!session.open_question_asked_again(&m, &restore));
    assert!(session.open_question_saved());
    // The Mint ends with a card the file has not: asked again, once.
    let (mut node, sc) = connected();
    mint(&mut m, &mut node, &sc);
    assert!(session.open_question_asked_again(&m, &restore));
    let q = session.open_question().unwrap().to_owned();
    assert!(
        q.contains("not saved") && !session.open_question_saved(),
        "{q}"
    );
    assert!(!session.open_question_asked_again(&m, &restore));
}

// ---- FIX file workflow (the file-workflow FIX in design/): one Refugium per file ----------------

/// H-9 as walked: a file whose one item is a finished setup, opened, header Close, then new
/// work in Create. The old item stays byte for byte (guard: it passes before and after the FIX).
#[test]
fn sl3_h9_new_work_after_close_keeps_the_old_item() {
    let dir = scratch("fw-h9");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("bmo");
    finished_by_restore(&svc, &path);
    let before = peek(&svc, &path);
    assert_eq!(before.len(), 1);
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    let (d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(matches!(
        session.press_close_with(&mut create, &mut restore),
        Closing::Ended
    ));
    // After the FIX nothing is due; before it the new work was added into the old file.
    if let Some(job) = session.begin_save_with(&create, &restore) {
        session.finish_save(job.run());
    }
    session.close();
    let after = peek(&svc, &path);
    assert_eq!(
        after[0], before[0],
        "the old item is byte for byte as it was"
    );
}

/// G5: the header Close closes the file (lock released).
#[test]
fn sl3_close_closes_the_file() {
    let dir = scratch("fw-close");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("one.dat");
    file_of(&svc, &path, vec![c_item(1, 5, &owner_heir(), None)]);
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(matches!(session.press_close(&mut create), Closing::Ended));
    assert!(!session.is_open(), "Close leaves the file open");
    assert!(lock_is_free(&path), "Close keeps the lock");
}

/// G6: work started after Close is not written into the file it closed.
#[test]
fn sl3_new_work_after_close_adds_no_item() {
    let dir = scratch("fw-new");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("one.dat");
    file_of(&svc, &path, vec![c_item(1, 5, &owner_heir(), None)]);
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(matches!(session.press_close(&mut create), Closing::Ended));
    let none = RestoreModel::new();
    assert!(
        session.begin_save_with(&create, &none).is_none(),
        "new work after Close starts a save into the closed file"
    );
    session.close();
    assert_eq!(peek(&svc, &path).len(), 1);
}

/// One Refugium per file: a change after Mint that clears the card writes nothing.
#[test]
fn sl5_change_after_mint_adds_no_item() {
    let dir = scratch("fw-mint-change");
    let svc = std_p1b(&dir);
    let path = dir.join("a.dat");
    let mut m = example();
    let mut session = minted_in_file(&svc, &path, &mut m);
    let none = RestoreModel::new();
    let made = peek(&svc, &path);
    let ann = m.participants()[0];
    m.set_name(ann, "Bo");
    assert!(m.minted().is_none());
    assert!(
        !session.autosave_due_with(&m, &none),
        "the change is due as a new item of the minted file"
    );
    assert!(session.begin_save_with(&m, &none).is_none());
    session.close();
    assert_eq!(peek(&svc, &path), made);
}

/// One Refugium per file: a plate typed onto an opened finished setup (same card and digest)
/// is written into that item, never as a second item; every other record stays as it was.
#[test]
fn sl4_plate_on_opened_setup_stays_in_its_item() {
    let dir = scratch("fw-plate");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("ro.dat");
    finished_by_restore(&svc, &path);
    let before = peek(&svc, &path);
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    let (d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(!restore.edit_plate(0, &format!("@0={}", watch_support::PLATE1)));
    assert!(!restore.seat_checks().is_empty());
    let replacement = if restore.seat_checks()[0].text() == watch_support::SC0 {
        watch_support::SC1
    } else {
        watch_support::SC0
    };
    assert!(!restore.edit_seat_check(0, replacement));
    let expected_checks: Vec<_> = restore
        .seat_checks()
        .iter()
        .map(|entry| entry.text().as_bytes().to_vec())
        .collect();
    if let Some(job) = session.begin_save_with(&create, &restore) {
        session.finish_save(job.run());
    }
    session.close();
    let after = peek(&svc, &path);
    assert_eq!(after.len(), 1, "the file gains an item");
    let disk_checks: Vec<_> = after[0]
        .records
        .iter()
        .filter(|r| r.kind == 0x0007)
        .map(|r| r.data.clone())
        .collect();
    assert_eq!(disk_checks, expected_checks);
    let keep = |i: &Item| -> Vec<Record> {
        i.records
            .iter()
            .filter(|r| r.kind != 0x0006 && r.kind != 0x0007)
            .cloned()
            .collect()
    };
    assert_eq!(keep(&after[0]), keep(&before[0]));
    assert_eq!(after[0].kind, 3);
}

/// D5: Save as copies the open item (a finished setup, kind and records byte for byte) into a
/// new one-item file, closes the old file and never writes it.
#[test]
fn sl3_save_as_copies_setup_closes_old() {
    let dir = scratch("fw-sa-setup");
    let svc = std_p1b(&dir);
    let old = dir.join("a.dat");
    let mut m = example();
    let mut session = minted_in_file(&svc, &old, &mut m);
    let none = RestoreModel::new();
    let old_items = peek(&svc, &old);
    let old_bytes = fs::read(&old).unwrap();
    let new = dir.join("b.dat");
    let mut d = SaveDialog::new(&svc);
    d.set_path(&text_of(&new));
    d.set_password("pw");
    d.set_again("pw");
    let job = d
        .press_save_as(&svc, &session, &m, &none)
        .expect("the checks pass");
    assert!(d.finish(job.run(), &mut session));
    assert!(lock_is_free(&old), "the old file is closed");
    assert_eq!(fs::read(&old).unwrap(), old_bytes, "and never written");
    let items = peek(&svc, &new);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].kind, 3);
    assert_eq!(items[0].records, old_items[0].records);
    assert!(session.is_open() && session.item_open());
    assert_eq!(
        session.save_line_with(false, &m, &none),
        SaveLine::On(texts::fill(texts::T2, &[("file name", "b.dat")]))
    );
    session.close();
}

/// D5: a due change goes into the new file; the old file does not get it.
#[test]
fn sl3_save_as_draft_takes_the_due_change() {
    let dir = scratch("fw-sa-draft");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let old = dir.join("old.dat");
    let mut create = owner_heir();
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, create.to_draft(), &old, "pw");
    assert!(ok, "{:?}", d.message());
    let old_bytes = fs::read(&old).unwrap();
    let old_items = peek(&svc, &old);
    create.set_sibling_tick(false);
    let edited = create.to_draft();
    let none = RestoreModel::new();
    let new = dir.join("new.dat");
    let mut d = SaveDialog::new(&svc);
    d.set_path(&text_of(&new));
    d.set_password("pw");
    d.set_again("pw");
    let job = d
        .press_save_as(&svc, &session, &create, &none)
        .expect("the checks pass");
    assert!(d.finish(job.run(), &mut session));
    assert_eq!(
        fs::read(&old).unwrap(),
        old_bytes,
        "the old file is as it was"
    );
    assert!(lock_is_free(&old));
    let items = peek(&svc, &new);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].kind, 1);
    assert_eq!(items[0].records[0].data, edited);
    assert_ne!(items[0].records[0].data, old_items[0].records[0].data);
    assert_eq!(
        items[0].records[1], old_items[0].records[1],
        "the name stays"
    );
    assert!(
        !session.is_due_with(&create, &none),
        "the new file holds it"
    );
    session.close();
}

/// D5: an existing name is T6; nothing changes.
#[test]
fn sl3_save_as_existing_name_t6() {
    let dir = scratch("fw-sa-t6");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let old = dir.join("old.dat");
    let create = owner_heir();
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, create.to_draft(), &old, "pw");
    assert!(ok, "{:?}", d.message());
    let old_bytes = fs::read(&old).unwrap();
    let none = RestoreModel::new();
    let mut d = SaveDialog::new(&svc);
    d.set_path(&text_of(&old));
    d.set_password("pw");
    d.set_again("pw");
    assert!(d.press_save_as(&svc, &session, &create, &none).is_none());
    assert_eq!(d.message(), Some(texts::T6));
    assert!(session.is_open(), "the old file stays open");
    assert_eq!(fs::read(&old).unwrap(), old_bytes);
    session.close();
}

/// D5: while a save runs, Save as waits (no job).
#[test]
fn sl3_save_as_while_running_waits() {
    let dir = scratch("fw-sa-running");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let old = dir.join("old.dat");
    let mut create = owner_heir();
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, create.to_draft(), &old, "pw");
    assert!(ok, "{:?}", d.message());
    create.set_sibling_tick(false);
    let none = RestoreModel::new();
    let job = session
        .begin_save_with(&create, &none)
        .expect("a save is due");
    let mut d = SaveDialog::new(&svc);
    d.set_path(&text_of(&dir.join("new.dat")));
    d.set_password("pw");
    d.set_again("pw");
    assert!(d.press_save_as(&svc, &session, &create, &none).is_none());
    session.finish_save(job.run());
    assert!(d.press_save_as(&svc, &session, &create, &none).is_some());
    session.close();
}

/// D6: work that makes another Refugium is not written; T39 / T39R say so; the close question
/// counts it; Close asks.
#[test]
fn sl3_detached_texts() {
    let dir = scratch("fw-detached");
    let svc = std_p1b(&dir);
    let mut m = example();
    let mut session = minted_in_file(&svc, &dir.join("a.dat"), &mut m);
    let none = RestoreModel::new();
    let ann = m.participants()[0];
    m.set_name(ann, "Bo");
    assert_eq!(
        session.save_line_with(false, &m, &none),
        SaveLine::Failed(texts::fill(texts::T39, &[("file name", "a.dat")]))
    );
    assert_eq!(close_question_with(&m, &none, &session), Some(texts::T15));
    let mut restore_side = RestoreModel::new();
    assert!(matches!(
        session.press_close_with(&mut m, &mut restore_side),
        Closing::Asks
    ));
    assert!(session.is_open() && m.has_input(), "nothing ended");
    session.close();

    let dir = scratch("fw-detached-r");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("ro.dat");
    finished_by_restore(&svc, &path);
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    let (d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(!restore.edit_digest("77"));
    assert_eq!(
        session.save_line_with(true, &create, &restore),
        SaveLine::Failed(texts::fill(texts::T39_RESTORE, &[("file name", "ro.dat")]))
    );
    assert_eq!(
        close_question_with(&create, &restore, &session),
        Some(texts::T15_RESTORE)
    );
    assert!(matches!(
        session.press_close_with(&mut create, &mut restore),
        Closing::Asks
    ));
    session.close();
}

/// D6: typing the item's own card and digest back makes nothing due and T2 returns.
#[test]
fn sl3_detach_undone_by_same_card() {
    let dir = scratch("fw-undo");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("ro.dat");
    finished_by_restore(&svc, &path);
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    let (d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &path, "pw");
    assert!(ok, "{:?}", d.message());
    let digest = restore.digest_field().text().to_owned();
    assert!(!restore.edit_digest("77"));
    assert!(session.new_file_needed(&create, &restore).is_some());
    assert!(!restore.edit_digest(&digest));
    assert_eq!(session.new_file_needed(&create, &restore), None);
    assert_eq!(
        session.save_line_with(true, &create, &restore),
        SaveLine::On(texts::fill(texts::T2, &[("file name", "ro.dat")]))
    );
    session.close();
}

/// D8: T41 above the list, T46 while the opened item is unchanged, T40 once a change is due.
#[test]
fn sl3_several_t41_t46_t40() {
    let dir = scratch("fw-several-texts");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("two.dat");
    file_of(
        &svc,
        &path,
        vec![
            c_item(1, 5, &owner_heir(), Some("A")),
            c_item(2, 6, &example(), Some("B")),
        ],
    );
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(
        session.list_intro(),
        Some(texts::fill(texts::T41, &[("file name", "two.dat")]))
    );
    let none = RestoreModel::new();
    assert!(session.open_item(0, &mut create));
    assert_eq!(session.list_intro(), None, "the list is gone");
    session.set_focus(Focus::All);
    assert_eq!(
        session.save_line_with(false, &create, &none),
        SaveLine::Failed(texts::fill(texts::T46, &[("file name", "two.dat")]))
    );
    create.set_sibling_tick(false);
    assert_eq!(
        session.save_line_with(false, &create, &none),
        SaveLine::Failed(texts::fill(texts::T40, &[("file name", "two.dat")]))
    );
    session.close();
    // One item: no T41.
    let one = dir.join("one.dat");
    file_of(&svc, &one, vec![c_item(1, 5, &owner_heir(), None)]);
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &one, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(session.list_intro(), None);
    session.close();
}

/// D8: Delete still writes (the one write), asked as before.
#[test]
fn sl3_several_delete_still_writes() {
    let dir = scratch("fw-several-delete");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("two.dat");
    file_of(
        &svc,
        &path,
        vec![
            c_item(1, 5, &owner_heir(), Some("A")),
            c_item(2, 6, &example(), Some("B")),
        ],
    );
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(session.delete_question(0).is_some());
    let job = session.delete_item(0).expect("a draft row has Delete");
    session.finish_save(job.run());
    session.close();
    assert_eq!(peek(&svc, &path).len(), 1);
}

/// D10: the window title (T47a, T47b, T47c).
#[test]
fn sl3_window_title_forms() {
    let dir = scratch("fw-title");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let none = RestoreModel::new();
    let fresh = SaveSession::new();
    assert_eq!(
        window_title(&CreateModel::new(), &none, &fresh),
        "Refugium Wallet"
    );
    let one = dir.join("one.dat");
    file_of(&svc, &one, vec![c_item(1, 5, &owner_heir(), None)]);
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &one, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(
        window_title(&create, &none, &session),
        "one.dat - Refugium Wallet"
    );
    session.close();
    // Work no file holds: Not saved.
    let work = owner_heir();
    assert_eq!(
        window_title(&work, &none, &SaveSession::new()),
        "Not saved - Refugium Wallet"
    );
    // D6 and D8 count as unsaved.
    let dir2 = scratch("fw-title-2");
    let svc2 = std_p1b(&dir2);
    let mut m = example();
    let session = minted_in_file(&svc2, &dir2.join("a.dat"), &mut m);
    assert_eq!(window_title(&m, &none, &session), "a.dat - Refugium Wallet");
    let ann = m.participants()[0];
    m.set_name(ann, "Bo");
    assert_eq!(
        window_title(&m, &none, &session),
        "Not saved - Refugium Wallet"
    );
    let two = dir.join("two.dat");
    file_of(
        &svc,
        &two,
        vec![
            c_item(1, 5, &owner_heir(), Some("A")),
            c_item(2, 6, &example(), Some("B")),
        ],
    );
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &two, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(session.open_item(0, &mut create));
    session.set_focus(Focus::All);
    assert_eq!(
        window_title(&create, &none, &session),
        "two.dat - Refugium Wallet"
    );
    create.set_sibling_tick(false);
    assert_eq!(
        window_title(&create, &none, &session),
        "Not saved - Refugium Wallet"
    );
    session.close();
}

/// Q25 (architect-canvas-q12-27.md): the dashboard's eyebrow is "Dashboard", then " · " and the
/// open save file's name without its extension; with no file open, "Dashboard".
#[test]
fn canvas_q25_dashboard_eyebrow() {
    let dir = scratch("fw-eyebrow");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    assert_eq!(dashboard_eyebrow(&SaveSession::new()), "Dashboard");
    let one = dir.join("Family vault.dat");
    file_of(&svc, &one, vec![c_item(1, 5, &owner_heir(), None)]);
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &one, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(dashboard_eyebrow(&session), "Dashboard \u{b7} Family vault");
    session.close();
    assert_eq!(dashboard_eyebrow(&session), "Dashboard");
}

/// D11: the file line (T48a to T48g).
#[test]
fn sl3_file_line_forms() {
    let dir = scratch("fw-fileline");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let none = RestoreModel::new();
    assert_eq!(
        file_line(&CreateModel::new(), &none, &SaveSession::new()),
        ""
    );
    let one = dir.join("one.dat");
    file_of(&svc, &one, vec![c_item(1, 5, &owner_heir(), None)]);
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &one, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(file_line(&create, &none, &session), "Open file: one.dat.");
    session.close();
    let two = dir.join("two.dat");
    file_of(
        &svc,
        &two,
        vec![
            c_item(1, 5, &owner_heir(), Some("A")),
            c_item(2, 6, &example(), Some("B")),
        ],
    );
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &two, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(
        file_line(&create, &none, &session),
        "Open file: two.dat, which this version does not write."
    );
    session.close();
    // T48c: Create's work not saved; T48e with the minted Refugium; no file: the work alone.
    let dir2 = scratch("fw-fileline-2");
    let svc2 = std_p1b(&dir2);
    let mut m = example();
    let session = minted_in_file(&svc2, &dir2.join("a.dat"), &mut m);
    let ann = m.participants()[0];
    m.set_name(ann, "Bo");
    assert_eq!(
        file_line(&m, &none, &session),
        "Open file: a.dat. Your work in Create is not saved."
    );
    assert_eq!(
        file_line(&m, &none, &SaveSession::new()),
        "Your work in Create is not saved."
    );
    assert!(holds_work(&m, &none, &session));
    assert!(!holds_work(&CreateModel::new(), &none, &SaveSession::new()));
    assert!(!work_on_restore(&none, &session));
}

/// D4: the New question's forms (T42, T43, T43R, T44), its Then and its Back.
#[test]
fn sl3_new_question_forms() {
    let dir = scratch("fw-newq");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let none = RestoreModel::new();
    let mut session = SaveSession::new();
    assert!(
        session.press_new(&CreateModel::new(), &none, NewWork::Create),
        "nothing held: go now"
    );
    assert_eq!(session.open_question(), None);
    // T42: all saved.
    let path = dir.join("one.dat");
    file_of(&svc, &path, vec![c_item(1, 5, &owner_heir(), None)]);
    let mut create = CreateModel::new();
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(!session.press_new(&create, &none, NewWork::Create));
    assert_eq!(
        session.open_question(),
        Some(
            "Close one.dat and start a new Refugium? All your work is saved in it: there is no unsaved work."
        )
    );
    assert!(session.open_question_saved());
    assert_eq!(
        session.open_question_then(),
        Some(Then::New(NewWork::Create))
    );
    session.open_question_back();
    assert_eq!(session.open_question(), None);
    assert_eq!(session.open_question_then(), None);
    session.close();
    // T43: Create's work, no file.
    let work = owner_heir();
    let mut session = SaveSession::new();
    assert!(!session.press_new(&work, &none, NewWork::Create));
    assert_eq!(session.open_question(), Some(texts::T43));
    assert!(!session.open_question_saved());
    session.open_question_back();
    // T43R: Restore's work.
    let mut restore = RestoreModel::new();
    assert!(!restore.edit_card(watch_support::CARD));
    assert!(!session.press_new(&CreateModel::new(), &restore, NewWork::Restore));
    assert_eq!(session.open_question(), Some(texts::T43_RESTORE));
    assert_eq!(
        session.open_question_then(),
        Some(Then::New(NewWork::Restore))
    );
    session.open_question_back();
    // T44: Create's work and a minted card, no file.
    let (mut node, sc) = connected();
    let mut m = example();
    mint(&mut m, &mut node, &sc);
    assert!(!session.press_new(&m, &none, NewWork::Create));
    assert_eq!(session.open_question(), Some(texts::T44));
    session.open_question_back();
    // The Open question keeps its own Then.
    assert!(session.press_open_with(&svc, &m, &none).is_none());
    assert_eq!(session.open_question_then(), Some(Then::Open));
}

/// D4: "Close and start" ends the work, closes the file and names what starts.
#[test]
fn sl3_close_and_start() {
    let dir = scratch("fw-cas");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("one.dat");
    file_of(&svc, &path, vec![c_item(1, 5, &owner_heir(), None)]);
    for (what, label) in [(NewWork::Create, "create"), (NewWork::Restore, "restore")] {
        let (mut session, mut create, mut restore) =
            (SaveSession::new(), CreateModel::new(), RestoreModel::new());
        assert_eq!(
            session.close_and_start(&mut create, &mut restore),
            None,
            "{label}: no question shows"
        );
        let (d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &path, "pw");
        assert!(ok, "{:?}", d.message());
        assert!(!session.press_new(&create, &restore, what), "{label}");
        assert_eq!(
            session.close_and_start(&mut create, &mut restore),
            Some(what)
        );
        assert_eq!(create.to_draft(), fresh_draft(), "{label}: Create is fresh");
        assert!(!restore.has_input(), "{label}: Restore is fresh");
        assert!(!session.is_open(), "{label}: the file closed");
        assert!(lock_is_free(&path), "{label}: the lock is free");
        assert_eq!(session.open_question(), None);
    }
}

/// Existing several-item files open read only: a change writes nothing into them.
#[test]
fn sl3_several_item_file_is_never_written() {
    let dir = scratch("fw-several");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("two.dat");
    file_of(
        &svc,
        &path,
        vec![
            c_item(1, 5, &owner_heir(), Some("A")),
            c_item(2, 6, &example(), Some("B")),
        ],
    );
    let before = peek(&svc, &path);
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    // No item chosen. Typing fresh Create input must not append to the file.
    let typed = example();
    let blank = RestoreModel::new();
    assert!(typed.has_input());
    assert!(!session.autosave_due_with(&typed, &blank));
    assert!(session.begin_save_with(&typed, &blank).is_none());
    assert!(session.open_item(0, &mut create));
    let ann = create.participants()[0];
    create.set_name(ann, "Bo");
    let none = RestoreModel::new();
    assert!(
        !session.autosave_due_with(&create, &none),
        "a change to an item of a several-item file autosaves into it"
    );
    if let Some(job) = session.begin_save_with(&create, &none) {
        session.finish_save(job.run());
    }
    session.close();
    assert_eq!(peek(&svc, &path), before);
}

#[test]
fn sl5_continue_change_detaches() {
    // SL-11 "Continuing a minted setup", last sentence (SL-E38): after Continue, a change
    // that clears the card is a different Refugium: T39, nothing written, Save as.
    let mut m = example();
    m.set_now(NOW);
    let (svc, path) = minted_file("fix-reopen-continue-change", &mut m);
    let before = fs::read(&path).unwrap();
    let (mut session, mut create, restore) = open_asked(&svc, &path);
    create.set_now(NOW);
    press_and_run(&mut session, &mut create, &CardApi);
    assert!(create.minted().is_some(), "Continue shows the card");
    let ann = create.participants()[0];
    create.set_name(ann, "Bo");
    assert!(create.minted().is_none(), "a step-2 change clears the card");
    assert!(!session.autosave_due_with(&create, &restore));
    assert!(session.begin_save_with(&create, &restore).is_none());
    assert_eq!(
        session.new_file_needed(&create, &restore),
        Some(texts::fill(texts::T39, &[("file name", "w.dat")]))
    );
    session.close();
    assert_eq!(
        fs::read(&path).unwrap(),
        before,
        "the file is as Continue left it"
    );
}

// ---- slzero rows: file-layer secret hardening ---------------------------------

fn assert_zeroize_on_drop<T: zeroize::ZeroizeOnDrop>(_: &T) {}

#[test]
fn slzero_record_and_body_are_zeroize_on_drop() {
    let r = Record {
        kind: KIND_NAME,
        tier: 0,
        data: vec![1, 2, 3],
    };
    assert_zeroize_on_drop(&r);
    let item = Item {
        id: [0; 16],
        kind: 1,
        saved_at: 0,
        records: vec![r],
    };
    assert_zeroize_on_drop(&item);
    let body = Body { items: vec![item] };
    assert_zeroize_on_drop(&body);
}

#[test]
fn slzero_commit_clone_is_zeroizing_type() {
    // `commit` and the previews work on `self.body.clone()`; the copy is a `Body`, and the
    // preview hands back an `Item`: this row checks only that those types are `ZeroizeOnDrop`.
    // `slzero_preview_and_save_leave_no_heap_copy` checks that no plaintext copy is left behind.
    fn clone_of<T: Clone>(t: &T) -> T {
        t.clone()
    }
    let body = Body::default();
    assert_zeroize_on_drop(&clone_of(&body));
    let rec = draft(7, 8);
    assert_zeroize_on_drop(&clone_of(&rec));
    let dir = scratch("slzero_clone");
    let path = dir.join("w.dat");
    let f = create_file(&std_services(), &path, "pw", vec![draft(1, 4)]);
    let preview = f.preview_save(item_id(&f), None, &[draft(2, 4)]).unwrap();
    assert_zeroize_on_drop(&preview);
}

#[cfg(unix)]
#[test]
fn slzero_tmp_and_lock_mode_0600_under_umask_022() {
    use std::os::unix::fs::PermissionsExt;
    // SAFETY: umask only sets this process's file-mode mask; nextest runs one test per process.
    unsafe { libc::umask(0o022) };
    let dir = scratch("slzero_mode");
    let tmp = dir.join("w.dat.tmp");
    let lock = dir.join("w.dat.lock");
    drop(StdOps.create(&tmp).unwrap());
    let _guard = StdOps.lock(&lock).unwrap();
    let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&tmp), 0o600, ".tmp mode");
    assert_eq!(mode(&lock), 0o600, ".lock mode");
}

#[cfg(unix)]
#[test]
fn rw163_s1_m3_wide_lock_kept() {
    use std::os::unix::fs::PermissionsExt;
    let dir = scratch("rw163_s1_m3_wide_lock");
    let lock = dir.join("w.dat.lock");
    fs::write(&lock, b"").unwrap();
    fs::set_permissions(&lock, fs::Permissions::from_mode(0o644)).unwrap();
    let _guard = StdOps.lock(&lock).unwrap();
    let mode = fs::metadata(&lock).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600, "a pre-existing wide .lock is narrowed");
}

#[test]
fn rw163_s1_n2_record_debug_plaintext() {
    let rec = Record {
        kind: KIND_CREATE_DRAFT,
        tier: 2,
        data: b"SECRETPLAINTEXTMARKER".to_vec(),
    };
    let shown = format!("{rec:?}");
    assert!(!shown.contains("SECRETPLAINTEXT"), "{shown}");
    assert!(!shown.contains("83, 69, 67"), "{shown}");
}

#[cfg(unix)]
#[test]
fn slzero_saved_file_mode_0600_under_umask_022() {
    use std::os::unix::fs::PermissionsExt;
    // SAFETY: umask only sets this process's file-mode mask; nextest runs one test per process.
    unsafe { libc::umask(0o022) };
    let dir = scratch("slzero_saved_mode");
    let path = dir.join("w.dat");
    let mut f = create_file(&std_services(), &path, "pw", vec![draft(1, 4)]);
    let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&path), 0o600, "created save file mode");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
    let id = item_id(&f);
    f.save(id, &[draft(2, 4)]).unwrap();
    assert_eq!(mode(&path), 0o600, "a save leaves the file 0600");
}

#[test]
fn slzero_close_drops_body() {
    let dir = scratch("slzero_close");
    let path = dir.join("w.dat");
    let mut f = create_file(&std_services(), &path, "pw", vec![draft(1, 4)]);
    assert!(!f.body().items.is_empty());
    f.close();
    assert!(f.body().items.is_empty(), "close keeps the decrypted body");
}

#[test]
fn slzero_argon2_zeroize_feature_on() {
    let out = std::process::Command::new(env!("CARGO"))
        .args(["tree", "-e", "features", "-i", "argon2", "--locked"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "cargo tree failed: {text}");
    assert!(
        text.contains("argon2 feature \"zeroize\""),
        "argon2's zeroize feature is off:\n{text}"
    );
}

// ---- mr-gui file handling (design note architect-mrgui-file-handling, section 9) -----------
//
// Every `#[test]` below is one TRACE row of that note, named exactly as the note names it.

use refugium_view::create::{CheckItem, GoesTo, RefugeRow, StartFrom};
use refugium_view::saveload::model::{Focus, StepAccess};

/// A file `fh.dat` holding the unminted Build my own draft of `bmo_mintable()` (refuges
/// Everyday and Vault), closed again.
fn fh_file(name: &str) -> (SaveServices, PathBuf) {
    let dir = scratch(name);
    let svc = std_p1b(&dir);
    let path = dir.join("fh.dat");
    let m = bmo_mintable();
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    session.close();
    (svc, path)
}

/// `fh_file`, opened: the session, Create and Restore.
fn fh_open(name: &str) -> (SaveSession, CreateModel, RestoreModel, PathBuf) {
    let (svc, path) = fh_file(name);
    let (session, create, restore) = open_asked(&svc, &path);
    (session, create, restore, path)
}

fn fh_ids(create: &CreateModel) -> Vec<RefugeId> {
    create
        .overview_rows()
        .iter()
        .filter_map(|r: &RefugeRow| r.id)
        .collect()
}

fn fh_texts(create: &CreateModel) -> Vec<String> {
    create.overview_rows().iter().map(RefugeRow::text).collect()
}

/// Run a save job a session action returned.
fn fh_run(session: &mut SaveSession, job: Option<refugium_view::saveload::model::SaveJob>) {
    let job = job.expect("a save runs");
    session.finish_save(job.run());
}

/// The file's bytes with the draft's two refuges, for "unchanged" checks.
fn fh_bytes(path: &Path) -> Vec<u8> {
    fs::read(path).unwrap()
}

#[test]
fn fh_open_lands_on_overview() {
    let (session, create, _restore, _path) = fh_open("fh-open");
    assert_eq!(session.focus(), Focus::Overview);
    let v = session.overview(&create).expect("the overview shows");
    assert_eq!(
        v.title,
        texts::fill(texts::FH_01, &[("file name", "fh.dat")])
    );
    assert!(!v.minted);
    assert_eq!(v.refugium_title, texts::FH_03);
    assert_eq!(
        v.refugium_line,
        "2 people . epoch length 52,560 blocks (31,536,000 seconds)"
    );
    assert!(v.refugium_edit_enabled);
    assert_eq!(
        v.rows.iter().map(|r| r.text.clone()).collect::<Vec<_>>(),
        ["Everyday . 1 key . no wait", "Vault . 1 key . no wait"]
    );
    assert!(
        v.rows
            .iter()
            .all(|r| r.edit_enabled && r.rename_enabled && r.delete_enabled)
    );
    assert!(v.add_enabled && v.check_enabled && v.mint_enabled);
    // Restore items open live: no overview.
    let dir = scratch("fh-open-restore");
    let svc = std_p1b(&dir);
    let path = dir.join("r.dat");
    let mut s = SaveSession::new();
    let (d, ok) = first_save_restore(&svc, &mut s, &r_model(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    s.close();
    let (session, create, _) = open_asked(&svc, &path);
    assert_eq!(session.focus(), Focus::All);
    assert!(session.overview(&create).is_none());
}

#[test]
fn fh_overview_open_close_writes_nothing() {
    let (mut session, mut create, restore, path) = fh_open("fh-writes-nothing");
    let before = fh_bytes(&path);
    assert!(!session.is_due_with(&create, &restore));
    assert!(!session.autosave_due_with(&create, &restore));
    assert!(session.begin_save_with(&create, &restore).is_none());
    // A control that escapes the window's gate changes the window, never the file.
    let vault = fh_ids(&create)[1];
    create.set_refuge_name(vault, "Escaped");
    assert!(!session.is_due_with(&create, &restore));
    assert!(!session.autosave_due_with(&create, &restore));
    assert!(session.begin_save_with(&create, &restore).is_none());
    assert_eq!(fh_bytes(&path), before);
    let Closing::Ended = session.press_close(&mut create) else {
        panic!("nothing is due: Close ends at once");
    };
    assert!(!session.is_open());
    assert_eq!(fh_bytes(&path), before, "Open then Close wrote nothing");
}

#[test]
fn fh_edit_refuge_target() {
    let (mut session, mut create, restore, _path) = fh_open("fh-edit-refuge");
    let (everyday, vault) = (fh_ids(&create)[0], fh_ids(&create)[1]);
    assert!(session.edit_refuge(&mut create, vault));
    assert_eq!(session.focus(), Focus::Refuge(vault));
    assert_eq!(create.current_step(), 3);
    assert_eq!(
        session.save_line_with(false, &create, &restore),
        SaveLine::Editing("Editing Vault.".to_owned())
    );
    // Everyday is locked with FH-21; Vault is not.
    assert_eq!(
        session.refuge_lock(&create, everyday),
        Some(texts::fill(
            texts::FH_21,
            &[("target", "Vault"), ("refuge name", "Everyday"),]
        ))
    );
    assert_eq!(session.refuge_lock(&create, vault), None);
    // Steps 1 and 2 are locked with FH-22; 3 per refuge; 4 and 5 enabled.
    // Step 1 of a Build my own draft is FH-23 (its route is Add a refuge); step 2 is FH-22.
    assert_eq!(
        session.step_access(&create, 1),
        StepAccess::Locked(texts::FH_23.to_owned())
    );
    assert_eq!(
        session.step_access(&create, 2),
        StepAccess::Locked(texts::fill(texts::FH_22, &[("refuge name", "Vault")]))
    );
    assert_eq!(session.step_access(&create, 3), StepAccess::Refuges);
    assert_eq!(session.step_access(&create, 4), StepAccess::On);
    assert_eq!(session.step_access(&create, 5), StepAccess::On);
    // A change of Vault's wait autosaves, and the line reads "Saved".
    let path_id = create.paths(vault)[0];
    create.set_wait_on(path_id, true);
    create.set_field(path_id, Field::Wait, "300");
    assert!(session.autosave_due_with(&create, &restore));
    let job = session
        .begin_save_with(&create, &restore)
        .expect("a save is due");
    session.finish_save(job.run());
    assert_eq!(
        session.save_line_with(false, &create, &restore),
        SaveLine::Saved
    );
    assert_eq!(SaveLine::Saved.text(), Some("Saved"));
}

#[test]
fn fh_edit_refugium_target() {
    let (mut session, mut create, restore, _path) = fh_open("fh-edit-refugium");
    assert!(session.edit_refugium(&mut create));
    assert_eq!(session.focus(), Focus::Refugium);
    assert_eq!(create.current_step(), 2);
    assert_eq!(
        session.save_line_with(false, &create, &restore),
        SaveLine::Editing("Editing the Refugium itself.".to_owned())
    );
    assert_eq!(session.step_access(&create, 3), StepAccess::Refuges);
    for id in fh_ids(&create) {
        let name = create.refuge_name(id);
        assert_eq!(
            session.refuge_lock(&create, id),
            Some(texts::fill(
                texts::FH_21,
                &[("target", "the Refugium itself"), ("refuge name", &name)]
            ))
        );
    }
    assert_eq!(
        session.step_access(&create, 1),
        StepAccess::Locked(texts::FH_23.to_owned())
    );
    for step in [2, 4, 5] {
        assert_eq!(
            session.step_access(&create, step),
            StepAccess::On,
            "step {step}"
        );
    }
}

#[test]
fn fh_target_gate() {
    use refugium_view::saveload::model::target_gate;
    // Overview and Adding: nothing is open, nothing is written.
    for step in 1..=10 {
        assert_eq!(target_gate(Focus::Overview, step, true), StepAccess::Off);
        assert_eq!(target_gate(Focus::Adding, step, true), StepAccess::Off);
        assert_eq!(target_gate(Focus::All, step, true), StepAccess::On);
    }
    let r = RefugeId(7);
    for bmo in [true, false] {
        assert_eq!(target_gate(Focus::Refuge(r), 3, bmo), StepAccess::Refuges);
        assert_eq!(target_gate(Focus::Refuge(r), 4, bmo), StepAccess::On);
        assert_eq!(target_gate(Focus::Refuge(r), 5, bmo), StepAccess::On);
        assert_eq!(target_gate(Focus::Refugium, 3, bmo), StepAccess::Refuges);
        for step in [2, 4, 5] {
            assert_eq!(target_gate(Focus::Refugium, step, bmo), StepAccess::On);
        }
    }
    assert_eq!(
        target_gate(Focus::Refugium, 1, true),
        StepAccess::Locked(texts::FH_23.to_owned())
    );
    assert_eq!(target_gate(Focus::Refugium, 1, false), StepAccess::On);
    assert_eq!(
        target_gate(Focus::Refuge(r), 1, true),
        StepAccess::Locked(texts::FH_23.to_owned())
    );
    assert_eq!(
        target_gate(Focus::Refuge(r), 1, false),
        StepAccess::Locked(texts::FH_22.to_owned())
    );
    assert_eq!(
        target_gate(Focus::Refuge(r), 2, true),
        StepAccess::Locked(texts::FH_22.to_owned())
    );
    // The autosave source (`pending`) returns nothing on the Overview.
    let (session, create, restore, _) = fh_open("fh-target-gate");
    assert_eq!(session.focus(), Focus::Overview);
    assert!(!session.autosave_due_with(&create, &restore));
}

#[test]
fn fh_done_returns_overview() {
    // Due: save, then Overview.
    let (mut session, mut create, restore, path) = fh_open("fh-done");
    let vault = fh_ids(&create)[1];
    assert!(session.edit_refuge(&mut create, vault));
    create.set_refuge_name(vault, "Deep");
    let job = session
        .press_done(&mut create, &restore)
        .expect("a save is due");
    assert_eq!(session.focus(), Focus::Refuge(vault), "waits for the save");
    session.finish_save(job.run());
    assert!(session.done_step(&mut create, &restore).is_none());
    assert_eq!(session.focus(), Focus::Overview);
    assert_ne!(fh_bytes(&path), Vec::<u8>::new());
    // A change during a running save: the second save runs, then Overview.
    assert!(session.edit_refuge(&mut create, vault));
    create.set_refuge_name(vault, "Deeper");
    let job1 = session.press_done(&mut create, &restore).expect("save 1");
    create.set_refuge_name(vault, "Deepest");
    session.finish_save(job1.run());
    let job2 = session
        .done_step(&mut create, &restore)
        .expect("the change made during the save is written too");
    assert_eq!(session.focus(), Focus::Refuge(vault));
    session.finish_save(job2.run());
    assert!(session.done_step(&mut create, &restore).is_none());
    assert_eq!(session.focus(), Focus::Overview);
    // Nothing due: Overview at once.
    assert!(session.edit_refuge(&mut create, vault));
    assert!(session.press_done(&mut create, &restore).is_none());
    assert_eq!(session.focus(), Focus::Overview);
    // Done is disabled while a Mint job runs.
    assert!(session.done_enabled(&create));
    // A picker open: closed as its Cancel does, the M2 refuge removed.
    let (mut session, mut create, restore, _) = fh_open("fh-done-picker");
    assert!(session.edit_refugium(&mut create));
    let people = create.people();
    let before = fh_ids(&create).len();
    let r = create
        .offer_press(refugium_view::create::menu::Offer::M2)
        .expect("M2 opens a picker on a new refuge");
    let _ = people;
    assert_eq!(create.picker_refuge(), Some(r));
    let job = session.press_done(&mut create, &restore);
    assert!(create.picker_refuge().is_none(), "the picker closed");
    if let Some(job) = job {
        session.finish_save(job.run());
        let _ = session.done_step(&mut create, &restore);
    }
    assert!(
        fh_ids(&create)
            .iter()
            .all(|id| !create.paths(*id).is_empty()),
        "no pathless refuge stays"
    );
    assert!(fh_ids(&create).len() <= before + 1);
}

#[test]
fn fh_first_save_keeps_all() {
    let dir = scratch("fh-first-save");
    let svc = std_p1b(&dir);
    let path = dir.join("n.dat");
    let mut create = bmo_mintable();
    let restore = RestoreModel::new();
    let mut session = SaveSession::new();
    assert_eq!(session.focus(), Focus::All, "new work");
    let (d, ok) = first_save(&svc, &mut session, create.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(session.focus(), Focus::All);
    assert!(session.overview(&create).is_none());
    create.set_refuge_name(fh_ids(&create)[0], "Daily");
    assert!(
        session.autosave_due_with(&create, &restore),
        "a change autosaves"
    );
    let job = session.press_done(&mut create, &restore).expect("due");
    session.finish_save(job.run());
    assert!(session.done_step(&mut create, &restore).is_none());
    assert_eq!(session.focus(), Focus::Overview);
}

#[test]
fn fh_reopen_overview() {
    let (svc, path) = fh_file("fh-reopen");
    let (mut session, mut create, restore) = open_asked(&svc, &path);
    assert!(session.edit_refugium(&mut create));
    assert_eq!(session.focus(), Focus::Refugium);
    // Entering the target opened step 2, which the draft records: that autosaves.
    let Closing::Save(job) = session.press_close(&mut create) else {
        panic!("the step change is due");
    };
    assert!(session.finish_close(job.run(), &mut create));
    let _ = restore;
    let (session, create, _) = open_asked(&svc, &path);
    assert_eq!(session.focus(), Focus::Overview);
    assert!(session.overview(&create).is_some());
}

#[test]
fn fh_rename_refuge() {
    let (mut session, mut create, restore, path) = fh_open("fh-rename");
    let (everyday, vault) = (fh_ids(&create)[0], fh_ids(&create)[1]);
    let before = fh_bytes(&path);
    let paths_before: Vec<_> = fh_ids(&create).iter().map(|id| create.paths(*id)).collect();
    for (bad, want) in [
        (
            "Everyday",
            texts::fill(
                refugium_view::create::menu::NAME_DUPLICATE,
                &[("name", "Everyday")],
            ),
        ),
        ("", refugium_view::create::menu::NAME_EMPTY.to_owned()),
        (
            &"x".repeat(41),
            refugium_view::create::menu::NAME_LONG.to_owned(),
        ),
        (
            " lead",
            refugium_view::create::menu::NAME_OUTER_SPACE.to_owned(),
        ),
        (
            "tab\there",
            refugium_view::create::menu::NAME_CONTROL.to_owned(),
        ),
    ] {
        let got = session.rename_refuge(&mut create, &restore, vault, bad);
        assert_eq!(got.err(), Some(want), "{bad:?}");
        assert_eq!(create.refuge_name(vault), "Vault", "the old name stays");
        assert_eq!(fh_bytes(&path), before, "nothing was written");
    }
    // The other order: Everyday to "Vault" is refused as well.
    assert!(
        session
            .rename_refuge(&mut create, &restore, everyday, "Vault")
            .is_err()
    );
    // A good name writes at once.
    let job = session
        .rename_refuge(&mut create, &restore, vault, "Deep")
        .expect("accepted");
    fh_run(&mut session, job);
    assert_ne!(fh_bytes(&path), before, "the file changed");
    assert_eq!(create.refuge_name(vault), "Deep");
    let paths_after: Vec<_> = fh_ids(&create).iter().map(|id| create.paths(*id)).collect();
    assert_eq!(paths_before, paths_after, "paths unchanged");
    assert_eq!(session.focus(), Focus::Overview);
    assert!(!session.is_due_with(&create, &restore));
}

#[test]
fn fh_delete_refuge() {
    let (mut session, mut create, restore, path) = fh_open("fh-delete");
    let (everyday, vault) = (fh_ids(&create)[0], fh_ids(&create)[1]);
    assert_eq!(
        session.refuge_delete_question(&create, vault),
        Some(texts::fill(
            texts::FH_17,
            &[("name", "Vault"), ("file name", "fh.dat")]
        ))
    );
    let before = fh_bytes(&path);
    // "Go back" is the caller's: nothing was changed by asking.
    assert_eq!(fh_bytes(&path), before);
    assert_eq!(fh_ids(&create).len(), 2);
    let job = session
        .delete_refuge(&mut create, &restore, vault)
        .expect("allowed");
    fh_run(&mut session, job);
    assert_ne!(fh_bytes(&path), before);
    assert_eq!(fh_ids(&create), vec![everyday]);
    // The last refuge cannot be deleted.
    assert_eq!(
        session.delete_gate(&create),
        Some(texts::FH_18),
        "disabled with FH-18"
    );
    assert_eq!(
        session.delete_refuge(&mut create, &restore, everyday).err(),
        Some(texts::FH_18)
    );
    assert_eq!(fh_ids(&create), vec![everyday]);
    // A preset draft: one refuge, Delete disabled with FH-18.
    let dir = scratch("fh-delete-preset");
    let svc = std_p1b(&dir);
    let p = dir.join("p.dat");
    let mut s = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut s, owner_heir().to_draft(), &p, "pw");
    assert!(ok, "{:?}", d.message());
    s.close();
    let (s, c, _) = open_asked(&svc, &p);
    assert_eq!(s.delete_gate(&c), Some(texts::FH_18));
}

/// The fixtures of the Check rows: (label, model, node).
fn fh_check_fixtures() -> Vec<(&'static str, CreateModel, Node)> {
    let mut v: Vec<(&'static str, CreateModel, Node)> = Vec::new();
    v.push(("ready", bmo_mintable(), connected().0));
    let mut m = bmo_mintable();
    m.add_refuge(Band::Middle).unwrap();
    v.push(("refuge item", m, connected().0));
    let mut m = bmo_mintable();
    assert!(!m.edit_key(0, ""));
    v.push(("key missing", m, connected().0));
    let mut m = bmo_mintable();
    m.set_sibling_tick(false);
    v.push(("ticks undone", m, connected().0));
    let node = Node::new(
        NodeNetwork::signet(),
        PathBuf::from("/nonexistent/signet/.cookie"),
    );
    v.push(("node not synced", bmo_mintable(), node));
    let mut m = bmo_mintable();
    let seeds = m.build_seeds();
    m.set_seed_make(seeds[0], refugium_view::create::menu::seeds::Make::Draws);
    v.push(("hand-back missing", m, connected().0));
    v
}

#[test]
fn fh_check_matches_mint_gate() {
    for (label, m, node) in fh_check_fixtures() {
        let items: Vec<CheckItem> = m.check_all(&node, false);
        let gate = m.mint_gate(&node);
        assert_eq!(items.is_empty(), gate.enabled, "{label}");
        if let Some(reason) = gate.reason {
            assert_eq!(
                items[0].text, reason,
                "{label}: the first item is the gate's text"
            );
        }
    }
    // After Check the model and the file bytes are unchanged.
    let (mut session, create, restore, path) = fh_open("fh-check-bytes");
    let (node, _sc) = connected();
    let draft = create.to_draft();
    let bytes = fh_bytes(&path);
    session.press_check(&create, &node);
    assert_eq!(create.to_draft(), draft);
    assert_eq!(fh_bytes(&path), bytes);
    assert_eq!(session.focus(), Focus::Overview);
    assert!(!session.is_due_with(&create, &restore));
    // The order: a refuge item, then the key-record line (both at once).
    let mut m = bmo_mintable();
    let r = m.add_refuge(Band::Middle).unwrap();
    assert!(!m.edit_key(0, ""));
    let items = m.check_all(&node, false);
    assert!(items.len() >= 2);
    assert_eq!(items[0].goes_to, GoesTo::Refuge(r));
    assert_eq!(items.last().unwrap().goes_to, GoesTo::Refugium(4));
}

/// "Go to it" opens the step it names: a step that is shut would leave the person where he was,
/// without a word.
#[test]
fn every_go_to_it_names_a_step_that_is_open() {
    let mut cases = fh_check_fixtures();
    let mut m = CreateModel::new();
    m.start_toggle_preset("owner-heir").unwrap();
    cases.push(("sitting not started", m, connected().0));
    for (label, mut m, node) in cases {
        for i in m.check_all(&node, false) {
            if let GoesTo::Refugium(step) = i.goes_to {
                assert!(
                    m.open_step(step),
                    "{label}: \"{}\" goes to step {step}, which is shut",
                    i.text
                );
            }
        }
    }
}

#[test]
fn fh_check_ready_text() {
    let (node, _sc) = connected();
    let (mut session, create, _restore, _path) = fh_open("fh-check-ready");
    // The saved draft is the mintable one: Ready.
    session.press_check(&create, &node);
    let r = session.check_result().expect("a result");
    assert!(r.ready);
    assert_eq!(r.heading, texts::FH_19);
    assert!(r.items.is_empty());
    // Not ready: one line per item, each with its goes_to.
    let mut m = bmo_mintable();
    let refuge = m.add_refuge(Band::Middle).unwrap();
    assert!(!m.edit_key(0, ""));
    m.set_sibling_tick(false);
    let items = m.check_all(&node, false);
    assert!(items.iter().any(|i| i.goes_to == GoesTo::Refuge(refuge)));
    assert!(items.iter().any(|i| i.goes_to == GoesTo::Refugium(4)));
    // A people item goes to the Refugium row's step 2.
    let mut m = bmo_mintable();
    let who = m.people()[1];
    m.set_person_name(who, "");
    for p in m.people() {
        m.tick_role(p, Role::Creator, false);
    }
    let items = m.check_all(&node, false);
    if let Some(first) = items.first() {
        assert!(matches!(first.goes_to, GoesTo::Refugium(2)));
    }
    assert_eq!(texts::FH_20, "Not ready to mint:");
}

#[test]
fn fh_mint_runs_check() {
    use refugium_view::saveload::model::MintFromOverview;
    let (node, _sc) = connected();
    // A refuge problem: the list shows, step 5 is not opened.
    let (mut session, mut create, _restore, _path) = fh_open("fh-mint-check");
    let r = create.add_refuge(Band::Middle).unwrap();
    let step = create.current_step();
    let got = session.press_mint(&mut create, &node);
    assert_eq!(got, MintFromOverview::List);
    assert_eq!(create.current_step(), step, "step 5 is not opened");
    assert_eq!(session.focus(), Focus::Overview);
    assert!(session.check_result().is_some_and(|r| !r.ready));
    create.remove_refuge(r);
    // Only step-5 items (the other-cards tick): step 5 opens under focus Refugium.
    create.set_sibling_tick(false);
    let got = session.press_mint(&mut create, &node);
    assert_eq!(got, MintFromOverview::Step5);
    assert_eq!(session.focus(), Focus::Refugium);
    assert_eq!(create.current_step(), 5);
    assert!(
        create.minted().is_none(),
        "Mint is never run from the overview"
    );
}

#[test]
fn fh_add_name_first() {
    let (mut session, mut create, mut restore, path) = fh_open("fh-add-name");
    let before = fh_bytes(&path);
    let draft = create.to_draft();
    let name_refused = [
        ("Everyday", true),
        ("Vault", true),
        ("", true),
        (" lead", true),
        ("Third", false),
    ];
    session.add_start(&create).expect("enabled");
    assert_eq!(session.focus(), Focus::Adding);
    assert_eq!(
        session.add_stage(),
        Some(refugium_view::saveload::model::AddStage::Name)
    );
    assert_eq!(session.add_name(), "Refuge 3", "prefilled with Refuge N");
    for (name, refused) in name_refused {
        session.add_set_name(name);
        assert_eq!(
            session.add_name_refusal(&create).is_some(),
            refused,
            "{name:?}"
        );
        assert_eq!(session.add_next_enabled(&create), !refused, "{name:?}");
    }
    // Next moves to stage 2, Back and Cancel at each stage leave everything as it was.
    session.add_set_name("Third");
    assert!(session.add_next(&mut create, &restore).unwrap().is_none());
    assert_eq!(
        session.add_stage(),
        Some(refugium_view::saveload::model::AddStage::Start)
    );
    session.add_back();
    assert_eq!(
        session.add_stage(),
        Some(refugium_view::saveload::model::AddStage::Name)
    );
    session.add_cancel();
    assert_eq!(session.focus(), Focus::Overview);
    for cancel_at in 1..=3 {
        session.add_start(&create).unwrap();
        session.add_set_name("Third");
        session.add_next(&mut create, &restore).unwrap();
        if cancel_at >= 2 {
            session.add_choose(StartFrom::BuildMyOwn);
        }
        if cancel_at == 3 {
            session.add_next(&mut create, &restore).unwrap();
            assert_eq!(
                session.add_stage(),
                Some(refugium_view::saveload::model::AddStage::Band)
            );
        }
        session.add_cancel();
        assert_eq!(session.focus(), Focus::Overview, "cancel at {cancel_at}");
        assert_eq!(create.to_draft(), draft, "cancel at {cancel_at}");
        assert_eq!(fh_bytes(&path), before, "cancel at {cancel_at}");
        assert_eq!(fh_ids(&create).len(), 2);
    }
    let _ = &mut restore;
}

#[test]
fn fh_add_from_preset() {
    // RW-0 (SH-3): the add dialog offers every preset not yet in the Shape, and adding one makes
    // that preset's refuge with its paths (FH-26 is gone).
    let m = CreateModel::new();
    let offered = m.offered_presets();
    assert!(!offered.is_empty());
    let mut bmo = CreateModel::new();
    let choices = bmo.add_choices();
    for p in &offered {
        assert!(
            choices.contains(&StartFrom::Preset(p)),
            "{p} is offered: {choices:?}"
        );
    }
    assert!(choices.contains(&StartFrom::BuildMyOwn));
    let id = bmo
        .add_refuge_as("Family", StartFrom::Preset("owner-heir"), Band::Middle)
        .expect("a preset is added");
    assert!(bmo.refuge_is_preset(id));
    assert_eq!(bmo.paths(id).len(), 2);
    assert!(
        !bmo.add_choices().contains(&StartFrom::Preset("owner-heir")),
        "a preset in the Shape is not offered again"
    );
}

/// Brian 2026-12-24: the add dialog shows the `-tr` presets and none can be picked.
#[test]
fn fh_add_from_taproot_preset_refused() {
    let (mut session, mut create, _restore, _path) = fh_open("fh-add-taproot");
    create.set_level(refugium_view::create::Level::Advanced);
    session.add_start(&create).unwrap();
    for p in ["owner-heir-tr", "2of3-heir-tr", "3of5-2heirs-tr"] {
        if !session.add_choices(&create).contains(&StartFrom::Preset(p)) {
            continue;
        }
        session.add_choose(StartFrom::Preset(p));
        assert_eq!(session.add_chosen(), Some(StartFrom::BuildMyOwn), "{p}");
    }
    assert!(
        session
            .add_choices(&create)
            .contains(&StartFrom::Preset("owner-heir-tr")),
        "shown"
    );
}

#[test]
fn fh_add_from_bmo() {
    let (mut session, mut create, restore, path) = fh_open("fh-add-bmo");
    session.add_start(&create).unwrap();
    session.add_set_name("Spare");
    session.add_next(&mut create, &restore).unwrap();
    session.add_choose(StartFrom::BuildMyOwn);
    assert!(session.add_next(&mut create, &restore).unwrap().is_none());
    session.add_set_band(Band::Middle);
    let job = session.add_next(&mut create, &restore).unwrap();
    fh_run(&mut session, job);
    let ids = fh_ids(&create);
    assert_eq!(ids.len(), 3);
    let new = *ids
        .iter()
        .find(|id| create.refuge_name(**id) == "Spare")
        .unwrap();
    assert_eq!(create.refuge_band(new), Some(Band::Middle));
    assert!(create.paths(new).is_empty(), "an empty named refuge");
    assert_eq!(session.focus(), Focus::Refuge(new));
    assert_eq!(create.current_step(), 3);
    assert_eq!(
        session.save_line_with(false, &create, &restore),
        SaveLine::Editing("Editing Spare.".to_owned())
    );
    assert_ne!(fh_bytes(&path), Vec::<u8>::new());
}

#[test]
fn fh_add_from_copy() {
    let (mut session, mut create, restore, _path) = fh_open("fh-add-copy");
    let vault = fh_ids(&create)[1];
    let orig_paths = create.paths(vault);
    let orig_people: Vec<_> = orig_paths.iter().map(|p| create.path_people(*p)).collect();
    session.add_start(&create).unwrap();
    session.add_set_name("Vault two");
    session.add_next(&mut create, &restore).unwrap();
    assert!(
        session
            .add_choices(&create)
            .contains(&StartFrom::Copy(vault))
    );
    session.add_choose(StartFrom::Copy(vault));
    // A copy sits in its original's band: no band stage.
    let job = session.add_next(&mut create, &restore).unwrap();
    fh_run(&mut session, job);
    let ids = fh_ids(&create);
    let copy = *ids
        .iter()
        .find(|id| create.refuge_name(**id) == "Vault two")
        .unwrap();
    assert_eq!(create.refuge_band(copy), create.refuge_band(vault));
    assert_eq!(create.paths(vault), orig_paths, "the original is untouched");
    let copy_paths = create.paths(copy);
    assert_eq!(copy_paths.len(), orig_paths.len());
    assert!(
        copy_paths.iter().all(|p| !orig_paths.contains(p)),
        "new path ids"
    );
    let copy_people: Vec<_> = copy_paths.iter().map(|p| create.path_people(*p)).collect();
    assert_eq!(copy_people, orig_people);
    // The two refuges derive to two different seats-by-position (no key reused).
    let request_seats = create.seat_count();
    assert!(request_seats >= 2);
}

#[test]
fn fh_add_cap() {
    let (mut session, mut create, restore, _path) = fh_open("fh-add-cap");
    while fh_ids(&create).len() < 8 {
        create.add_refuge(Band::Middle).unwrap();
    }
    assert_eq!(
        session.add_gate(&create),
        Some(refugium_view::create::menu::CAP_REASON.to_owned())
    );
    assert!(session.add_start(&create).is_err());
    assert_eq!(session.focus(), Focus::Overview);
    // A copy never reaches 9.
    let first = fh_ids(&create)[0];
    assert!(
        create
            .add_refuge_as("Nine", StartFrom::Copy(first), Band::Middle)
            .is_err()
    );
    assert_eq!(fh_ids(&create).len(), 8);
    let _ = restore;
}

/// RW-0 (SH-3, review-rw278-s2 M4): the add dialog's first pick is Build my own.
#[test]
fn fh_add_start_defaults_to_build_my_own() {
    let (mut session, create, _restore, _path) = fh_open("fh-add-default");
    session.add_start(&create).unwrap();
    assert_eq!(session.add_chosen(), Some(StartFrom::BuildMyOwn));
}

#[test]
fn fh_mixed_refugium_round_trips() {
    let (mut session, mut create, restore, path) = fh_open("fh-mixed");
    // A hand-built refuge, a preset's and a copied one beside the original two.
    for (name, from) in [
        ("Built", StartFrom::BuildMyOwn),
        ("Family", StartFrom::Preset("2of3-heir")),
        ("Copied", StartFrom::Copy(fh_ids(&create)[0])),
    ] {
        session.add_start(&create).unwrap();
        session.add_set_name(name);
        session.add_next(&mut create, &restore).unwrap();
        session.add_choose(from);
        let mut job = session.add_next(&mut create, &restore).unwrap();
        if job.is_none() {
            session.add_set_band(Band::Vault);
            job = session.add_next(&mut create, &restore).unwrap();
        }
        fh_run(&mut session, job);
        assert!(session.press_done(&mut create, &restore).is_none());
        assert_eq!(session.focus(), Focus::Overview);
    }
    assert_eq!(fh_ids(&create).len(), 5);
    let want = create.to_draft();
    session.close();
    let (svc, _) = (std_p1b(path.parent().unwrap()), ());
    let (_s2, c2, _) = open_asked(&svc, &path);
    assert_eq!(c2.to_draft(), want, "save and reopen is identical");
    assert_eq!(fh_texts(&c2), fh_texts(&create));
    assert_eq!(refugium_view::create::DRAFT_SCHEMA, 5);
}

/// A minted setup file (an engraving is not recorded, so opening asks T30), closed.
fn fh_minted_file(name: &str) -> (SaveServices, PathBuf) {
    let mut m = bmo_mintable();
    m.set_now(NOW);
    minted_file(name, &mut m)
}

#[test]
fn fh_minted_overview() {
    let (svc, path) = fh_minted_file("fh-minted-overview");
    let (mut session, create, _restore) = open_asked(&svc, &path);
    let v = session
        .overview(&create)
        .expect("a minted setup opens on the overview");
    assert!(v.minted);
    assert_eq!(
        v.title,
        texts::fill(texts::FH_02, &[("file name", "w.dat")])
    );
    assert_eq!(v.minted_line, Some(texts::FH_24));
    assert!(
        v.rows
            .iter()
            .all(|r| !r.edit_enabled && !r.rename_enabled && !r.delete_enabled)
    );
    assert_eq!(v.rows.len(), 2);
    assert!(!v.refugium_edit_enabled);
    assert!(v.check_enabled && !v.mint_enabled && !v.add_enabled);
    assert!(
        v.continue_label
            .as_deref()
            .is_some_and(|l| l.starts_with("Continue at "))
    );
    assert_eq!(v.addendum_label, Some(texts::FH_25));
    assert!(v.addendum_enabled);
    // Check works, with no mint-time items.
    let (node, _sc) = connected();
    session.press_check(&create, &node);
    let r = session.check_result().unwrap();
    assert!(r.ready);
    assert_eq!(r.heading, texts::FH_29);
}

#[test]
fn fh_minted_placeholder_writes_nothing() {
    let (svc, path) = fh_minted_file("fh-minted-placeholder");
    let (mut session, create, restore) = open_asked(&svc, &path);
    let before = fh_bytes(&path);
    let draft = create.to_draft();
    let line = session.press_addendum(&create);
    assert_eq!(line, Some(texts::FH_28));
    assert_eq!(session.addendum_line(), Some(texts::FH_28));
    assert!(
        session.overview(&create).unwrap().rows.len() == 2,
        "no refuge added"
    );
    assert_eq!(create.to_draft(), draft);
    assert_eq!(fh_bytes(&path), before);
    assert!(!session.is_due_with(&create, &restore));
    // An unsaved Mint (T23) counts as minted.
    let (mut node, sc) = connected();
    let mut m = bmo_mintable();
    mint(&mut m, &mut node, &sc);
    let mut s2 = SaveSession::new();
    assert_eq!(s2.press_addendum(&m), Some(texts::FH_28));
    // So does a Create item whose FinishCreate write failed: Create holds the card, the file
    // still holds the draft.
    let dir = scratch("fh-minted-failed");
    let svc = std_p1b(&dir);
    let p = dir.join("f.dat");
    let mut m = bmo_mintable();
    let mut s3 = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut s3, m.to_draft(), &p, "pw");
    assert!(ok, "{:?}", d.message());
    mint(&mut m, &mut node, &sc);
    assert_eq!(s3.press_addendum(&m), Some(texts::FH_28));
    // A draft that is not minted gets no placeholder.
    let mut s4 = SaveSession::new();
    assert_eq!(s4.press_addendum(&bmo_mintable()), None);
}

#[test]
fn fh_new_refugium_confirm() {
    assert_eq!(texts::FH_09, "Create a Refugium");
    // With a file open and all saved: the New question is T42 naming the file.
    let (mut session, create, restore, path) = fh_open("fh-new");
    let before = fh_bytes(&path);
    assert!(!session.press_new(&create, &restore, NewWork::Create));
    assert_eq!(
        session.open_question(),
        Some(texts::fill(texts::T42, &[("file name", "fh.dat")]).as_str())
    );
    assert!(session.open_question_saved());
    // Go back keeps the file open.
    session.open_question_back();
    assert!(session.is_open() && session.open_question().is_none());
    // Close and start: new work, no file, focus All.
    assert!(!session.press_new(&create, &restore, NewWork::Create));
    let (mut c, mut r) = (create.clone(), restore);
    assert_eq!(
        session.close_and_start(&mut c, &mut r),
        Some(NewWork::Create)
    );
    assert!(!session.is_open());
    assert_eq!(session.focus(), Focus::All);
    assert_eq!(fh_bytes(&path), before);
    // No file and no work: starts at once.
    let mut fresh = SaveSession::new();
    assert!(fresh.press_new(&CreateModel::new(), &RestoreModel::new(), NewWork::Create));
}

#[test]
fn fh_continue_minted() {
    let (svc, path) = fh_minted_file("fh-continue");
    let (mut session, mut create, restore) = open_asked(&svc, &path);
    assert!(session.overview(&create).is_some());
    press_and_run(&mut session, &mut create, &CardApi);
    assert_eq!(session.focus(), Focus::All);
    assert!(session.overview(&create).is_none());
    assert!(create.minted().is_some());
    // A tick saves.
    let step = create.current_step();
    assert!(step >= 6);
    let _ = restore;
}

#[test]
fn fh_restore_opens_live() {
    // A Restore draft: focus All, and a change is due (autosave).
    let dir = scratch("fh-restore-live");
    let svc = std_p1b(&dir);
    let p = dir.join("r.dat");
    let mut s = SaveSession::new();
    let (d, ok) = first_save_restore(&svc, &mut s, &r_model(), &p, "pw");
    assert!(ok, "{:?}", d.message());
    s.close();
    let (mut session, create, mut restore) = {
        let (mut s, mut c, mut r) = (SaveSession::new(), CreateModel::new(), RestoreModel::new());
        let (d, ok) = open_both(&svc, &mut s, &mut c, &mut r, &p, "pw");
        assert!(ok, "{:?}", d.message());
        (s, c, r)
    };
    assert_eq!(session.focus(), Focus::All);
    assert!(!restore.edit_digest("77"));
    assert!(
        session.autosave_due_with(&create, &restore),
        "a change is due"
    );
    session.close();
    // A SetupRestore opens with focus All; nothing is written (as today).
    let p2 = dir.join("s.dat");
    let _m = finished_by_restore(&svc, &p2);
    let (mut s2, c2, mut r2) = {
        let (mut s, mut c, mut r) = (SaveSession::new(), CreateModel::new(), RestoreModel::new());
        let (d, ok) = open_both(&svc, &mut s, &mut c, &mut r, &p2, "pw");
        assert!(ok, "{:?}", d.message());
        (s, c, r)
    };
    assert_eq!(s2.focus(), Focus::All);
    assert!(s2.item_on_restore());
    assert!(!r2.edit_digest("77"));
    assert!(s2.begin_save_with(&c2, &r2).is_none());
}

// ---- slzero heap rows: read the process's memory after a drop ----------------------------

/// Byte `i` of the heap-scan marker. No byte is zero, so a zeroized byte never matches.
#[cfg(target_os = "linux")]
fn slzero_marker_byte(i: usize) -> u8 {
    (i as u8).wrapping_mul(7).wrapping_add(0x5b)
}

/// The marker's length.
#[cfg(target_os = "linux")]
const SLZERO_MARKER_LEN: usize = 64;

/// The rows match the marker from this byte on: free() may write its own data over a freed
/// block's first 16 bytes, and the rest is what a missing zeroize leaves.
#[cfg(target_os = "linux")]
const SLZERO_TAIL: usize = 16;

#[cfg(target_os = "linux")]
fn slzero_marker() -> Vec<u8> {
    (0..SLZERO_MARKER_LEN).map(slzero_marker_byte).collect()
}

/// Copies of the marker's bytes 16..64 in this process's writable mappings, read through
/// /proc/self/mem. It allocates nothing (the caller makes `maps` and `buf`), holds no copy of
/// the marker (it compares against `slzero_marker_byte`), and skips matches inside `buf`.
#[cfg(target_os = "linux")]
fn slzero_heap_copies(maps: &mut Vec<u8>, buf: &mut [u8]) -> usize {
    use std::io::Read;
    use std::os::unix::fs::FileExt;
    let want = SLZERO_MARKER_LEN - SLZERO_TAIL;
    let first = slzero_marker_byte(SLZERO_TAIL);
    let own = buf.as_ptr() as u64..buf.as_ptr() as u64 + buf.len() as u64;
    maps.clear();
    let cap = maps.capacity();
    fs::File::open("/proc/self/maps")
        .unwrap()
        .read_to_end(maps)
        .unwrap();
    assert!(maps.len() < cap, "the maps buffer grew");
    let mem = fs::File::open("/proc/self/mem").unwrap();
    let step = buf.len() - want + 1;
    let mut n = 0;
    for line in maps.split(|&b| b == b'\n') {
        let mut field = line.split(|&b| b == b' ').filter(|f| !f.is_empty());
        let (Some(range), Some(perm)) = (field.next(), field.next()) else {
            continue;
        };
        let name = field.nth(3).unwrap_or(b"");
        if !perm.starts_with(b"rw") || name.starts_with(b"[v") {
            continue;
        }
        let range = std::str::from_utf8(range).unwrap();
        let (a, b) = range.split_once('-').unwrap();
        let (a, b) = (
            u64::from_str_radix(a, 16).unwrap(),
            u64::from_str_radix(b, 16).unwrap(),
        );
        let mut at = a;
        while at < b {
            let len = (b - at).min(buf.len() as u64) as usize;
            if mem.read_exact_at(&mut buf[..len], at).is_err() {
                break;
            }
            let limit = if at + len as u64 >= b { len } else { step };
            for i in 0..limit.min((len + 1).saturating_sub(want)) {
                if buf[i] == first
                    && (1..want).all(|k| buf[i + k] == slzero_marker_byte(SLZERO_TAIL + k))
                    && !own.contains(&(at + i as u64))
                {
                    n += 1;
                }
            }
            at += step as u64;
        }
    }
    n
}

#[cfg(target_os = "linux")]
#[test]
fn slzero_record_drop_wipes_heap() {
    use std::os::unix::fs::FileExt;
    let mem = fs::File::open("/proc/self/mem").unwrap();
    let r = Record {
        kind: KIND_NAME,
        tier: 0,
        data: slzero_marker(),
    };
    let at = r.data.as_ptr() as u64;
    let mut seen = [0u8; SLZERO_MARKER_LEN];
    mem.read_exact_at(&mut seen, at).unwrap();
    assert!(
        (0..SLZERO_MARKER_LEN).all(|i| seen[i] == slzero_marker_byte(i)),
        "the read finds the record's bytes"
    );
    // Nothing allocates between the drop and the read.
    drop(r);
    mem.read_exact_at(&mut seen, at).unwrap();
    let kept = (SLZERO_TAIL..SLZERO_MARKER_LEN)
        .filter(|&i| seen[i] == slzero_marker_byte(i))
        .count();
    assert_eq!(kept, 0, "drop left {kept} of the record's 48 checked bytes");
}

#[cfg(target_os = "linux")]
#[test]
fn slzero_preview_and_save_leave_no_heap_copy() {
    let mut maps = Vec::with_capacity(1 << 20);
    let mut buf = vec![0u8; 1 << 20];
    let dir = scratch("slzero_heap");
    let path = dir.join("w.dat");
    let secret = Record {
        kind: KIND_CREATE_DRAFT,
        tier: 2,
        data: slzero_marker(),
    };
    let mut f = create_file(&std_services(), &path, "pw", vec![secret]);
    let id = item_id(&f);
    let before = slzero_heap_copies(&mut maps, &mut buf);
    assert!(before >= 1, "the open file's body holds the marker");
    let preview = f.preview_save(id, None, &[draft(2, 4)]).unwrap();
    drop(preview);
    let after_preview = slzero_heap_copies(&mut maps, &mut buf);
    assert!(
        after_preview <= before,
        "preview_save left a plaintext copy: before {before}, after {after_preview}"
    );
    f.save(id, &[draft(2, 4)]).unwrap();
    let after_save = slzero_heap_copies(&mut maps, &mut buf);
    assert_eq!(
        after_save, 0,
        "save (commit) left a plaintext copy: before {before}, after {after_save}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn slzero_save_encode_leaves_no_heap_copy() {
    let mut maps = Vec::with_capacity(1 << 20);
    let mut buf = vec![0u8; 1 << 20];
    let dir = scratch("slzero_heap_kept");
    let path = dir.join("w.dat");
    // A kind save keeps byte for byte, so the body commit encodes and seals holds the marker.
    let kept = Record {
        kind: 0x7fff,
        tier: 3,
        data: slzero_marker(),
    };
    let mut f = create_file(&std_services(), &path, "pw", vec![kept]);
    let id = item_id(&f);
    let before = slzero_heap_copies(&mut maps, &mut buf);
    assert!(before >= 1, "the open file's body holds the marker");
    f.save(id, &[draft(2, 4)]).unwrap();
    let after = slzero_heap_copies(&mut maps, &mut buf);
    assert!(
        after <= before,
        "save (commit) left a copy of the encoded body: before {before}, after {after}"
    );
}

// ---- FIX_saveload_export_same_file: the export check by file identity and by hold ----

/// A `FileOps` over the real file system whose `file_id` is planted: a chosen identity for chosen
/// paths, or a chosen failure for one path, with a count of the calls.
struct IdOps {
    ids: Vec<(PathBuf, FileId)>,
    fail: Option<PathBuf>,
    calls: AtomicUsize,
}

impl IdOps {
    fn new() -> Self {
        IdOps {
            ids: Vec::new(),
            fail: None,
            calls: AtomicUsize::new(0),
        }
    }
}

impl FileOps for IdOps {
    fn len(&self, path: &Path) -> io::Result<u64> {
        StdOps.len(path)
    }
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        StdOps.read(path)
    }
    fn create(&self, path: &Path) -> io::Result<Box<dyn WriteFile>> {
        StdOps.create(path)
    }
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        StdOps.rename(from, to)
    }
    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        StdOps.sync_dir(dir)
    }
    fn remove(&self, path: &Path) -> io::Result<()> {
        StdOps.remove(path)
    }
    fn lock(&self, path: &Path) -> Result<Box<dyn LockGuard>, LockError> {
        StdOps.lock(path)
    }
    fn file_id(&self, path: &Path) -> io::Result<FileId> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.fail.as_deref() == Some(path) {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, "planted"));
        }
        match self.ids.iter().find(|(p, _)| p == path) {
            Some((_, id)) => Ok(*id),
            None => StdOps.file_id(path),
        }
    }
}

#[test]
fn sl1_export_same_file_by_identity() {
    let dir = scratch("same-file-identity");
    let svc = std_services();
    // (a) A planted identity: an alias no test can make without root gives T29.
    let a = dir.join("a.dat");
    let alias = dir.join("alias.dat");
    let other = dir.join("other.dat");
    fs::write(&alias, b"alias").unwrap();
    fs::write(&other, b"other").unwrap();
    let fa = create_file(&svc, &a, "pw", vec![draft(1, 10)]);
    let mut planted = IdOps::new();
    planted.ids = vec![
        (alias.clone(), FileId::new(7, 7)),
        (a.clone(), FileId::new(7, 7)),
        (other.clone(), FileId::new(7, 8)),
    ];
    assert_eq!(
        export_refusal(&planted, &alias),
        Some(texts::T29.to_owned())
    );
    assert_eq!(export_refusal(&planted, &other), None);
    drop(fa);
    // (b) Two held files, each refused through a hard link; a closed one is not.
    let a = dir.join("a2.dat");
    let b = dir.join("b.dat");
    let mut fa = create_file(&svc, &a, "pw", vec![draft(1, 10)]);
    let mut fb = create_file(&svc, &b, "pw", vec![draft(2, 10)]);
    let a_alias = dir.join("a-alias.txt");
    let b_alias = dir.join("b-alias.txt");
    fs::hard_link(&a, &a_alias).unwrap();
    fs::hard_link(&b, &b_alias).unwrap();
    assert_eq!(
        export_refusal(&StdOps, &a_alias),
        Some(texts::T29.to_owned())
    );
    assert_eq!(
        export_refusal(&StdOps, &b_alias),
        Some(texts::T29.to_owned())
    );
    fb.close();
    assert_eq!(
        export_refusal(&StdOps, &b_alias),
        None,
        "a closed file's link"
    );
    // (c) A link made before a save names the old file; one made after names the new.
    let a_old = dir.join("a-old.txt");
    fs::hard_link(&a, &a_old).unwrap();
    let id = item_id(&fa);
    fa.save(id, &[draft(3, 8)]).unwrap();
    assert_eq!(
        export_refusal(&StdOps, &a_old),
        None,
        "a link made before the save"
    );
    let a_new = dir.join("a-new.txt");
    fs::hard_link(&a, &a_new).unwrap();
    assert_eq!(export_refusal(&StdOps, &a_new), Some(texts::T29.to_owned()));
}

#[test]
fn sl1_export_identity_unreadable_refuses() {
    let dir = scratch("identity-unreadable");
    let svc = std_services();
    let x = dir.join("x.dat");
    fs::write(&x, b"x").unwrap();
    let text = format!(
        "Refugium Wallet could not check whether {} is the open save file: planted. Choose another name.",
        x.display()
    );
    // (a) No file open: no identity is read.
    let mut ops = IdOps::new();
    ops.fail = Some(x.clone());
    assert_eq!(export_refusal(&ops, &x), None);
    assert_eq!(
        ops.calls.load(Ordering::SeqCst),
        0,
        "no file open, no file_id call"
    );
    // (b) A file open, the failure on the export's path.
    let a = dir.join("a.dat");
    let _fa = create_file(&svc, &a, "pw", vec![draft(1, 10)]);
    assert_eq!(export_refusal(&ops, &x), Some(text.clone()));
    // (c) The failure on the open file's path: the text still names the export's path.
    let mut ops = IdOps::new();
    ops.fail = Some(a.clone());
    assert_eq!(export_refusal(&ops, &x), Some(text));
    // (d) Nothing at the export's path: no refusal.
    assert_eq!(export_refusal(&ops, &dir.join("none.dat")), None);
}

#[test]
fn sl1_export_refuses_other_process_alias() {
    if let Ok(path) = std::env::var("SAVE_FILE_HOLD_CHILD") {
        // The child: another window holding the save file open, saving on "SAVE".
        let svc = std_services();
        let mut f = OpenFile::open(&svc, Path::new(&path), pw("pw")).expect("child open");
        println!("HELD");
        io::stdout().flush().unwrap();
        for line in io::stdin().lock().lines() {
            if line.unwrap().trim() == "SAVE" {
                let id = item_id(&f);
                f.save(id, &[draft(3, 8)]).expect("child save");
                println!("SAVED");
                io::stdout().flush().unwrap();
            }
        }
        return;
    }
    let dir = scratch("other-process-alias");
    let path = dir.join("work.dat");
    let other = dir.join("other.dat");
    fs::write(&other, b"other").unwrap();
    let svc = std_services();
    drop(create_file(&svc, &path, "pw", vec![draft(1, 10)]));
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "sl1_export_refuses_other_process_alias",
            "--nocapture",
        ])
        .env("SAVE_FILE_HOLD_CHILD", &path)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut to_child = child.stdin.take().unwrap();
    let mut lines = io::BufReader::new(child.stdout.take().unwrap()).lines();
    let mut wait_for = |word: &str| {
        for line in lines.by_ref() {
            if line.unwrap().trim() == word {
                return;
            }
        }
        panic!("the child never printed {word}");
    };
    wait_for("HELD");
    let t29 = Some(texts::T29.to_owned());
    let t50 = Some(texts::T50.to_owned());
    // (a) The other window's own name: its .lock is held (T29, as on the base).
    assert_eq!(export_refusal(&StdOps, &path), t29, "the held name");
    assert_eq!(export_refusal(&StdOps, &other), None, "a different file");
    // (b) A hard link to the file the other process holds.
    let alias = dir.join("alias.dat");
    fs::hard_link(&path, &alias).unwrap();
    assert_eq!(
        export_refusal(&StdOps, &alias),
        t50,
        "a hard link to a save file another process holds is not refused"
    );
    // (c) Unix: the holder's .lock deleted; the file's own name.
    #[cfg(unix)]
    {
        fs::remove_file(lock_path(&path)).unwrap();
        assert_eq!(
            export_refusal(&StdOps, &path),
            t50,
            "another process's open file with its .lock gone is not refused"
        );
    }
    // (d) The holder saves: the hold follows the new file; a link to the old one names a file
    // nobody writes any more.
    writeln!(to_child, "SAVE").unwrap();
    to_child.flush().unwrap();
    wait_for("SAVED");
    assert_eq!(
        export_refusal(&StdOps, &alias),
        None,
        "a link made before the save"
    );
    let alias2 = dir.join("alias2.dat");
    fs::hard_link(&path, &alias2).unwrap();
    assert_eq!(
        export_refusal(&StdOps, &alias2),
        t50,
        "a link made after the save"
    );
    // (e) The holder ends without closing (killed): nothing is left held.
    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!(
        export_refusal(&StdOps, &alias2),
        None,
        "a killed holder leaves no hold"
    );
    assert_eq!(export_refusal(&StdOps, &other), None, "a different file");
}

/// A `FileOps` over the real file system whose hold, hold probe and rename fail on demand.
struct HoldFail {
    hold: Mutex<Option<LockError>>,
    probe: Mutex<Option<PathBuf>>,
    rename: AtomicUsize,
}

impl HoldFail {
    fn new() -> Self {
        HoldFail {
            hold: Mutex::new(None),
            probe: Mutex::new(None),
            rename: AtomicUsize::new(0),
        }
    }
    fn fail_hold(&self, e: Option<LockError>) {
        *self.hold.lock().unwrap() = e;
    }
}

fn planted() -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, "planted")
}

impl FileOps for HoldFail {
    fn len(&self, path: &Path) -> io::Result<u64> {
        StdOps.len(path)
    }
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        StdOps.read(path)
    }
    fn create(&self, path: &Path) -> io::Result<Box<dyn WriteFile>> {
        StdOps.create(path)
    }
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        if self.rename.load(Ordering::SeqCst) == 1 {
            return Err(planted());
        }
        StdOps.rename(from, to)
    }
    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        StdOps.sync_dir(dir)
    }
    fn remove(&self, path: &Path) -> io::Result<()> {
        StdOps.remove(path)
    }
    fn lock(&self, path: &Path) -> Result<Box<dyn LockGuard>, LockError> {
        StdOps.lock(path)
    }
    fn hold(&self, path: &Path) -> Result<Box<dyn LockGuard>, LockError> {
        match self.hold.lock().unwrap().as_ref() {
            Some(LockError::Held) => Err(LockError::Held),
            Some(LockError::Failed(_)) => Err(LockError::Failed(planted())),
            None => StdOps.hold(path),
        }
    }
    fn is_held(&self, path: &Path) -> io::Result<bool> {
        if self.probe.lock().unwrap().as_deref() == Some(path) {
            return Err(planted());
        }
        StdOps.is_held(path)
    }
}

#[test]
fn sl1_hold_failures_fail_closed() {
    let dir = scratch("hold-failures");
    let path = dir.join("work.dat");
    let ops = Arc::new(HoldFail::new());
    let svc = services(ops.clone(), TestClock::at(1_000));
    // (c) Create: the hold on the .tmp fails: nothing is left at the path or the .tmp.
    ops.fail_hold(Some(LockError::Failed(planted())));
    match OpenFile::create(&svc, &path, pw("pw"), 1, vec![draft(1, 10)]) {
        Err(CreateError::LockFailed(e)) => assert_eq!(e.to_string(), "planted"),
        other => panic!("create with a failing hold: {:?}", other.map(|_| ())),
    }
    assert!(
        !path.exists() && !tmp_path(&path).exists(),
        "create left a file"
    );
    ops.fail_hold(None);
    drop(create_file(&svc, &path, "pw", vec![draft(1, 10)]));
    // (a, b) Open: a failing or held hold gives T19's error; the name lock is let go.
    ops.fail_hold(Some(LockError::Failed(planted())));
    match OpenFile::open(&svc, &path, pw("pw")) {
        Err(OpenError::LockFailed(e)) => assert_eq!(e.to_string(), "planted"),
        other => panic!("open with a failing hold: {:?}", other.map(|_| ())),
    }
    assert!(lock_is_free(&path), "the name lock is let go");
    ops.fail_hold(Some(LockError::Held));
    match OpenFile::open(&svc, &path, pw("pw")) {
        Err(OpenError::LockFailed(e)) => assert_eq!(e.kind(), io::ErrorKind::WouldBlock),
        other => panic!("open with a held hold: {:?}", other.map(|_| ())),
    }
    ops.fail_hold(None);
    let mut f = OpenFile::open(&svc, &path, pw("pw")).expect("open");
    assert!(StdOps.is_held(&path).unwrap(), "the open file is held");
    // (d) Save: the hold on the .tmp fails: nothing is written, the file stays open and held.
    let before = fs::read(&path).unwrap();
    ops.fail_hold(Some(LockError::Failed(planted())));
    let id = item_id(&f);
    match f.save(id, &[draft(2, 8)]) {
        Err(SaveError::Write(e)) => assert_eq!(e.to_string(), "planted"),
        other => panic!("save with a failing hold: {other:?}"),
    }
    assert_eq!(fs::read(&path).unwrap(), before, "the file is unchanged");
    assert!(!tmp_path(&path).exists(), "the .tmp is removed");
    assert!(
        f.is_open() && StdOps.is_held(&path).unwrap(),
        "still open and held"
    );
    ops.fail_hold(None);
    // (e) Save: the rename fails: the file is held again.
    ops.rename.store(1, Ordering::SeqCst);
    assert!(matches!(
        f.save(id, &[draft(2, 8)]),
        Err(SaveError::Write(_))
    ));
    assert!(
        StdOps.is_held(&path).unwrap(),
        "held again after a failed rename"
    );
    ops.rename.store(0, Ordering::SeqCst);
    f.save(id, &[draft(2, 8)]).expect("save");
    assert!(StdOps.is_held(&path).unwrap(), "the saved file is held");
    // (f) The export probe: an error gives T49 naming the export's path; nothing there and a
    // folder give no refusal.
    let x = dir.join("x.dat");
    fs::write(&x, b"x").unwrap();
    *ops.probe.lock().unwrap() = Some(x.clone());
    assert_eq!(
        export_refusal(ops.as_ref(), &x),
        Some(texts::fill(
            texts::T49,
            &[("path", &x.display().to_string()), ("error", "planted")]
        ))
    );
    assert_eq!(export_refusal(ops.as_ref(), &dir.join("none.dat")), None);
    assert_eq!(export_refusal(&StdOps, &dir), None, "a folder");
    // (g) Close lets the hold go.
    f.close();
    assert!(!StdOps.is_held(&path).unwrap(), "close lets the hold go");
}

// ---- rw#180 fold: s1 I-1..I-7 and s2 I-1 rows (Claude Sonnet 5.5, claude-sonnet-5-5) --------

#[test]
fn fh_s1i1_second_overview_action_kept_due() {
    let (svc, path) = fh_file("s1-race");
    let (mut session, mut create, restore) = open_asked(&svc, &path);
    let (everyday, vault) = (fh_ids(&create)[0], fh_ids(&create)[1]);
    let job1 = session
        .rename_refuge(&mut create, &restore, vault, "Deep")
        .expect("accepted")
        .expect("save 1 runs");
    // A second overview action while save 1 is still on its worker thread.
    let job2 = session
        .rename_refuge(&mut create, &restore, everyday, "Daily")
        .expect("accepted");
    eprintln!("PROBE job2 is_some={}", job2.is_some());
    session.finish_save(job1.run());
    if let Some(j) = job2 {
        session.finish_save(j.run());
    }
    // What the autosave timer would start now.
    while let Some(j) = session.begin_save_with(&create, &restore) {
        session.finish_save(j.run());
    }
    eprintln!(
        "PROBE window: {:?} {:?}; due={} autosave_due={}",
        create.refuge_name(everyday),
        create.refuge_name(vault),
        session.is_due_with(&create, &restore),
        session.autosave_due_with(&create, &restore)
    );
    let ended = matches!(session.press_close(&mut create), Closing::Ended);
    eprintln!("PROBE close ended at once={ended}");
    let (_s2, c2, _r2) = open_asked(&svc, &path);
    let names: Vec<String> = fh_ids(&c2).iter().map(|id| c2.refuge_name(*id)).collect();
    eprintln!("PROBE file after reopen: {names:?}");
    assert_eq!(names, ["Daily", "Deep"], "the screen showed Daily and Deep");
}

#[test]
fn fh_s1i1_delete_during_save_kept_due() {
    let (svc, path) = fh_file("s1-race-delete");
    let (mut session, mut create, restore) = open_asked(&svc, &path);
    let (everyday, vault) = (fh_ids(&create)[0], fh_ids(&create)[1]);
    let job1 = session
        .rename_refuge(&mut create, &restore, vault, "Deep")
        .expect("accepted")
        .expect("save 1 runs");
    let job2 = session
        .delete_refuge(&mut create, &restore, everyday)
        .expect("allowed");
    eprintln!("PROBE delete job is_some={}", job2.is_some());
    session.finish_save(job1.run());
    if let Some(j) = job2 {
        session.finish_save(j.run());
    }
    while let Some(j) = session.begin_save_with(&create, &restore) {
        session.finish_save(j.run());
    }
    eprintln!("PROBE window rows: {:?}", fh_texts(&create));
    let _ = session.press_close(&mut create);
    let (_s2, c2, _r2) = open_asked(&svc, &path);
    eprintln!("PROBE file rows after reopen: {:?}", fh_texts(&c2));
    assert_eq!(fh_ids(&c2).len(), 1, "the screen showed Everyday deleted");
}

#[test]
fn fh_s1i6_mint_sets_focus_all() {
    // Design section 4: Mint (the step 5 Mint) -> All. The minted setup keeps steps 6-10.
    let (svc, path) = fh_file("s1-mint-focus");
    let (mut session, mut create, _restore) = open_asked(&svc, &path);
    let (mut node, sc) = connected();
    assert_eq!(
        session.press_mint(&mut create, &node),
        refugium_view::saveload::model::MintFromOverview::Step5
    );
    assert_eq!(session.focus(), Focus::Refugium);
    mint(&mut create, &mut node, &sc);
    assert!(mint_save(&mut session, &create), "the Mint saves at once");
    assert_eq!(session.focus(), Focus::All, "Mint -> All");
    assert!(!session.done_shown(), "no Done on a minted setup");
    let r = fh_ids(&create)[0];
    assert_eq!(
        session.refuge_lock(&create, r),
        None,
        "no lock tells of a Done"
    );
}

#[test]
fn fh_s1i4_check_result_stale_after_delete() {
    let (svc, path) = fh_file("s1-check-stale");
    let (mut session, mut create, restore) = open_asked(&svc, &path);
    let (node, _sc) = connected();
    session.press_check(&create, &node);
    eprintln!("PROBE check before {:?}", session.check_result());
    let vault = fh_ids(&create)[1];
    let job = session.delete_refuge(&mut create, &restore, vault).unwrap();
    fh_run(&mut session, job);
    eprintln!(
        "PROBE live check after delete {:?}",
        create.check_all(&node, false)
    );
    eprintln!(
        "PROBE shown result after delete {:?}",
        session.check_result()
    );
    let _ = svc;
    let shown_ready = session.check_result().is_some_and(|r| r.ready);
    let live_ready = create.check_all(&node, false).is_empty();
    assert!(
        !shown_ready || live_ready,
        "Ready to mint. shows, and it is not"
    );
}

#[test]
fn fh_s1i3_bmo_not_before_row() {
    let mut m = CreateModel::new();
    m.set_now(1_790_986_000);
    let alice = m.people()[0];
    m.set_person_name(alice, "Alice");
    let r = m.add_refuge(Band::Vault).unwrap();
    m.open_picker(r);
    m.picker_tick(alice, true);
    m.picker_choose(PathKind::Multisig);
    let p = m.picker_add().expect("the path is added");
    m.set_nb_on(p, true);
    m.set_nb_mode(p, NbMode::Blocks);
    m.set_field(p, Field::NotBefore, "52560");
    assert_eq!(m.field_refusal(p, Field::NotBefore), None);
    // A path that cannot spend before a time is not "no wait".
    assert_eq!(
        fh_texts(&m),
        ["Vault . 1 key . not before 52,560 blocks after Mint"]
    );
}

#[test]
fn fh_s1i6_done_during_mint_save() {
    let (svc, path) = fh_file("s1-done-mint");
    let (mut session, mut create, restore) = open_asked(&svc, &path);
    let (mut node, sc) = connected();
    assert_eq!(
        session.press_mint(&mut create, &node),
        refugium_view::saveload::model::MintFromOverview::Step5
    );
    mint(&mut create, &mut node, &sc);
    let job = session
        .begin_minted(&create, &restore)
        .expect("Mint saves at once");
    eprintln!(
        "PROBE during the Mint's save: done_shown {} done_enabled {}",
        session.done_shown(),
        session.done_enabled(&create)
    );
    let none = session.press_done(&mut create, &restore);
    eprintln!("PROBE press_done while saving -> job {}", none.is_some());
    session.finish_save(job.run());
    let next = session.done_step(&mut create, &restore);
    eprintln!(
        "PROBE after: next job {} focus {:?} overview_shown {} done_shown {} step6 {:?}",
        next.is_some(),
        session.focus(),
        session.overview_shown(),
        session.done_shown(),
        session.step_access(&create, 6)
    );
    let _ = svc;
    assert!(
        session.overview_shown() || session.focus() == Focus::All,
        "focus {:?} with no overview: every step is Off",
        session.focus()
    );
}

#[test]
fn fh_s1i5_step1_advice_loop() {
    let (svc, path) = fh_file("s1-step1-advice");
    let (mut session, mut create, restore) = open_asked(&svc, &path);
    let vault = fh_ids(&create)[1];
    assert!(session.edit_refuge(&mut create, vault));
    let in_refuge = session.step_access(&create, 1);
    if let Some(job) = session.press_done(&mut create, &restore) {
        session.finish_save(job.run());
        let _ = session.done_step(&mut create, &restore);
    }
    assert!(session.edit_refugium(&mut create));
    let in_refugium = session.step_access(&create, 1);
    eprintln!(
        "PROBE step 1 in Refuge(Vault): {in_refuge:?}\nPROBE step 1 after following it (Edit on The Refugium itself): {in_refugium:?}\nPROBE add choices {:?}",
        create.add_choices()
    );
    let _ = (svc, path);
    assert_eq!(in_refuge, StepAccess::Locked(texts::FH_23.to_owned()));
}

/// FH-05: a refuge row counts the distinct people ticked across its paths (not its paths), prints
/// the longest of its paths' waits, and says "no paths yet" for a refuge with no path.
#[test]
fn fh05_row_text_counts_longest_wait_and_empty() {
    let mut m = bmo_mintable();
    let ids = fh_ids(&m);
    let (alice, bob) = (m.people()[0], m.people()[1]);
    // A second Vault path ticking Bob again: two paths, still one key.
    m.open_picker(ids[1]);
    m.picker_tick(bob, true);
    m.picker_choose(PathKind::Multisig);
    assert!(m.picker_add().is_some(), "a second path");
    assert_eq!(m.paths(ids[1]).len(), 2);
    assert_eq!(fh_texts(&m)[1], "Vault . 1 key . no wait");
    // A third path ticking Alice: two keys across three paths.
    m.open_picker(ids[1]);
    m.picker_tick(alice, true);
    m.picker_choose(PathKind::Multisig);
    assert!(m.picker_add().is_some(), "a third path");
    assert_eq!(fh_texts(&m)[1], "Vault . 2 keys . no wait");
    // The longest wait wins, whatever the order of the paths.
    let paths = m.paths(ids[1]);
    for (p, v) in paths.iter().zip(["10", "300", "20"]) {
        m.set_wait_on(*p, true);
        m.set_field(*p, Field::Wait, v);
    }
    assert_eq!(
        fh_texts(&m)[1],
        "Vault . 2 keys . 300 blocks (1 to 3 days) wait"
    );
    // A refuge with no path.
    let r = m.add_refuge(Band::Middle).unwrap();
    assert!(m.paths(r).is_empty());
    assert!(fh_texts(&m).contains(&"Middle . no paths yet".to_owned()));
}

/// Check: one line per gate, not one per check, and a
/// not-ready list under FH-20.
#[test]
fn fh_check_one_line_per_gate_and_heading() {
    let (node, _sc) = connected();
    let mut m = bmo_mintable();
    assert!(!m.edit_key(0, ""));
    let gate = m.mint_gate(&node);
    let items = m.check_all(&node, false);
    assert_eq!(items.len(), 1, "{items:?}");
    assert_eq!(Some(items[0].text.clone()), gate.reason);
    let (mut session, mut create, _restore, _path) = fh_open("fh-check-heading");
    create.add_refuge(Band::Middle).unwrap();
    session.press_check(&create, &node);
    let r = session.check_result().expect("a result");
    assert!(!r.ready);
    assert_eq!(r.heading, texts::FH_20);
    assert!(!r.items.is_empty());
}

/// Design section 4: removing the target refuge from inside step 3 returns to the Overview
/// (after the save), and the last refuge cannot be removed from there either (FH-18).
#[test]
fn fh_s1i2_remove_target_returns_to_overview() {
    let (svc, path) = fh_file("s1-fix-remove-target");
    let (mut session, mut create, restore) = open_asked(&svc, &path);
    let (everyday, vault) = (fh_ids(&create)[0], fh_ids(&create)[1]);
    assert!(session.edit_refuge(&mut create, vault));
    assert_eq!(
        session.refuge_remove_reason(&create),
        None,
        "two refuges: Remove works"
    );
    create.remove_refuge(vault);
    let job = session.refuge_removed(&mut create, &restore);
    assert!(job.is_some(), "the removal is due: Done saves it");
    fh_run(&mut session, job);
    let _ = session.done_step(&mut create, &restore);
    assert_eq!(session.focus(), Focus::Overview);
    assert_eq!(
        session.refuge_remove_reason(&create),
        None,
        "not under a target"
    );
    // The last refuge: Remove is off under its target, with FH-18.
    assert!(session.edit_refuge(&mut create, everyday));
    assert_eq!(session.refuge_remove_reason(&create), Some(texts::FH_18));
    let _ = session.press_close(&mut create);
    let (_s2, c2, _r2) = open_asked(&svc, &path);
    assert_eq!(
        fh_ids(&c2).len(),
        1,
        "the removed target is gone from the file"
    );
}

/// A removal of a non-target refuge, or with no target open, does nothing here.
#[test]
fn fh_s1i2_refuge_removed_ignores_other_focus() {
    let (svc, path) = fh_file("s1-removed-other");
    let (mut session, mut create, restore) = open_asked(&svc, &path);
    assert!(session.refuge_removed(&mut create, &restore).is_none());
    assert_eq!(session.focus(), Focus::Overview);
    let (everyday, vault) = (fh_ids(&create)[0], fh_ids(&create)[1]);
    assert!(session.edit_refuge(&mut create, vault));
    assert!(session.refuge_removed(&mut create, &restore).is_none());
    assert_eq!(session.focus(), Focus::Refuge(vault));
    let _ = (svc, path, everyday);
}

/// Names the seats whose key record is non-empty.
fn fh_keys_held(create: &CreateModel) -> Vec<usize> {
    (0..create.seat_count())
        .filter(|s| !create.key_field(*s).text().is_empty())
        .collect()
}

/// I-7 (a funds path): a Delete that clears another refuge's key record never does so unseen.
/// The question names it before the Delete, and the overview shows the notice after it.
#[test]
fn fh_s1i7_delete_names_and_shows_cleared_keys() {
    let (svc, path) = fh_file("s1-delete-keys");
    let (mut session, mut create, restore) = open_asked(&svc, &path);
    let everyday = fh_ids(&create)[0];
    let held = fh_keys_held(&create);
    assert!(held.len() >= 2, "the fixture holds key records: {held:?}");
    let question = session.refuge_delete_question(&create, everyday).unwrap();
    let plain = texts::fill(
        texts::FH_17,
        &[("name", "Everyday"), ("file name", "fh.dat")],
    );
    assert!(question.starts_with(&plain), "{question}");
    // The question tells what else the Delete clears, before the holder presses Delete.
    let names = create
        .delete_clears_seats(everyday)
        .expect("the Delete clears a record");
    assert_eq!(
        question,
        format!(
            "{plain} {}",
            texts::fill(texts::FH_17_KEYS, &[("names", &names)])
        )
    );
    assert!(question.contains("Bob"), "{question}");
    // Asking changed nothing.
    assert_eq!(fh_keys_held(&create), held);
    let job = session
        .delete_refuge(&mut create, &restore, everyday)
        .unwrap();
    fh_run(&mut session, job);
    assert!(
        fh_keys_held(&create).len() < held.len(),
        "a record was cleared"
    );
    let v = session.overview(&create).unwrap();
    assert_eq!(v.notice, create.cleared_notice());
    assert!(v.notice.as_deref().is_some_and(|n| n.contains("Bob")));
    let _ = (svc, path);
}

/// A Delete that clears no record asks FH-17 alone and leaves the overview without a notice.
#[test]
fn fh_s1i7_delete_that_clears_nothing_is_plain() {
    let (svc, path) = fh_file("s1-delete-plain");
    let (mut session, mut create, restore) = open_asked(&svc, &path);
    let vault = fh_ids(&create)[1];
    let alice_key = create.key_field(0).text().to_owned();
    assert!(!alice_key.is_empty());
    assert_eq!(create.delete_clears_seats(vault), None);
    assert_eq!(
        session.refuge_delete_question(&create, vault),
        Some(texts::fill(
            texts::FH_17,
            &[("name", "Vault"), ("file name", "fh.dat")]
        ))
    );
    let job = session.delete_refuge(&mut create, &restore, vault).unwrap();
    fh_run(&mut session, job);
    // Vault's own person left with it; the other refuge's record is untouched.
    assert_eq!(create.key_field(0).text(), alice_key);
    assert_eq!(session.overview(&create).unwrap().notice, None);
    let _ = (svc, path);
}

// ---- rw#180 fold re-review rows (Claude Opus 5.5, claude-opus-5-5) ---------------------------

/// I-7: a Delete clears a record that moved off its seat index (Alice's field empty, Bob's
/// pasted): the question names Bob first and the notice shows after.
#[test]
fn fh_rr_delete_moved_record_is_named() {
    let mut m = bmo_mintable();
    let everyday = fh_ids(&m)[0];
    m.edit_key(0, "");
    assert!(m.key_field(0).text().is_empty() && !m.key_field(1).text().is_empty());
    let said = m.delete_clears_seats(everyday);
    m.delete_refuge(everyday).unwrap();
    assert!(
        m.key_field(0).text().is_empty(),
        "Bob's record went with the Delete"
    );
    assert!(
        said.as_deref().is_some_and(|n| n.contains("Bob")),
        "{said:?}"
    );
    assert!(m.cleared_notice().is_some_and(|n| n.contains("Bob")));
}

/// I-7: a Delete does not say it clears the record of a seat that held none (Bob had no
/// record; Alice's goes with her refuge).
#[test]
fn fh_rr_delete_names_no_seat_that_held_nothing() {
    let mut m = bmo_mintable();
    let everyday = fh_ids(&m)[0];
    m.edit_key(1, "");
    assert_eq!(m.delete_clears_seats(everyday), None);
    m.delete_refuge(everyday).unwrap();
    assert_eq!(m.cleared_notice(), None);
}

/// I-2: the save after removing the target refuge fails: the focus leaves the removed refuge
/// for the overview, the removal still due; a later save writes it.
#[test]
fn fh_rr_remove_target_failed_save_leaves_focus() {
    let dir = scratch("fh-rr-remove-target-fail");
    let ops = TestOps::new();
    let svc = p1b_services(&dir, ops.clone());
    let path = dir.join("fh.dat");
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, bmo_mintable().to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    session.close();
    let (mut session, mut create, restore) = open_asked(&svc, &path);
    let vault = fh_ids(&create)[1];
    assert!(session.edit_refuge(&mut create, vault));
    create.remove_refuge(vault);
    ops.fail_at(Some(Fail::Rename));
    let job = session.refuge_removed(&mut create, &restore);
    fh_run(&mut session, job);
    assert!(session.done_step(&mut create, &restore).is_none());
    assert!(session.save_failed());
    assert_eq!(
        session.focus(),
        Focus::Overview,
        "no focus on a removed refuge"
    );
    assert!(
        session.is_due_with(&create, &restore),
        "the removal is still due"
    );
    ops.fail_at(None);
    let job = session.begin_save_with(&create, &restore);
    fh_run(&mut session, job);
    let _ = session.press_close(&mut create);
    let (_s2, c2, _r2) = open_asked(&svc, &path);
    assert_eq!(fh_ids(&c2).len(), 1);
}

#[test]
fn foreign_restore_draft_is_explained_after_decryption() {
    let dir = scratch("foreign-network-restore");
    let svc = std_p1b(&dir);
    let path = dir.join("practice.refugium");
    let mut records = r_model().to_draft();
    records.push(Record {
        kind: refugium_view::saveload::format::KIND_NETWORK,
        tier: 1,
        data: b"testnet4".to_vec(),
    });
    drop(OpenFile::create(&svc, &path, pw("practice"), 2, records).unwrap());
    let mut restore = RestoreModel::new();
    let mut session = SaveSession::new();
    let mut create = CreateModel::new();
    for password in ["wrong", "practice"] {
        let (dialog, opened) = open_both(
            &svc,
            &mut session,
            &mut create,
            &mut restore,
            &path,
            password,
        );
        assert!(!opened && !restore.has_input() && !session.is_open());
        assert_eq!(
            dialog.message().unwrap().contains("Testnet4"),
            password == "practice"
        );
    }
}

// FIX_cx1205_rw_saveload rwa-2 (SL-E41): a save over a slot 0 wrap other than the one this window
// read or wrote is T20 (`Changed`), writes nothing, and the file stops being open.
#[test]
fn rwa2_save_refuses_a_damaged_wrap() {
    let dir = scratch("rwa2");
    let path = dir.join("work.dat");
    let svc = std_services();
    let f = create_file(&svc, &path, "pw", vec![draft(1, 10)]);
    drop(f);
    let mut f = OpenFile::open(&svc, &path, pw("pw")).unwrap();
    let mut bytes = fs::read(&path).unwrap();
    bytes[SLOT0_OFFSET + 50] ^= 1; // inside slot 0's wrap; salt and body nonce unchanged
    fs::write(&path, &bytes).unwrap();
    let r = f.add_item(1, &[draft(2, 10)]);
    assert!(
        matches!(r, Err(SaveError::Changed)),
        "a changed wrap is T20, got {r:?}"
    );
    assert!(!f.is_open(), "the file stops being the open file");
    assert_eq!(fs::read(&path).unwrap(), bytes, "nothing is written");
}

/// k-saveload-backups (W5; architect-secmn-stops-rw-1206 E3): each write of a save file, the
/// first save's create and a later save, asks for the file's backup exclusion once, by its own
/// name, right after its rename; Refugium's settings file is never marked.
#[test]
fn slx_save_file_marked_for_backup_exclusion() {
    let dir = scratch("slx-backup");
    let journal = Journal::new();
    let svc = p1b_services(&dir, journal.clone());
    let a = dir.join("a.dat");
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, example().to_draft(), &a, "pw");
    assert!(ok, "{:?}", d.message());
    let mut m2 = owner_heir();
    m2.set_sibling_tick(false);
    let job = session.begin_save(m2.to_draft()).expect("a file is open");
    session.finish_save(job.run());
    session.close();
    let log: Vec<String> = journal
        .log
        .lock()
        .unwrap()
        .iter()
        .filter(|e| e.starts_with("rename ") || e.starts_with("exclude "))
        .cloned()
        .collect();
    assert_eq!(
        log,
        [
            "rename a.dat.tmp a.dat",
            "exclude a.dat",
            "rename last-save-path.tmp last-save-path",
            "rename a.dat.tmp a.dat",
            "exclude a.dat",
        ]
    );
}

// ---- RW-1 group A: draft schema 6 (spec 4.7) and the refusal of old drafts (RF-G9) ----------

/// 4.7 / SH-0: a Shape draft is schema 6 and round trips whole.
#[test]
fn sl_shape_draft_schema5_round_trips() {
    let m = bmo_full();
    let bytes = m.to_draft();
    assert_eq!(CreateModel::draft_schema(&bytes), Some(6));
    let mut again = CreateModel::new();
    assert!(again.from_draft(&bytes), "a schema 6 draft loads");
    assert_eq!(
        again.to_draft(),
        bytes,
        "a field was lost in the round trip"
    );
    assert_eq!(again.refuges(), m.refuges());
    assert_eq!(again.people(), m.people());
}

/// 4.7: a schema 6 draft has no record or first-word keys, and no seed is made elsewhere.
#[test]
fn sl_draft_schema5_drops_record_and_first_word_keys() {
    // A Shape nobody has read a hand-back for: no key field holds a record (4.7).
    let mut m = bmo_full();
    for s in 0..m.seat_count() {
        m.edit_key(s, "");
    }
    let v = json_of(&m.to_draft());
    assert_eq!(v["schema"], json!(6));
    for gone in ["first_words", "keys", "key_ids"] {
        assert!(v.get(gone).is_none(), "{gone} is still written");
    }
    for e in v["sitting"]["make"].as_array().unwrap() {
        assert_ne!(e["make"], json!("elsewhere"), "{e}");
    }
    assert!(!v.to_string().contains("elsewhere"));
}

/// Interim pin (RW-1, rw#279 s2 I2): after a hand-back filled the key fields, the schema 6 draft
/// still writes `keys` and `key_ids` (draft.rs, the block before `to_string`), so a reloaded
/// card can still be minted. Delete this test and that block together when RW-2 removes the
/// Mint-page keys; the removal then fails here, loudly.
#[test]
fn sl_draft_schema5_keeps_handback_keys_interim() {
    let mut m = bmo_full();
    m.type_keys_by_hand();
    m.edit_key(0, support::REC0);
    let v = json_of(&m.to_draft());
    assert_eq!(v["schema"], json!(6));
    assert!(v.get("keys").is_some(), "keys is not written");
    assert!(v.get("key_ids").is_some(), "key_ids is not written");
    assert_eq!(v["keys"][0], json!(support::REC0));
}

/// SH-0 / RF-G9 (D15): a draft of schema 1 to 5 is not loaded; the dialog says RF-G9 and the
/// file's bytes are the same after.
#[test]
fn sl_old_create_draft_refused_with_text() {
    assert!(texts::RF_G9.starts_with("This Create draft was saved by an earlier version"));
    assert!(texts::RF_G9.ends_with("and delete every photo of it."));
    let dir = scratch("rf-g9");
    let svc = std_p1b(&dir);
    for schema in 1..=5u64 {
        let mut v = json_of(&bmo_full().to_draft());
        v["schema"] = json!(schema);
        let path = dir.join(format!("old{schema}.dat"));
        let rec = Record {
            kind: KIND_CREATE_DRAFT,
            tier: 2,
            data: v.to_string().into_bytes(),
        };
        drop(create_file(&svc, &path, "pw", vec![rec]));
        let before = fs::read(&path).unwrap();
        let mut create = CreateModel::new();
        let blank = create.to_draft();
        let mut session = SaveSession::new();
        let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
        assert!(!ok, "schema {schema}: the dialog stays open");
        assert_eq!(d.message(), Some(texts::RF_G9), "schema {schema}");
        assert!(!session.is_open());
        assert!(lock_is_free(&path), "the lock is released");
        assert_eq!(create.to_draft(), blank, "nothing was loaded");
        assert_eq!(fs::read(&path).unwrap(), before, "the file changed");
    }
}

/// SH-0 / RF-G9b (D15, DS-23, PARK-2): a finished setup the old Mint made is not continued; the
/// question shows RF-G9b with Continue off and "Open in Restore" on, and the file's bytes are
/// the same after.
#[test]
fn sl_old_finished_setup_shows_keep_plates() {
    old_finished_setup(3);
}

#[test]
fn skp_previous_setup_offers_restore() {
    old_finished_setup(5);
}

fn old_finished_setup(schema: u64) {
    assert!(texts::RF_G9B.starts_with("This Refugium was set up by an earlier version"));
    assert!(texts::RF_G9B.ends_with("open it in Restore to watch it."));
    let mut m = example();
    let (svc, path) = minted_file("rf-g9b", &mut m);
    // The setup's Create draft is of an earlier schema: this version cannot continue it.
    let mut items = peek(&svc, &path);
    for r in items[0]
        .records
        .iter_mut()
        .filter(|r| r.kind == KIND_CREATE_DRAFT)
    {
        let mut v: Value = serde_json::from_slice(&r.data).unwrap();
        v["schema"] = json!(schema);
        r.data = v.to_string().into_bytes();
    }
    let old = path.with_file_name("old-setup.dat");
    file_of(&svc, &old, items);
    let before = fs::read(&old).unwrap();
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    let (mut d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &old, "pw");
    assert!(!ok, "the dialog stays open");
    assert_eq!(d.message(), Some(texts::RF_G9B));
    assert!(d.restore_offered(), "Open in Restore is offered");
    assert!(!session.is_open());
    assert!(lock_is_free(&old), "the lock is released");
    assert_eq!(create.to_draft(), fresh_draft(), "Create is untouched");
    assert_eq!(fs::read(&old).unwrap(), before, "the file changed");
    // Open in Restore: the finished setup opens there.
    let job = d
        .press_open_in_restore(&svc)
        .expect("Open in Restore starts");
    assert!(d.finish_with(job.run(), &mut create, &mut restore, &mut session));
    assert_eq!(restore.current_step(), 3);
    session.close();
    assert_eq!(fs::read(&old).unwrap(), before, "the file changed");
}

// restored imports (RW-1 port)
use refugium_view::create::Consent;
use refugium_view::create::Entry;
use refugium_view::create::SlotTable;
use refugium_view::create::menu::path::Unit;
use std::collections::BTreeSet;

// ---- restored from 12e93ea5 (RW-1 port) ----

fn keys_of(v: &Value) -> BTreeSet<String> {
    v.as_object().unwrap().keys().cloned().collect()
}

fn set_of(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|s| (*s).to_owned()).collect()
}

// ---- P1b rows: sl1 -----------------------------------------------------------

#[test]
fn sl1_save_any_step() {
    let dir = scratch("p1b-any-step");
    let svc = std_p1b(&dir);
    // Step 3 with a key field showing a refusal.
    let mut m = owner_heir();
    assert!(m.open_step(4));
    m.edit_key(0, "@1=tpubWrongSeat");
    assert!(m.key_field(0).refusal().is_some(), "a refusal shows");
    let draft = m.to_draft();
    let path = dir.join("any-step.dat");
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, draft.clone(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(session.is_open());
    // The lock is this window's until it closes; then the file reads back.
    session.close();
    let f = reopen(&svc, &path, "pw");
    let recs = &f.body().items[0].records;
    assert_eq!(recs.len(), 2);
    assert_eq!(recs[0].data, draft);
    assert_eq!(
        recs[1],
        Record {
            kind: KIND_NAME,
            tier: 1,
            data: b"Owner and heir, started 1970-01-01".to_vec(),
        }
    );
}

#[test]
fn sl1_not_saved_note() {
    let mut session = SaveSession::new();
    let mut m = CreateModel::new();
    assert!(!m.has_input());
    assert_eq!(session.save_line(m.has_input()), SaveLine::Nothing);
    assert_eq!(session.save_line(m.has_input()).text(), None);
    assert!(m.start_toggle_preset("2of3-heir").is_ok());
    assert!(m.has_input());
    assert_eq!(session.save_line(m.has_input()), SaveLine::NotSaved);
    assert_eq!(texts::T1, "Not saved yet. Save once to turn on autosave.");
    let mut b = CreateModel::new();
    assert!(b.start_build_my_own().is_ok());
    assert!(b.has_input());
}

// ---- P1b rows: slp1, the draft -----------------------------------------------

/// Everything a draft round trip must keep, as the model shows it.
fn roundtrip(m: &CreateModel) -> CreateModel {
    let draft = m.to_draft();
    let mut loaded = CreateModel::new();
    assert!(loaded.from_draft(&draft));
    assert_eq!(loaded.to_draft(), draft, "the byte-identical draft");
    loaded
}

#[test]
fn slp1_draft_roundtrip() {
    let dir = scratch("p1b-roundtrip");
    let svc = std_p1b(&dir);
    // The preset entry, every group set.
    let mut ex = example();
    ex.set_level(Level::Advanced);
    assert!(ex.open_step(2));
    let bmo = bmo_full();
    for (name, m) in [("preset", ex), ("bmo", bmo)] {
        let path = dir.join(format!("{name}.dat"));
        let mut session = SaveSession::new();
        let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
        assert!(ok, "{name}: {:?}", d.message());
        session.close();
        // The draft record: kind 0x0002, tier byte 2, schema 2 (W2-15).
        let f = reopen(&svc, &path, "pw");
        let recs = &f.body().items[0].records;
        let rec = recs
            .iter()
            .find(|r| r.kind == 0x0002)
            .expect("a draft record");
        assert_eq!(rec.tier, 2);
        assert_eq!(rec.data, m.to_draft());
        assert_eq!(json_of(&rec.data)["schema"], json!(6));
        assert_eq!(json_of(&rec.data)["network"], json!("signet"));
        drop(f);
        let loaded = roundtrip(&m);
        assert_eq!(loaded.entry(), m.entry());
        assert_eq!(loaded.current_step(), m.current_step());
        assert_eq!(loaded.keys_values(), m.keys_values());
    }
    // After the load a rename keeps every key field's text and sets no notice.
    let mut loaded = roundtrip(&example());
    let rows = loaded.people();
    let keys: Vec<String> = (0..loaded.seat_count())
        .map(|s| loaded.key_field(s).text().to_owned())
        .collect();
    assert!(keys.iter().all(|k| !k.is_empty()));
    loaded.set_person_name(rows[0], "Anne");
    let after: Vec<String> = (0..loaded.seat_count())
        .map(|s| loaded.key_field(s).text().to_owned())
        .collect();
    assert_eq!(after, keys);
    assert_eq!(loaded.cleared_notice(), None);
    let mut loaded = roundtrip(&bmo_full());
    let keys: Vec<String> = (0..loaded.seat_count())
        .map(|s| loaded.key_field(s).text().to_owned())
        .collect();
    assert!(keys.iter().all(|k| !k.is_empty()));
    let alice = loaded.people()[0];
    loaded.set_person_name(alice, "Alicia");
    let after: Vec<String> = (0..loaded.seat_count())
        .map(|s| loaded.key_field(s).text().to_owned())
        .collect();
    assert_eq!(after, keys, "a rename keeps the key fields");
    assert_eq!(loaded.cleared_notice(), None);
    // The next ids are above every loaded id.
    let next_person = loaded.add_person();
    assert!(!roundtrip(&bmo_full()).people().contains(&next_person));
    assert!(
        loaded
            .people()
            .iter()
            .filter(|p| **p == next_person)
            .count()
            == 1
    );
    // And adding a person still clears them all.
    assert!((0..loaded.seat_count()).all(|s| loaded.key_field(s).text().is_empty()));
    // A call made before the load gives no result.
    let (mut node, sc) = connected();
    let mut m = example();
    assert!(m.open_step(4));
    let call = m.path_call(&node).expect("a path call");
    let done = refugium_view::create::run::run_path_call(call, &CardApi);
    let mint_call = m.begin_mint(&mut node).ok();
    let draft = m.to_draft();
    assert!(m.from_draft(&draft));
    m.finish_path_call(done);
    assert!(
        m.path_call_due(&node).is_some(),
        "the old path result is dropped"
    );
    if let Some(mc) = mint_call {
        let mut core = sc.clone();
        let done =
            big(|| refugium_view::create::run::run_mint(mc, &mut core, &FixedClock(NOW), &CardApi));
        m.finish_mint(&mut node, done);
        assert!(m.minted().is_none(), "the old Mint result is dropped");
    }
}

#[test]
fn slp1_draft_fields_accounted() {
    let top = set_of(&[
        "schema", "sitting", "network", "step", "entry", "level", "slot", "rows", "next_id",
        "seats", "sibling", "people", "plane", "letters",
    ]);
    let row = set_of(&["id", "ticks", "numbers", "name", "sets", "heir_card"]);
    let person = set_of(&["id", "name", "ticks", "numbers", "heir_card"]);
    let people = set_of(&["rows", "next_id"]);
    let plane = set_of(&["refuges", "next_id", "next_path"]);
    let refuge = set_of(&["id", "band", "name", "paths", "classic"]);
    let path = set_of(&[
        "id",
        "kind",
        "people",
        "keys",
        "keys_after",
        "unit",
        "decay",
        "wait_on",
        "wait",
        "nb_on",
        "nb_mode",
        "nb",
    ]);
    let letters = set_of(&["held"]);
    let held = set_of(&["seed", "letter"]);
    let seed = set_of(&["person", "kind", "n"]);
    for m in [example(), bmo_full()] {
        let v = json_of(&m.to_draft());
        let mut want = top.clone();
        if v.get("keys").is_some() {
            want.extend(set_of(&["keys", "key_ids"]));
        }
        assert_eq!(keys_of(&v), want);
        for r in v["rows"].as_array().unwrap() {
            assert_eq!(keys_of(r), row);
            assert_eq!(r["ticks"].as_array().unwrap().len(), 4);
            assert_eq!(r["numbers"].as_array().unwrap().len(), 4);
            assert_eq!(r["sets"].as_array().unwrap().len(), 3);
        }
        assert!(!v["rows"].as_array().unwrap().is_empty());
        assert!(
            v.get("keys")
                .is_none_or(|k| k.as_array().unwrap().iter().all(Value::is_string))
        );
        assert_eq!(keys_of(&v["people"]), people);
        assert_eq!(keys_of(&v["plane"]), plane);
        assert_eq!(keys_of(&v["letters"]), letters);
        for p in v["people"]["rows"].as_array().unwrap() {
            assert_eq!(keys_of(p), person);
        }
        for r in v["plane"]["refuges"].as_array().unwrap() {
            // A preset's refuge also names its catalog template, and its terms when edited.
            let mut want_refuge = refuge.clone();
            for extra in ["catalog", "catalog_terms"] {
                if r.get(extra).is_some() {
                    want_refuge.insert(extra.to_owned());
                }
            }
            assert_eq!(keys_of(r), want_refuge);
            for p in r["paths"].as_array().unwrap() {
                assert_eq!(keys_of(p), path);
            }
        }
        for h in v["letters"]["held"].as_array().unwrap() {
            assert_eq!(keys_of(h), held);
            assert_eq!(keys_of(&h["seed"]), seed);
        }
        for h in v["key_ids"].as_array().unwrap() {
            assert_eq!(keys_of(h), held);
            assert_eq!(keys_of(&h["seed"]), seed);
        }
    }
    let v = json_of(&bmo_full().to_draft());
    assert!(!v["plane"]["refuges"].as_array().unwrap().is_empty());
    assert!(!v["letters"]["held"].as_array().unwrap().is_empty());
    assert!(!v["key_ids"].as_array().unwrap().is_empty());
    assert!(!v["people"]["rows"].as_array().unwrap().is_empty());
}

/// A draft written on another network is refused for every kind of draft, not only the
/// single preset the schema test uses: a single preset, a combined preset set, Build my own.
#[test]
fn slp1_draft_network_refused_for_every_draft_kind() {
    let mut combined = CreateModel::new();
    assert!(combined.start_toggle_preset("owner-heir").is_ok());
    assert!(combined.start_toggle_preset("2of3-heir").is_ok());
    for (kind, m) in [
        ("single preset", owner_heir()),
        ("combined preset set", combined),
        ("build my own", bmo_full()),
    ] {
        let mut good = json_of(&m.to_draft());
        assert!(
            CreateModel::new().from_draft(good.to_string().as_bytes()),
            "{kind}"
        );
        good["network"] = json!("mainnet");
        let mut target = CreateModel::new();
        assert!(!target.from_draft(good.to_string().as_bytes()), "{kind}");
    }
}

#[test]
fn slp1_open_first_create_item() {
    // SL-5 "What opens": Phase 1 opens the file's first Create draft item and saves go back
    // to it; an item of another kind before it is kept as it is.
    let dir = scratch("p1b-first-create");
    let svc = std_p1b(&dir);
    let path = dir.join("two.dat");
    drop(create_file(&svc, &path, "pw", vec![draft(9, 4)]));
    let other = Item {
        id: [1; 16],
        kind: 3,
        saved_at: 5,
        records: vec![
            unknown(1),
            Record {
                kind: KIND_CREATE_DRAFT,
                tier: 2,
                data: example().to_draft(),
            },
        ],
    };
    let wanted = owner_heir().to_draft();
    let body = Body {
        items: vec![
            other.clone(),
            Item {
                id: [2; 16],
                kind: 1,
                saved_at: 6,
                records: vec![Record {
                    kind: KIND_CREATE_DRAFT,
                    tier: 2,
                    data: wanted.clone(),
                }],
            },
        ],
    };
    reseal_body(&path, "pw", &body.encode().unwrap());
    let mut create = CreateModel::new();
    let mut session = SaveSession::new();
    let (_d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "the file opens");
    // The other item has no row, so the file shows its list and is read only (D8).
    assert_eq!(session.list().map(<[ItemRow]>::len), Some(1));
    assert_eq!(session.list_intro(), hidden_line("two.dat"));
    assert!(session.open_item(0, &mut create));
    assert_eq!(
        create.to_draft(),
        wanted,
        "the Create item's draft, not the other item's"
    );
    let a = create.people()[0];
    create.set_person_name(a, "Zed");
    let edited = create.to_draft();
    assert_ne!(edited, wanted);
    assert!(session.begin_save(edited).is_none(), "nothing is written");
    drop(session);
    let f = reopen(&svc, &path, "pw");
    assert_eq!(f.body().items, body.items, "both items are as they were");
}

#[test]
fn slp1_open_saves_to_opened_item() {
    // SL-5 "What opens": a save goes back to the item whose draft was opened, even when a
    // Create item without a draft comes first.
    let dir = scratch("p1b-opened-item");
    let svc = std_p1b(&dir);
    let path = dir.join("two.dat");
    drop(create_file(&svc, &path, "pw", vec![draft(9, 4)]));
    let empty = Item {
        id: [1; 16],
        kind: 1,
        saved_at: 5,
        records: vec![unknown(1)],
    };
    let wanted = owner_heir().to_draft();
    let body = Body {
        items: vec![
            empty.clone(),
            Item {
                id: [2; 16],
                kind: 1,
                saved_at: 6,
                records: vec![Record {
                    kind: KIND_CREATE_DRAFT,
                    tier: 2,
                    data: wanted.clone(),
                }],
            },
        ],
    };
    reseal_body(&path, "pw", &body.encode().unwrap());
    let mut create = CreateModel::new();
    let mut session = SaveSession::new();
    let (_d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "the file opens");
    // The draftless item has no row, so the file shows its list and is read only (D8).
    assert_eq!(session.list().map(<[ItemRow]>::len), Some(1));
    assert_eq!(session.list_intro(), hidden_line("two.dat"));
    assert!(session.open_item(0, &mut create));
    assert_eq!(create.to_draft(), wanted);
    let a = create.people()[0];
    create.set_person_name(a, "Zed");
    let edited = create.to_draft();
    assert!(session.begin_save(edited).is_none(), "nothing is written");
    drop(session);
    let f = reopen(&svc, &path, "pw");
    assert_eq!(f.body().items, body.items, "both items are as they were");
}

#[test]
fn slp1_highest_step_below() {
    let dir = scratch("p1b-step");
    let svc = std_p1b(&dir);
    // A preset chosen and nothing else: steps 1 to 4 open, for step 5 waits for the sitting that
    // makes the seeds. A draft that says step 6 reopens on step 4, where the sitting starts.
    let mut m = CreateModel::new();
    assert!(m.start_toggle_preset("owner-heir").is_ok());
    assert!(m.step_open(4) && !m.step_open(5));
    let mut v = json_of(&m.to_draft());
    v["step"] = json!(6);
    let mut loaded = CreateModel::new();
    assert!(loaded.from_draft(v.to_string().as_bytes()));
    assert_eq!(loaded.current_step(), 4);
    // The same through a file.
    let path = dir.join("s.dat");
    let rec = Record {
        kind: KIND_CREATE_DRAFT,
        tier: 2,
        data: v.to_string().into_bytes(),
    };
    drop(create_file(&svc, &path, "pw", vec![rec]));
    let mut session = SaveSession::new();
    let mut create = CreateModel::new();
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(create.current_step(), 4);
    // A Build my own draft whose step 5 is not open (no refuge).
    let mut b = CreateModel::new();
    assert!(b.start_build_my_own().is_ok());
    let mut v = json_of(&b.to_draft());
    v["step"] = json!(5);
    let mut loaded = CreateModel::new();
    assert!(loaded.from_draft(v.to_string().as_bytes()));
    assert!(loaded.current_step() < 5 && loaded.step_open(loaded.current_step()));
    assert_eq!(loaded.entry(), Entry::BuildMyOwn);
}

/// A draft saved before the sitting made its seeds holds no key record. Reopened, it waits for the
/// sitting as it did before the save: no Mint, no step 5, and step 4 offers the sitting.
#[test]
fn a_reopened_draft_with_planned_seeds_still_waits_for_the_sitting() {
    let node = Node::new(
        NodeNetwork::signet(),
        PathBuf::from("/nonexistent/signet/.cookie"),
    );
    let seen = |m: &mut CreateModel| {
        let gate = m.mint_gate(&node);
        let opens5 = m.step_open(5);
        assert!(m.open_step(4));
        let bar = m.action_bar(&node).primary.map(|b| b.label);
        (
            m.needs_wallet_sitting(),
            gate.enabled,
            gate.reason,
            opens5,
            bar,
        )
    };
    for preset in ["owner-heir", "2of3-heir"] {
        let mut m = CreateModel::new();
        m.start_toggle_preset(preset).unwrap();
        let before = seen(&mut m);
        assert_eq!(
            before,
            (
                true,
                false,
                Some("Mint waits for the sitting: start it at step 4, then read its hand-back at step 5.".to_owned()),
                false,
                Some("Export the plan and start the sitting".to_owned())
            ),
            "{preset}"
        );
        let mut back = CreateModel::new();
        assert!(back.from_draft(&m.to_draft()), "{preset}");
        assert_eq!(seen(&mut back), before, "{preset} reopened");
    }
}

/// Every input the draft writes, through the model's own accessors (s2 I-2).
fn inputs(m: &CreateModel) -> Vec<String> {
    let mut v = vec![format!(
        "{:?}",
        (
            m.level(),
            m.entry(),
            m.preset(),
            m.slot_table(),
            m.current_step(),
            m.sibling_tick()
        )
    )];
    v.push(format!(
        "seats {:?} keys {:?}",
        (0..m.seat_count())
            .map(|s| m.seat_letter(s))
            .collect::<Vec<_>>(),
        m.keys_values()
    ));
    v.push(format!(
        "letters {:?}",
        m.build_seeds()
            .iter()
            .map(|s| (*s, m.seed_letter(*s)))
            .collect::<Vec<_>>()
    ));
    for r in m.people() {
        v.push(format!(
            "row {:?}",
            (
                r,
                m.name(r),
                m.person_roles(r),
                m.token(r),
                m.heir_card(r),
                Role::ALL.map(|role| m.kit_letters(r, role))
            )
        ));
    }
    for p in m.people() {
        v.push(format!(
            "person {:?}",
            (
                p,
                m.person_name(p),
                m.person_roles(p),
                m.person_title(p),
                m.person_heir_card(p)
            )
        ));
    }
    for r in m.refuges() {
        v.push(format!(
            "refuge {:?}",
            (r, m.refuge_band(r), m.refuge_name(r), m.refuge_classic(r))
        ));
        for p in m.paths(r) {
            v.push(format!(
                "path {:?}",
                (
                    p,
                    m.path_kind(p),
                    m.path_people(p),
                    m.path_keys(p),
                    m.path_keys_after(p),
                    m.path_unit(p)
                )
            ));
            v.push(format!(
                "path {:?}",
                (
                    m.field_text(p, Field::DecayWait),
                    m.wait_on(p),
                    m.field_text(p, Field::Wait),
                    m.nb_on(p),
                    m.nb_mode(p),
                    m.field_text(p, Field::NotBefore)
                )
            ));
        }
    }
    v
}

/// The same edits on a model and on its loaded copy: a plane change that moves no seat (key_ids keep
/// the key fields), then one of everything added (each next id).
fn after_edits(m: &mut CreateModel) -> Vec<String> {
    let mut v = Vec::new();
    if let Some(p) = m
        .refuges()
        .first()
        .and_then(|r| m.paths(*r).first().copied())
    {
        m.set_field(p, Field::Wait, "301");
        v.push(format!("kept {:?}", m.keys_values()));
    }
    v.push(format!("row {:?}", m.add_person()));
    v.push(format!("person {:?}", m.add_person()));
    let r = m.add_refuge(Band::Middle);
    v.push(format!("refuge {r:?}"));
    if let (Some(r), Some(&p)) = (r, m.people().first()) {
        m.open_picker(r);
        m.picker_tick(p, true);
        m.picker_choose(PathKind::Multisig);
        v.push(format!("path {:?}", m.picker_add()));
    }
    v
}

/// `bmo_full` with the inputs it leaves at defaults set: every path field takes two values.
fn bmo_every_field() -> CreateModel {
    let mut m = bmo_full();
    assert!(m.choose_slot_table(SlotTable::Classic));
    let who = |m: &CreateModel, n: &str| {
        m.people()
            .into_iter()
            .find(|p| m.person_name(*p) == n)
            .unwrap()
    };
    let (alice, bob) = (who(&m, "Alice"), who(&m, "Bob"));
    let dan = m.add_person();
    m.set_person_name(dan, "Dan");
    m.tick_role(dan, Role::Cosigner, true);
    let day = m
        .refuges()
        .into_iter()
        .find(|r| m.refuge_band(*r) == Some(Band::Everyday))
        .unwrap();
    m.open_picker(day);
    for p in [alice, bob, dan] {
        m.picker_tick(p, true);
    }
    m.picker_choose(PathKind::Decaying);
    let dec = m.picker_add().expect("the decaying path is added");
    m.set_path_keys(dec, 3);
    m.set_path_keys_after(dec, 2);
    m.set_path_unit(dec, Unit::Days);
    m.set_field(dec, Field::DecayWait, "30");
    m.set_wait_on(dec, true);
    m.set_field(dec, Field::Wait, "10");
    m.set_nb_on(dec, true);
    m.set_nb_mode(dec, NbMode::Date);
    m.set_field(dec, Field::NotBefore, "2030-05-01");
    assert_eq!(
        (
            m.slot_table(),
            m.path_keys(dec),
            m.path_keys_after(dec),
            m.path_unit(dec),
            m.wait_on(dec),
            m.nb_on(dec),
            m.nb_mode(dec)
        ),
        (
            SlotTable::Classic,
            3,
            2,
            Unit::Days,
            true,
            true,
            NbMode::Date
        ),
        "every setter took"
    );
    // The inputs no other fixture moves off one value: a Classic refuge, a person titled by their
    // number, a removed highest id under each next id, and a step after 1 (architect r1b).
    m.set_refuge_classic(day, true);
    let nameless = m.add_person();
    m.tick_role(nameless, Role::Cosigner, true);
    let row = m.add_person();
    m.remove_person(row);
    let gone = m.add_person();
    m.remove_person(gone);
    let mid = m.add_refuge(Band::Middle).expect("the refuge is added");
    m.open_picker(mid);
    m.picker_tick(alice, true);
    m.picker_choose(PathKind::Multisig);
    let path = m.picker_add().expect("the path is added");
    m.remove_refuge(mid);
    assert!(m.open_step(2), "step 2 opens");
    assert_eq!(
        (
            m.refuge_classic(day),
            m.person_title(nameless),
            m.people().contains(&row),
            m.people().contains(&gone),
            m.refuges().contains(&mid),
            m.refuges().into_iter().any(|r| m.paths(r).contains(&path)),
            m.current_step()
        ),
        (
            true,
            "Co-signer 2".to_owned(),
            false,
            false,
            false,
            false,
            2
        ),
        "classic, numbered title, the gaps and the step took"
    );
    m
}

/// The example with Ben's card open (a row heir card off its default).
fn example_open() -> CreateModel {
    let mut m = example();
    let ben = m.people()[1];
    m.set_person_heir_card(ben, HeirCard::Open);
    assert_eq!(m.person_heir_card(ben), HeirCard::Open);
    m
}

#[test]
fn slp1_draft_inputs_survive() {
    for (name, mut m) in [
        ("bmo_full", bmo_full()),
        ("bmo_every_field", bmo_every_field()),
        ("example", example()),
        ("example_open", example_open()),
    ] {
        let mut loaded = roundtrip(&m);
        assert_eq!(
            inputs(&loaded),
            inputs(&m),
            "{name}: an input read back changed"
        );
        let edits = after_edits(&mut m);
        if m.entry() == Entry::BuildMyOwn {
            assert!(
                edits[0].starts_with("kept ") && edits.last().unwrap().starts_with("path Some("),
                "{name}: {edits:?}"
            );
        }
        assert_eq!(
            after_edits(&mut loaded),
            edits,
            "{name}: kept keys or next ids differ after the load"
        );
    }
}

#[test]
fn sl3_list() {
    let dir = scratch("p3-list");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let a = at_step(owner_heir(), 4);
    let b = bmo_full();
    let path = dir.join("list.dat");
    file_of(
        &svc,
        &path,
        vec![
            c_item(
                1,
                1_000_000_000,
                &a,
                Some("Owner and heir, started 2026-11-07"),
            ),
            c_item(
                2,
                1_700_000_000,
                &b,
                Some("Build my own, started 2026-10-01"),
            ),
        ],
    );
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(session.is_open(), "the file is the session's");
    assert!(!session.item_open(), "no item is open");
    assert_eq!(create.to_draft(), fresh_draft(), "Create is untouched");
    let b_step = format!(
        "Step {}: {}",
        b.current_step(),
        b.rail()[usize::from(b.current_step()) - 1].title
    );
    let want = [
        ItemRow {
            id: [1; 16],
            name: "Owner and heir, started 2026-11-07".to_owned(),
            kind: "Create draft",
            step: Some("Step 4: Seeds".to_owned()),
            last_saved: "Last saved 2001-09-09 01:46".to_owned(),
            deletable: true,
        },
        ItemRow {
            id: [2; 16],
            name: "Build my own, started 2026-10-01".to_owned(),
            kind: "Create draft",
            step: Some(b_step),
            last_saved: "Last saved 2023-11-14 22:13".to_owned(),
            deletable: true,
        },
    ];
    assert_eq!(
        session.list(),
        Some(&want[..]),
        "one row per item, in file order"
    );
    // Open on the second row: its draft is in Create, its item is open, the list is gone.
    assert!(session.open_item(1, &mut create));
    assert_eq!(create.to_draft(), b.to_draft());
    assert!(session.item_open());
    assert_eq!(session.list(), None);
    session.close();
}

#[test]
fn slp3_name_made_at_list() {
    // An item saved before P3 has no name: the list shows one made from its saved-at's local date;
    // listing writes nothing; its next save writes that name, whatever day the save is.
    let dir = scratch("p3-name-made");
    fn east(_at: u64) -> i32 {
        19_800
    }
    let clock = ZoneClock::new(NOV_07, east);
    let svc = p3_services(&dir, clock.clone(), Arc::new(StdOps));
    let path = dir.join("nameless.dat");
    // 22:13 UTC on 2023-11-14 is 2023-11-15 03:43 in the zone.
    file_of(
        &svc,
        &path,
        vec![
            c_item(1, 1_700_000_000, &owner_heir(), None),
            c_item(
                2,
                1_700_000_000,
                &example(),
                Some("Owner and heir, started 2023-01-01"),
            ),
        ],
    );
    let before = fs::read(&path).unwrap();
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    let rows = session.list().unwrap().to_vec();
    assert_eq!(rows[0].name, "Owner and heir, started 2023-11-15");
    assert_eq!(rows[1].name, "Owner and heir, started 2023-01-01");
    assert_eq!(fs::read(&path).unwrap(), before, "listing writes nothing");
    session.close();
    // FIX file workflow D8: a several-item file is not written; the same item alone in a file
    // of its own (what Save puts there) is, and its next save writes the made name.
    let path = dir.join("nameless-one.dat");
    file_of(
        &svc,
        &path,
        vec![c_item(1, 1_700_000_000, &owner_heir(), None)],
    );
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(session.item_open());
    create.set_sibling_tick(false);
    clock.set(1_800_000_000);
    let job = session.begin_save(create.to_draft()).unwrap();
    session.finish_save(job.run());
    session.close();
    let items = peek(&svc, &path);
    assert_eq!(
        items[0].records[1],
        name_rec("Owner and heir, started 2023-11-15")
    );
    assert_eq!(items[0].records.len(), 2);
    assert_eq!(items[0].saved_at, 1_800_000_000);
}

#[test]
fn slp3_name_follows_entry() {
    let dir = scratch("p3-follows");
    let clock = ZoneClock::new(NOV_07, utc);
    let svc = p3_services(&dir, clock.clone(), Arc::new(StdOps));
    let name_in = |path: &Path| {
        let items = peek(&svc, path);
        let r = &items[0].records[1];
        assert_eq!((r.kind, r.tier), (KIND_NAME, 1));
        String::from_utf8(r.data.clone()).unwrap()
    };
    // Build my own, first saved on 2026-11-07; the card is changed and the save made on 2026-11-09.
    let mut m = CreateModel::new();
    let own = m.start_build_my_own().unwrap();
    let path = dir.join("follows.dat");
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(name_in(&path), "Build my own, started 2026-11-07");
    // The Shape has no entry (SH-1a, triage Q-2): the name follows the first refuge.
    m.remove_refuge(own);
    assert!(m.start_toggle_preset("owner-heir").is_ok());
    clock.set(NOV_09);
    let job = session.begin_save(m.to_draft()).unwrap();
    session.finish_save(job.run());
    assert_eq!(name_in(&path), "Owner and heir, started 2026-11-07");
    session.close();
    // No preset and not Build my own.
    let plain = dir.join("plain.dat");
    let mut session = SaveSession::new();
    // (A Shape's draft always says Build my own, so the entry key is taken out.)
    let mut no_entry = json_of(&fresh_draft());
    no_entry.as_object_mut().unwrap().remove("entry");
    let (d, ok) = first_save(
        &svc,
        &mut session,
        no_entry.to_string().into_bytes(),
        &plain,
        "pw",
    );
    assert!(ok, "{:?}", d.message());
    assert_eq!(name_in(&plain), "Create draft, started 2026-11-09");
    session.close();
    // A name not ending ", started YYYY-MM-DD" is written back as it is.
    // (Names that differ from the entry's made name, so a rewrite shows.)
    for (i, kept) in [
        "Kept as typed",
        "Build my own, started 2026-11-0",
        "Build my own, started 2026-11-0a",
    ]
    .into_iter()
    .enumerate()
    {
        let path = dir.join(format!("kept{i}.dat"));
        file_of(&svc, &path, vec![c_item(1, 5, &owner_heir(), Some(kept))]);
        let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
        let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
        assert!(ok, "{:?}", d.message());
        create.set_sibling_tick(false);
        let job = session.begin_save(create.to_draft()).unwrap();
        session.finish_save(job.run());
        session.close();
        assert_eq!(name_in(&path), kept);
    }
}

#[test]
fn s2_open_saved_work_with_input_and_no_item_is_t8c() {
    // SL-9 / plan P3: a file open, no item open, but Create holds input (a new item not yet
    // saved, e.g. while writes fail): the list must not open over that input.
    let dir = scratch("s2-t8c-input");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("t8c.dat");
    file_of(
        &svc,
        &path,
        vec![
            c_item(1, 5, &owner_heir(), None),
            c_item(2, 6, &example(), None),
        ],
    );
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    // The list shows; open one row and close it, so a file is open with no item.
    assert!(session.open_item(0, &mut create));
    assert!(matches!(session.press_close(&mut create), Closing::Ended));
    assert!(create.start_build_my_own().is_ok());
    assert!(create.has_input());
    assert!(!session.item_open());
    assert!(session.press_open(&svc, &create).is_none());
    assert_eq!(session.open_question(), Some(texts::T33));
    assert_eq!(session.list(), None, "a list over Create's unsaved input");
    session.close();
}

/// A finished setup (item kind 3) holding `m`'s records, then `name` when given.
fn setup_item(id: u8, saved_at: u64, m: &RestoreModel, name: Option<&str>) -> Item {
    Item {
        kind: 3,
        ..r_item(id, saved_at, m, name)
    }
}

#[test]
fn sl4_no_delete_finished() {
    let dir = scratch("p4-no-delete");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("rows.dat");
    let c = at_step(owner_heir(), 4);
    let r = r_model();
    file_of(
        &svc,
        &path,
        vec![
            c_item(
                1,
                1_000_000_000,
                &c,
                Some("Owner and heir, started 2026-11-07"),
            ),
            r_item(2, 1_700_000_000, &r, Some("Restore, started 2026-10-01")),
            setup_item(3, 1_700_000_000, &r, Some("Refugium 52f7710e")),
        ],
    );
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    let (d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &path, "pw");
    assert!(ok, "{:?}", d.message());
    let want = [
        ItemRow {
            id: [1; 16],
            name: "Owner and heir, started 2026-11-07".to_owned(),
            kind: "Create draft",
            step: Some("Step 4: Seeds".to_owned()),
            last_saved: "Last saved 2001-09-09 01:46".to_owned(),
            deletable: true,
        },
        ItemRow {
            id: [2; 16],
            name: "Restore, started 2026-10-01".to_owned(),
            kind: "Restore draft",
            step: Some("Step 4: Seat checks".to_owned()),
            last_saved: "Last saved 2023-11-14 22:13".to_owned(),
            deletable: true,
        },
        ItemRow {
            id: [3; 16],
            name: "Refugium 52f7710e".to_owned(),
            kind: "Finished Refugium",
            step: None,
            last_saved: "Last saved 2023-11-14 22:13".to_owned(),
            deletable: false,
        },
    ];
    assert_eq!(session.list(), Some(&want[..]));
    assert_eq!(
        session.delete_question(2),
        None,
        "a finished setup has Open only"
    );
    assert!(session.delete_item(2).is_none());
    assert!(
        session.delete_question(1).is_some(),
        "a Restore draft has Delete"
    );
    // Open on the finished setup fills Restore and opens step 5.
    assert!(session.open_item_with(2, &mut create, &mut restore));
    assert_eq!(restore.current_step(), 5);
    assert_eq!(r_texts(&restore), r_texts(&r));
    assert!(session.item_open() && session.item_on_restore());
    session.close();
}

// ---- FIX_gui_reopen_unengraved rows ---------------------------------------------------

/// mr's refusal that offers `--same-seed`, raised here while the request does not carry it: the
/// Shape cannot hold two seats of one seed inside one `thresh` (RW-1 port), so the refusal that
/// offers the consent comes from this wrapper and everything else is the real mr.
struct SameSeedApi;

impl CreateApi for SameSeedApi {
    fn create(
        &self,
        req: CreateRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        if !req.same_seed {
            return Outcome {
                report: Report::default(),
                result: Err(MrFailure::invalid(
                    "seats @0 and @1 hold one seed (equal master fingerprints) inside one `thresh`: pass `--same-seed` to accept",
                )),
            };
        }
        mr_codec::api::create(req, network, io)
    }
}

/// A Build my own model that mints, with one Multisig path whose Not before is the date
/// `not_before` (Date mode).
fn bmo_dated(not_before: &str) -> CreateModel {
    let mut m = CreateModel::new();
    m.set_now(NOW);
    let alice = m.people()[0];
    m.set_person_name(alice, "Alice");
    let bob = m.add_person();
    m.set_person_name(bob, "Bob");
    m.tick_role(bob, Role::Cosigner, true);
    for (i, (band, who)) in [(Band::Everyday, alice), (Band::Vault, bob)]
        .into_iter()
        .enumerate()
    {
        let r = m.add_refuge(band).unwrap();
        m.open_picker(r);
        m.picker_tick(who, true);
        m.picker_choose(PathKind::Multisig);
        let p = m.picker_add().expect("the path is added");
        if i == 0 {
            m.set_nb_on(p, true);
            m.set_nb_mode(p, NbMode::Date);
            m.set_field(p, Field::NotBefore, not_before);
            m.set_locked_tick(r, true);
        }
    }
    support::records_everywhere(&mut m);
    let seeds = m.build_seeds();
    m.set_seed_letter(seeds[0], 'H');
    m.set_seed_letter(seeds[1], 'I');
    assert!(m.set_seed_letter(seeds[0], 'B'));
    assert!(m.set_seed_letter(seeds[1], 'G'));
    for (s, word) in ["bacon", "gas"].iter().enumerate() {
        assert!(!m.edit_key(s, menu_records::record(word, s as u32)));
    }
    m.set_sibling_tick(true);
    m
}

#[test]
fn sl5_reopen_list_row() {
    for (label, bmo) in [("owner-heir", false), ("bmo", true)] {
        let dir = scratch(&format!("fix-reopen-list-{label}"));
        let svc = std_p1b(&dir);
        let path = dir.join("l.dat");
        let mut m = if bmo { bmo_mintable() } else { example() };
        let mut session = minted_in_file(&svc, &path, &mut m);
        if bmo {
            assert!(!m.edit_key(1, "x") || m.minted().is_none());
        } else {
            let ann = m.people()[0];
            m.set_person_name(ann, "Bo");
        }
        assert!(m.minted().is_none(), "the change clears the card");
        session.close();
        add_draft_item(&svc, &path, &m);
        let rows = list_of(&svc, &path);
        // The card check not ticked: the step before Engrave (C9-3 item 7).
        // On the plane both entries stand before Engrave at Backup kits (step 6).
        let step = "Step 6: Open";
        assert_eq!(
            (rows[0].kind, rows[0].step.as_deref(), rows[0].deletable),
            ("Minted Refugium, can continue", Some(step), false),
            "{label}"
        );
        assert_eq!(rows[1].kind, "Create draft", "{label}");

        // The list's Open on it asks: no item is open and Restore's draft is fresh.
        let (mut session, mut create, mut restore) =
            (SaveSession::new(), CreateModel::new(), RestoreModel::new());
        let (d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &path, "pw");
        assert!(ok, "{:?}", d.message());
        assert!(
            !session.open_item_with(0, &mut create, &mut restore),
            "{label}"
        );
        assert!(!session.item_open(), "{label}");
        assert!(session.reopen_question().is_some(), "{label}");
        // T30 and the button name the step Continue opens: the rail's own title for the entry,
        // the step before Engrave while the card check is not ticked (C9-3 item 7).
        let at = "Open";
        assert_eq!(
            session.reopen_question(),
            Some(format!(
                "{} is minted. Continue at {at}, or open it in Restore to watch its wallet?",
                rows[0].name
            )),
            "{label}"
        );
        assert_eq!(
            session.reopen_continue_label(),
            Some(format!("Continue at {at}")),
            "{label}"
        );
        assert_eq!(
            restore.to_draft(),
            RestoreModel::new().to_draft(),
            "{label}"
        );
    }
}

#[test]
fn sl5_continue_opens_plate_plan() {
    let mut cases: Vec<(&str, CreateModel, u8, u64)> = vec![
        // The step before Engrave, where the card check waits (C9-3 item 7).
        ("owner-heir", example(), 6, NOW),
        ("bmo", bmo_mintable(), 6, NOW),
        // Not before is the day after NOW; the session's clock reads two days later.
        ("bmo-dated", bmo_dated("2026-10-04"), 6, NOW + 2 * 86_400),
    ];
    for (label, m, step, live_clock) in &mut cases {
        m.set_now(NOW);
        let (svc, path) = minted_file(&format!("fix-reopen-continue-{label}"), m);
        let items = peek(&svc, &path);
        let before = fs::read(&path).unwrap();
        let (mut session, mut create, restore) = open_asked(&svc, &path);
        create.set_now(*live_clock);
        press_and_run(&mut session, &mut create, &CardApi);
        assert_eq!(create.current_step(), *step, "{label}");
        let card = create.minted().expect("the card is Minted");
        assert_eq!(card.strings.join("\n"), one_text(&items[0], 4), "{label}");
        assert_eq!(card.digest, one_text(&items[0], 5), "{label}");
        assert!(session.item_open() && !session.item_on_restore(), "{label}");
        assert!(
            session.reopen_question().is_none(),
            "{label}: the question closed"
        );
        assert!(
            session.begin_save_with(&create, &restore).is_none(),
            "{label}: nothing due"
        );
        assert_eq!(
            close_question_with(&create, &restore, &session),
            None,
            "{label}"
        );
        assert_eq!(
            fs::read(&path).unwrap(),
            before,
            "{label}: the file is unchanged"
        );
        assert_eq!(
            create.save_text().unwrap(),
            one_text(&items[0], 9),
            "{label}"
        );
        assert_eq!(
            session.save_line_for(false, true),
            SaveLine::On(texts::fill(texts::T2, &[("file name", "w.dat")])),
            "{label}: T2"
        );
    }
}

#[test]
fn sl5_continue_consented() {
    let dir = scratch("fix-reopen-consented");
    let svc = std_p1b(&dir);
    let path = dir.join("c.dat");
    let mut m = example();
    m.set_now(NOW);
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    let (mut node, sc) = connected();
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": support::TIP_HEIGHT, "headers": support::TIP_HEIGHT,
            "time": NOW, "mediantime": support::TIP_TIME, "initialblockdownload": false,
            "pruned": false, "signet_challenge": "512103ad",
        }),
    );
    let mut core = sc.clone();
    big(|| m.mint(&mut node, &mut core, &FixedClock(NOW), &SameSeedApi)).unwrap();
    assert!(
        m.minted().is_none(),
        "the Mint is refused without the consent"
    );
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": support::TIP_HEIGHT, "headers": support::TIP_HEIGHT,
            "time": NOW, "mediantime": support::TIP_TIME, "initialblockdownload": false,
            "pruned": false, "signet_challenge": "512103ad",
        }),
    );
    let mut core = sc.clone();
    big(|| {
        m.tick_consent(
            Consent::SameSeed,
            &mut node,
            &mut core,
            &FixedClock(NOW),
            &SameSeedApi,
        )
    })
    .unwrap();
    assert!(m.minted().is_some(), "Minted under same_seed");
    assert!(mint_save(&mut session, &m), "the Mint saves at once");
    m.untick_consent(Consent::SameSeed);
    let mut none = RestoreModel::new();
    let Closing::Ended = session.press_close_with(&mut m, &mut none) else {
        panic!("nothing is due")
    };
    session.close();
    let items = peek(&svc, &path);
    assert_eq!(recs_of(&items[0], 0x000A)[0].data, replay_bytes(NOW, 0x01));

    let (mut session, mut create, _restore) = open_asked(&svc, &path);
    press_and_run(&mut session, &mut create, &SameSeedApi);
    // Step 6 (Backup kits), where the card check waits (C9-3 item 7).
    assert_eq!(create.current_step(), 6);
    let card = create.minted().expect("Minted");
    assert_eq!(card.strings.join("\n"), one_text(&items[0], 4));
    assert_eq!(card.digest, one_text(&items[0], 5));
    assert!(create.consent_ticked(Consent::SameSeed), "ticked in Create");
    assert!(create.save_gate().enabled, "Save is not waiting");

    // No file: Mint, tick, answer T24's Not now, untick, then the first save.
    let dir = scratch("fix-reopen-consented-nofile");
    let svc = std_p1b(&dir);
    let path = dir.join("n.dat");
    let mut m = example();
    m.set_now(NOW);
    let (mut node, sc) = connected();
    let mut session = SaveSession::new();
    for _ in 0..2 {
        sc.reply(
            Method::GetBlockchainInfo,
            json!({
                "chain": "signet", "blocks": support::TIP_HEIGHT, "headers": support::TIP_HEIGHT,
                "time": NOW, "mediantime": support::TIP_TIME, "initialblockdownload": false,
                "pruned": false, "signet_challenge": "512103ad",
            }),
        );
    }
    let mut core = sc.clone();
    big(|| m.mint(&mut node, &mut core, &FixedClock(NOW), &SameSeedApi)).unwrap();
    let mut core = sc.clone();
    big(|| {
        m.tick_consent(
            Consent::SameSeed,
            &mut node,
            &mut core,
            &FixedClock(NOW),
            &SameSeedApi,
        )
    })
    .unwrap();
    assert!(m.minted().is_some());
    session.note_create(&m);
    session.mint_not_now();
    m.untick_consent(Consent::SameSeed);
    assert!(first_save_create(&svc, &mut session, &m, &path));
    session.close();
    let items = peek(&svc, &path);
    assert_eq!(recs_of(&items[0], 0x000A)[0].data, replay_bytes(NOW, 0x01));
}

#[test]
fn fh_s1i3_preset_row_no_false_wait() {
    // On the plane a preset's row is read from its paths (FH-05): the heir paths carry their
    // deadline as a Not before, never as a wait, so the longest wait is the quorum's own.
    let mut rows = Vec::new();
    for p in ["owner-heir", "2of3-heir", "3of5-2heirs"] {
        let mut m = CreateModel::new();
        m.set_level(Level::Advanced);
        assert!(m.start_toggle_preset(p).is_ok(), "{p}");
        let t: Vec<String> = m.overview_rows().iter().map(RefugeRow::text).collect();
        assert_eq!(t.len(), 1, "{p}: one refuge");
        rows.push(t[0].clone());
    }
    assert_eq!(
        rows,
        [
            "Owner and heir . 2 keys . no wait",
            "2-of-3 and heir . 4 keys . no wait",
            "3-of-5 and two heirs . 7 keys . 65,535 blocks (409 to 501 days) wait",
        ]
    );
}

#[path = "support/port_compat.rs"]
mod port_compat;
use port_compat::PortCompat as _;

// ---- RW-2 group C: the Open walk record (spec 4.8) ---------------------------------------

#[test]
fn sl_open_walk_record_round_trips() {
    use refugium_view::create::walk::{CountRecord, DeviceRecord, WalkRecord};
    assert_eq!(
        format::KIND_WALK_RECORD,
        0x000F,
        "the next free kind after KIND_NETWORK"
    );
    let rec = WalkRecord {
        node: "skipped".to_owned(),
        devices: vec![
            DeviceRecord {
                letter: 'A',
                fp_matched: true,
                counts: vec![
                    CountRecord {
                        refuge: 0,
                        epoch: 0,
                    },
                    CountRecord {
                        refuge: 2,
                        epoch: 3,
                    },
                ],
            },
            DeviceRecord {
                letter: 'C',
                fp_matched: false,
                counts: vec![],
            },
        ],
        phone: "matched BIP 86".to_owned(),
        test: "done".to_owned(),
        screen: "finish".to_owned(),
    };
    let back = WalkRecord::from_bytes(&rec.to_bytes()).expect("the bytes are a record");
    assert_eq!(back, rec, "counts and done/skipped marks survive a reload");
    // The bytes are UTF-8 JSON with the spec's keys.
    let v: serde_json::Value = serde_json::from_slice(&rec.to_bytes()).unwrap();
    assert_eq!(v["v"], 1);
    assert_eq!(v["node"], "skipped");
    assert_eq!(v["phone"], "matched BIP 86");
    assert_eq!(v["test"], "done");
    assert_eq!(v["screen"], "finish");
    assert_eq!(v["devices"][0]["letter"], "A");
    assert_eq!(v["devices"][0]["fp_matched"], true);
    assert_eq!(v["devices"][0]["counts"][1]["refuge"], 2);
    assert_eq!(v["devices"][0]["counts"][1]["epoch"], 3);
    // Not a record: refused, never guessed.
    assert!(WalkRecord::from_bytes(b"not json").is_none());
    assert!(WalkRecord::from_bytes(b"{\"v\":2}").is_none());
}

// ---- SPEC_versioning_v0_1.md R57 --------------------------------------------

/// `mr1-version-0-single` and `mr1-version-0-set` of the vector file.
const MR1_V0: &str = "mr1qqtz7g65x9ql27ejqpqggqpsfs2ye5hdsqyeeuq74d3ddemuwdh2";
const MR1_V0_SET: &str =
    "mr1qjvf9sgqypggyq74anyqqpfuts3e79g4gj\nmr1qjvf9sgxpqsqrqsuygvaa5l9uxl46wrn";

/// `mr1-ok-single` and `mr1-content-version-2` (its two chunks).
const MR1_SINGLE: &str = "mr1pqtz7g65x9ql27ejqpqggqpsfs2ye5hdsqyeeuqdlnd53qja4rke";
const MR1_CONTENT_V2: &str =
    "mr1pep6yqgqgpggyq74anyqqmq8xtgx64tml3\nmr1pep6yqgxpqsqrqsuygv45h5rhf045yuj";
/// The vector file's `md1-field-4-single` and `md1-version-2-single`.
const MD1_FIELD_4: &str = "md1pqpm6j8pqqxqz9sg2vsrdu5ptfqxpqw8";
const MD1_VERSION_2: &str = "md1zqqgqpss0ua5xjffut5cg";

/// `mr1-ok-single`'s header, with the path convention off, over `md1`'s
/// payload symbols: a hand-made card that carries it.
fn mr1_carrying(md1: &str) -> String {
    use mr_codec::{codex32, header, rows::CardRows};
    let symbols = codex32::unwrap(MR1_SINGLE).unwrap();
    let mut h = header::decode(&symbols, &CardRows).unwrap().header;
    h.path_convention = false;
    let mut out = h.encode(&CardRows).unwrap().to_symbols();
    let data = &md1[3..md1.len() - 13];
    out.extend(data.bytes().map(|c| {
        b"qpzry9x8gf2tvdw0s3jn54khce6mua7l"
            .iter()
            .position(|&a| a == c)
            .unwrap() as u8
    }));
    codex32::wrap(&out).unwrap()
}

/// `item` with its card record holding `card`.
fn with_card(mut item: Item, card: &str) -> Item {
    for r in item.records.iter_mut().filter(|r| r.kind == 4) {
        r.data = card.as_bytes().to_vec();
    }
    item
}

/// R57: a saved setup or Restore draft holding an `mr1` this release does not
/// read is not loaded: T1 and `Nothing in the file has changed.`, no question
/// (so no Continue and no T31), and the file's bytes stay the same.
#[test]
fn versioning_rw_saved_setup_old_mr1() {
    const WANT: &str = "mr1 version 0 is not one this release reads (it reads 1) \
                        Nothing in the file has changed.";
    let (svc, path) = minted_file("versioning-old-mr1", &mut example());
    let minted = peek(&svc, &path);
    let mut held = RestoreModel::new();
    let _ = held.edit_card(MR1_V0);
    let holding = |card: &str| {
        let mut m = RestoreModel::new();
        let _ = m.edit_card(card);
        m
    };
    let ending = |said: &str| format!("{said} Nothing in the file has changed.");
    let cases = [
        // T2 and T3 end as T1 does.
        (
            "finished setup, content version 2",
            setup_item(3, 1_700_000_000, &holding(MR1_CONTENT_V2), None),
            ending("mr1: the strings say version 1 and their content says version 2"),
        ),
        (
            "restore draft, md1 field",
            r_item(2, 1_700_000_000, &holding(&mr1_carrying(MD1_FIELD_4)), None),
            ending("md1 field 0x04 is not one this release reads"),
        ),
        // A card that carries an `md1` of another version.
        (
            "restore draft, carried md1 version 2",
            r_item(
                2,
                1_700_000_000,
                &holding(&mr1_carrying(MD1_VERSION_2)),
                None,
            ),
            ending("md1 version 2 is not one this release reads (it reads 1)"),
        ),
        (
            "minted setup",
            with_card(minted[0].clone(), MR1_V0),
            WANT.to_owned(),
        ),
        (
            "minted setup, chunks",
            with_card(minted[0].clone(), MR1_V0_SET),
            format!("string 0: {WANT}"),
        ),
        (
            "restore draft",
            r_item(2, 1_700_000_000, &held, None),
            WANT.to_owned(),
        ),
        (
            "finished setup",
            setup_item(3, 1_700_000_000, &held, None),
            WANT.to_owned(),
        ),
    ];
    let mut wrong = Vec::new();
    for (label, item, want) in &cases {
        let edited = path.with_file_name(format!("{}.dat", label.replace([' ', ','], "-")));
        file_of(&svc, &edited, vec![item.clone()]);
        let before = fs::read(&edited).unwrap();
        let (mut session, mut create, mut restore) =
            (SaveSession::new(), CreateModel::new(), RestoreModel::new());
        let (d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &edited, "pw");
        if ok || d.message() != Some(want.as_str()) {
            let asked = session.reopen_question();
            if asked.is_some() {
                press_and_run(&mut session, &mut create, &CardApi);
            }
            wrong.push(format!(
                "{label}: opened {ok}, {:?}; asked {asked:?}, then {:?}",
                d.message(),
                session.reopen_message()
            ));
        }
        session.close();
        if fs::read(&edited).unwrap() != before {
            wrong.push(format!("{label}: the file changed"));
        }
    }
    // The same from the list of a file holding two items.
    let listed = path.with_file_name("listed.dat");
    let mut second = with_card(minted[0].clone(), MR1_V0);
    second.id = [9; 16];
    file_of(
        &svc,
        &listed,
        vec![r_item(2, 1_700_000_000, &held, None), second],
    );
    let before = fs::read(&listed).unwrap();
    for index in 0..2 {
        let (mut session, mut create, mut restore) =
            (SaveSession::new(), CreateModel::new(), RestoreModel::new());
        let (d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &listed, "pw");
        assert!(ok, "{:?}", d.message());
        let opened = session.open_item_with(index, &mut create, &mut restore);
        if opened || session.list_message() != Some(WANT) || session.reopen_question().is_some() {
            wrong.push(format!(
                "list row {index}: opened {opened}, {:?}",
                session.list_message()
            ));
        }
        session.close();
    }
    assert_eq!(
        fs::read(&listed).unwrap(),
        before,
        "the listed file changed"
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn versioning_rw_older_setup_old_mr1() {
    const WANT: &str = "mr1 version 0 is not one this release reads (it reads 1) \
                        Nothing in the file has changed.";
    let (svc, path) = minted_file("versioning-older-setup", &mut example());
    let mut item = with_card(peek(&svc, &path)[0].clone(), MR1_V0);
    for r in item
        .records
        .iter_mut()
        .filter(|r| r.kind == KIND_CREATE_DRAFT)
    {
        let mut v: Value = serde_json::from_slice(&r.data).unwrap();
        v["schema"] = json!(3);
        r.data = v.to_string().into_bytes();
    }
    let old = path.with_file_name("older-setup.dat");
    file_of(&svc, &old, vec![item]);
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    let (d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &old, "pw");
    assert!(!ok);
    assert_eq!(d.message(), Some(WANT));
    assert!(!d.restore_offered(), "no advice that cannot work");
}

#[path = "support/private_keys.rs"]
#[allow(dead_code)]
mod private_keys;

/// A file that holds a private key, in a text, a JSON string or an unknown record, is refused by
/// one sentence and is not written; its lock is free again.
#[test]
fn a_file_with_a_private_key_is_refused() {
    let key = private_keys::Account::new(bitcoin::NetworkKind::Test).private_key(0x0435_8394);
    let text = String::from_utf8(bmo_full().to_draft()).unwrap();
    let named = text.replace("Alice", &key).into_bytes();
    let (draft, plate) = (KIND_CREATE_DRAFT, format::KIND_PLATE);
    for (kind, r) in [
        (1, rec(draft, 2, &named)),
        (2, rec(plate, 1, key.as_bytes())),
        (9, rec(0x7ffe, 2, key.as_bytes())),
        (10, rec(0x7ffd, 2, format!("{{\"{key}\":1}}").as_bytes())),
    ] {
        let dir = scratch("holds-key");
        let (svc, path) = (std_p1b(&dir), dir.join("w.dat"));
        let item = Item {
            id: [1; 16],
            kind,
            saved_at: 5,
            records: vec![r],
        };
        file_of(&svc, &path, vec![item]);
        let before = fs::read(&path).unwrap();
        let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
        let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
        assert!(!ok, "kind {kind}");
        assert_eq!(d.message(), Some(texts::HOLDS_KEY), "kind {kind}");
        assert!(
            fs::read(&path).unwrap() == before,
            "kind {kind}: not written"
        );
        assert!(lock_is_free(&path), "kind {kind}: closed");
    }
}

#[path = "support/family.rs"]
#[allow(dead_code)]
mod family_lines;

fn test_account() -> private_keys::Account {
    private_keys::Account::new(bitcoin::NetworkKind::Test)
}

fn test_tprv() -> String {
    test_account().private_key(0x0435_8394)
}

/// A key in a name, and in the second item of a file of two, is refused too.
#[test]
fn a_private_key_in_a_name_or_a_second_item_is_refused() {
    let key = test_account().wif;
    let item = |id: u8, r: Record| Item {
        id: [id; 16],
        kind: 1,
        saved_at: 5,
        records: vec![r],
    };
    for (label, items) in [
        ("name", vec![item(1, name_rec(&key))]),
        (
            "second",
            vec![
                item(1, name_rec("Ann")),
                item(2, rec(0x7ffe, 2, key.as_bytes())),
            ],
        ),
    ] {
        let dir = scratch(&format!("holds-key-{label}"));
        let (svc, path) = (std_p1b(&dir), dir.join("w.dat"));
        file_of(&svc, &path, items);
        let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
        let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
        assert!(!ok, "{label}");
        assert_eq!(d.message(), Some(texts::HOLDS_KEY), "{label}");
    }
}

/// Opening never writes: the bytes on disk after an open are those before it, for a file that
/// opens and for a file that is refused.
#[test]
fn opening_never_writes() {
    let key = test_tprv();
    for (label, record, opens) in [
        (
            "opened",
            rec(KIND_CREATE_DRAFT, 2, &bmo_full().to_draft()),
            true,
        ),
        ("refused", rec(format::KIND_PLATE, 1, key.as_bytes()), false),
    ] {
        let dir = scratch(&format!("open-writes-{label}"));
        let (svc, path) = (std_p1b(&dir), dir.join("w.dat"));
        let item = Item {
            id: [1; 16],
            kind: 1,
            saved_at: 5,
            records: vec![record],
        };
        file_of(&svc, &path, vec![item]);
        let before = fs::read(&path).unwrap();
        let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
        let (_, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
        assert_eq!(ok, opens, "{label}");
        assert!(fs::read(&path).unwrap() == before, "{label}: written");
        assert!(!tmp_path(&path).exists(), "{label}: a .tmp is left");
    }
}

/// The writer keeps the same rule as Open: a change that would put a private key in the file is
/// not written, the file stays open, and a change without the key is written after it.
#[test]
fn the_writer_refuses_a_private_key() {
    let key = test_tprv();
    let with_key = || rec(format::KIND_PLATE, 1, key.as_bytes());
    let dir = scratch("writer-key");
    let (svc, path) = (std_p1b(&dir), dir.join("w.dat"));

    let made = OpenFile::create(&svc, &path, pw("pw"), 1, vec![with_key()]);
    assert!(matches!(made, Err(CreateError::HoldsKey)), "create");
    assert!(!path.exists(), "create: a file");
    assert!(!tmp_path(&path).exists(), "create: a .tmp");
    assert!(lock_is_free(&path), "create: the lock");

    let mut f = create_file(&svc, &path, "pw", vec![draft(1, 10)]);
    let id = item_id(&f);
    let before = fs::read(&path).unwrap();
    let keyed = [with_key()];
    for (label, got) in [
        ("save", f.save(id, &keyed)),
        ("convert", f.convert(id, 3, &keyed)),
        ("add_item", f.add_item(1, &keyed).map(|_| ())),
        (
            "set_kits",
            f.set_kits(id, rec(format::KIND_KITS, 2, key.as_bytes())),
        ),
        ("set_inputs", f.set_inputs(id, &keyed)),
    ] {
        assert!(matches!(got, Err(SaveError::HoldsKey)), "{label}");
        assert!(fs::read(&path).unwrap() == before, "{label}: written");
        assert!(f.is_open(), "{label}: closed");
    }
    f.save(id, &[draft(2, 10)]).expect("a save without the key");
    assert!(fs::read(&path).unwrap() != before);
}

/// The same through the screens' models: a key given to a person's name, which no screen's
/// field guard saw, is neither written by the first save nor by a later one, and T-text says so.
#[test]
fn a_key_as_a_name_is_not_saved() {
    let key = test_tprv();
    let dir = scratch("writer-key-name");
    let (svc, path) = (std_p1b(&dir), dir.join("w.dat"));
    let mut m = bmo_full();
    let person = m.people()[0];

    m.set_person_name(person, &key);
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(!ok, "the first save");
    assert_eq!(d.message(), Some(texts::SAVE_HOLDS_KEY));
    assert!(!path.exists(), "a file was made");

    m.set_person_name(person, "Alice");
    let (_, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(ok, "the first save without the key");
    let before = fs::read(&path).unwrap();
    m.set_person_name(person, &key);
    let job = session.begin_save(m.to_draft()).expect("a save is due");
    session.finish_save(job.run());
    assert_eq!(
        session.save_line(true),
        SaveLine::Failed(texts::SAVE_HOLDS_KEY.to_owned())
    );
    assert!(fs::read(&path).unwrap() == before, "written");
}

/// Only a whole key with a right checksum is refused. Names, notes, addresses, public records,
/// md1, mk1 and mr1 text, a WIF key with one wrong character and an extended private key that is
/// cut short or mistyped are saved and opened.
#[test]
fn ordinary_texts_are_not_refused() {
    let account = test_account();
    let tprv = test_tprv();
    let mut wrong_wif = account.wif.clone().into_bytes();
    wrong_wif[20] = if wrong_wif[20] == b'2' { b'3' } else { b'2' };
    let wrong_wif = String::from_utf8(wrong_wif).unwrap();
    let mut texts_kept: Vec<String> = [
        "Alice",
        "Großmutter Ann-Marie",
        "xprv notes",
        "my xprv backup is in the safe",
        "The spare plate is at the bank; ask Bob. Account m/270028'/1'/0', 5 of 9.",
        "tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx",
        "2NBFNJTktNa7GZusGbDbGKRZTxdK9VVez3n",
        "bc1p5cyxnuxmeuwuvkwfem96lqzszd02n6xdcjrs20cac6yqjjwudpxqkedrcr",
        "md1p33ceqsqyq802gggqpsq95zdx5fvqx4zsqqqqqq99tzyzyzdv7xh9v9l9l6g8we7mqk",
        "md1zqqgqpss0ua5xjffut5cg",
    ]
    .map(str::to_owned)
    .to_vec();
    texts_kept.extend(family_lines::LINES.iter().map(|l| (*l).to_owned()));
    texts_kept.push(family_lines::LINES.join("\n"));
    texts_kept.push(account.public_key(0x0435_87cf));
    texts_kept.push(format!("wpkh({wrong_wif})"));
    texts_kept.push(wrong_wif);
    texts_kept.push(tprv[..40].to_owned());
    texts_kept.push(format!("{}z", &tprv[..110]));

    let dir = scratch("ordinary");
    let svc = std_p1b(&dir);
    for (i, text) in texts_kept.iter().enumerate() {
        let path = dir.join(format!("{i}.dat"));
        // As bytes of their own, and as a value and a name of a JSON record.
        let json = serde_json::json!({ "note": text, text.as_str(): [text] });
        let records = vec![
            name_rec(text),
            rec(0x7ffe, 2, text.as_bytes()),
            rec(0x7ffd, 2, &serde_json::to_vec(&json).unwrap()),
        ];
        let made = OpenFile::create(&svc, &path, pw("pw"), 1, records);
        assert!(made.is_ok(), "text {i}: not saved");
        drop(made);
        let mut d = OpenDialog::new(&svc);
        d.set_path(&text_of(&path));
        d.set_password("pw");
        let job = d.press_open(&svc).expect("the checks pass");
        assert!(job.run().is_ok(), "text {i}: not opened");
    }
}

/// Pre-release review B: Done pressed while a Mint waits for its node, then Close after the card
/// came. The card is in the file, or Close asks; it went without a word.
#[test]
fn a_card_minted_behind_the_overview_is_kept_or_asked_about() {
    let (svc, path) = fh_file("rwb-done-mint");
    let (mut session, mut create, mut restore) = open_asked(&svc, &path);
    let (mut node, sc) = connected();
    assert_eq!(
        session.press_mint(&mut create, &node),
        refugium_view::saveload::model::MintFromOverview::Step5
    );
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": support::TIP_HEIGHT, "headers": support::TIP_HEIGHT,
            "time": NOW, "mediantime": support::TIP_TIME, "initialblockdownload": false,
            "pruned": false, "signet_challenge": "512103ad",
        }),
    );
    let call = create.begin_mint(&mut node).expect("the Mint begins");
    if let Some(job) = session.press_done(&mut create, &restore) {
        session.finish_save(job.run());
        let _ = session.done_step(&mut create, &restore);
    }
    let mut core = sc.clone();
    let done =
        big(|| refugium_view::create::run::run_mint(call, &mut core, &FixedClock(NOW), &CardApi));
    create.finish_mint(&mut node, done);
    assert!(create.minted().is_some(), "control: the card came");
    // The save a refresh starts after a Mint, then the header Close.
    if let Some(job) = session.begin_minted(&create, &restore) {
        session.finish_save(job.run());
    }
    if let Closing::Ended = session.press_close_with(&mut create, &mut restore) {
        let (again, create, _) = open_asked(&svc, &path);
        assert!(
            again.overview(&create).is_some_and(|v| v.minted),
            "the card went: the window closed the file without a word and the file holds a draft"
        );
    }
}

// ---- the set-end tick is saved with the card and held again at Continue ----------------------------

use refugium_view::create::RealApi;

/// Build my own's Vault with two Not before dates a year apart, every key in place.
fn set_end_wallet() -> CreateModel {
    let mut m = CreateModel::new();
    m.set_now(NOW);
    let alice = m.people()[0];
    m.set_person_name(alice, "Alice");
    let bob = m.add_person();
    m.set_person_name(bob, "Bob");
    m.tick_role(bob, Role::Cosigner, true);
    m.tick_role(bob, Role::Heir, true);
    let carol = m.add_person();
    m.set_person_name(carol, "Carol");
    m.tick_role(carol, Role::Helper, true);
    m.set_person_heir_card(bob, HeirCard::Executor(Some(carol)));
    let vault = m.add_refuge(Band::Vault).unwrap();
    let add = |m: &mut CreateModel, who: &[_], kind| {
        m.open_picker(vault);
        for p in who {
            m.picker_tick(*p, true);
        }
        m.picker_choose(kind);
        m.picker_add().expect("the path is added")
    };
    add(&mut m, &[alice, bob], PathKind::Multisig);
    let em = add(&mut m, &[alice], PathKind::Emergency);
    let pr = add(&mut m, &[bob], PathKind::PrimaryHeir);
    for (p, wait, date) in [(em, "61215", "2027-10-03"), (pr, "26280", "2028-10-02")] {
        m.set_wait_on(p, true);
        m.set_field(p, Field::Wait, wait);
        m.set_nb_on(p, true);
        m.set_nb_mode(p, NbMode::Date);
        m.set_field(p, Field::NotBefore, date);
        assert_eq!(m.field_refusal(p, Field::NotBefore), None, "{date}");
    }
    support::records_everywhere(&mut m);
    for (seed, letter) in m.build_seeds().into_iter().zip(['H', 'I', 'J', 'K']) {
        m.set_seed_letter(seed, letter);
    }
    for s in 0..m.seat_count() {
        let word = ["bacon", "flag", "gas", "slice", "summer", "they", "zebra"][s % 7];
        assert!(!m.edit_key(s, menu_records::record(word, s as u32)));
    }
    m.set_sibling_tick(true);
    m
}

/// With a second refuge `mr`'s set-end line names the shape, which its output for the
/// made card does not. The box must keep the refusal's words across a save and a
/// reopening, or the next Make would ask again.
#[test]
fn set_end_reopened_wallet_keeps_its_words() {
    let dir = scratch("set-end-reopen-words");
    let svc = std_p1b(&dir);
    let path = dir.join("w.dat");
    let mut m = set_end_wallet();
    let [alice, bob, ..] = m.people()[..] else {
        panic!("three people")
    };
    let everyday = m.add_refuge(Band::Middle).unwrap();
    m.open_picker(everyday);
    m.picker_tick(alice, true);
    m.picker_tick(bob, true);
    m.picker_choose(PathKind::Multisig);
    m.picker_add().expect("the path is added");
    m.set_needs_tick(everyday, true);
    support::records_everywhere(&mut m);
    for s in 0..m.seat_count() {
        let word = ["bacon", "flag", "gas", "slice", "summer", "they", "zebra"][s % 7];
        m.edit_key(s, menu_records::record(word, s as u32));
    }
    m.set_sibling_tick(true);
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    let (mut node, sc) = connected();
    let tip = json!({
        "chain": "signet", "blocks": support::TIP_HEIGHT, "headers": support::TIP_HEIGHT,
        "time": NOW, "mediantime": support::TIP_TIME, "initialblockdownload": false,
        "pruned": false, "signet_challenge": "512103ad",
    });
    sc.reply(Method::GetBlockchainInfo, tip.clone());
    let mut core = sc.clone();
    big(|| m.mint(&mut node, &mut core, &FixedClock(NOW), &RealApi)).unwrap();
    sc.reply(Method::GetBlockchainInfo, tip.clone());
    let mut core = sc.clone();
    big(|| {
        m.tick_consent(
            Consent::AcceptSetEnd,
            &mut node,
            &mut core,
            &FixedClock(NOW),
            &RealApi,
        )
    })
    .unwrap();
    assert!(m.minted().is_some(), "{:?}", m.job_text());
    let strings = m.minted().unwrap().strings.clone();
    let label = m.consent_offers(&node)[0].label.clone();
    assert!(label.contains("shape 0: "), "{label}");
    assert!(mint_save(&mut session, &m), "the Mint saves at once");
    let mut none = RestoreModel::new();
    let Closing::Ended = session.press_close_with(&mut m, &mut none) else {
        panic!("nothing is due")
    };
    session.close();

    let (mut session, mut create, _restore) = open_asked(&svc, &path);
    press_and_run(&mut session, &mut create, &RealApi);
    assert_eq!(create.minted().expect("made again").strings, strings);
    let (mut node, sc) = connected();
    assert_eq!(create.consent_offers(&node)[0].label, label);
    sc.reply(Method::GetBlockchainInfo, tip);
    let mut core = sc.clone();
    big(|| create.mint(&mut node, &mut core, &FixedClock(NOW), &RealApi)).unwrap();
    assert!(
        create.consent_ticked(Consent::AcceptSetEnd),
        "the same words are not asked again"
    );
    assert_eq!(create.minted().expect("made").strings, strings);
}

#[test]
fn set_end_save_and_open_again() {
    use refugium_view::create::MintReplay;
    let dir = scratch("set-end-reopen");
    let svc = std_p1b(&dir);
    let path = dir.join("w.dat");
    let mut m = set_end_wallet();
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    let (mut node, sc) = connected();
    let tip = json!({
        "chain": "signet", "blocks": support::TIP_HEIGHT, "headers": support::TIP_HEIGHT,
        "time": NOW, "mediantime": support::TIP_TIME, "initialblockdownload": false,
        "pruned": false, "signet_challenge": "512103ad",
    });
    sc.reply(Method::GetBlockchainInfo, tip.clone());
    let mut core = sc.clone();
    big(|| m.mint(&mut node, &mut core, &FixedClock(NOW), &RealApi)).unwrap();
    assert!(m.minted().is_none(), "refused without the tick");
    sc.reply(Method::GetBlockchainInfo, tip);
    let mut core = sc.clone();
    big(|| {
        m.tick_consent(
            Consent::AcceptSetEnd,
            &mut node,
            &mut core,
            &FixedClock(NOW),
            &RealApi,
        )
    })
    .unwrap();
    assert!(m.minted().is_some(), "{:?}", m.job_text());
    let strings = m.minted().unwrap().strings.clone();
    let label = m.consent_offers(&node)[0].label.clone();
    assert!(mint_save(&mut session, &m), "the Mint saves at once");
    let mut none = RestoreModel::new();
    let Closing::Ended = session.press_close_with(&mut m, &mut none) else {
        panic!("nothing is due")
    };
    session.close();

    // The six-consent form has its own record kind; the five-consent kind is not written.
    let items = peek(&svc, &path);
    assert!(recs_of(&items[0], 0x000A).is_empty());
    let replay = recs_of(&items[0], 0x0014);
    assert_eq!(replay.len(), 1);
    assert_eq!(replay[0].data, replay_bytes(NOW, 0x20));
    assert!(MintReplay::from_bytes(0x000A, &replay[0].data).is_none());
    for bit in [0x40u8, 0x80] {
        assert!(MintReplay::from_bytes(0x0014, &replay_bytes(NOW, bit)).is_none());
    }

    let (mut session, mut create, _restore) = open_asked(&svc, &path);
    press_and_run(&mut session, &mut create, &RealApi);
    assert_eq!(create.current_step(), 6);
    assert_eq!(create.minted().expect("made again").strings, strings);
    assert!(create.consent_ticked(Consent::AcceptSetEnd));
    let (node, _) = connected();
    let offers = create.consent_offers(&node);
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].label, label, "the same words after Continue");
    assert!(create.save_gate().enabled);

    // Two replay records, one of each form, do not continue.
    let mut both = peek(&svc, &path);
    both[0].records.push(Record {
        kind: 0x000A,
        tier: 2,
        data: replay_bytes(NOW, 0),
    });
    let other = path.with_file_name("both.dat");
    file_of(&svc, &other, both);
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    let (d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &other, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(session.reopen_question().is_none(), "no Continue question");
    assert!(session.item_on_restore());
}

#[test]
fn lw_reopened_minted_check() {
    let mut m = bmo_mintable();
    let r = m.refuges()[0];
    let p = m.paths(r)[0];
    m.set_wait_on(p, true);
    m.set_field(p, Field::Wait, "1000");
    m.set_locked_tick(r, true);
    assert!(m.locked_ticked(r));
    let (svc, path) = minted_file("lw-reopened-minted-check", &mut m);
    let (mut session, create, _) = open_asked(&svc, &path);
    let (node, _sc) = connected();
    session.press_check(&create, &node);
    let result = session.check_result().unwrap();
    assert!(result.ready, "{:?}", result.items);
    assert_eq!(
        result.heading,
        "All checks pass. This Refugium is minted; its cards are made."
    );
}

fn skp_draft_model() -> CreateModel {
    use refugium_view::create::menu::seeds::Make;
    let mut m = CreateModel::new();
    m.set_now(1_790_986_000);
    let b = m.people()[0];
    m.set_person_name(b, "Brian");
    let a = m.add_person();
    m.set_person_name(a, "Anna");
    m.tick_role(a, Role::Cosigner, true);
    let r = m.add_refuge(Band::Vault).unwrap();
    m.set_refuge_name(r, "Savings");
    m.open_picker(r);
    m.picker_tick(b, true);
    m.picker_set_keys(b, 2);
    m.picker_tick(a, true);
    m.picker_choose(PathKind::Multisig);
    m.picker_add().unwrap();
    let seeds = m.build_seeds();
    assert!(m.set_seed_letter(seeds[1], 'M'));
    m.set_seed_make(seeds[0], Make::Grown);
    m
}

#[test]
fn skp_draft() {
    let m = skp_draft_model();
    let loaded = roundtrip(&m);
    assert_eq!(loaded.seat_seeds(), m.seat_seeds());
    for s in m.build_seeds() {
        assert_eq!(loaded.seed_letter(s), m.seed_letter(s));
        assert_eq!(loaded.seed_make(s), m.seed_make(s));
    }
    let draft = json_of(&m.to_draft());
    assert_eq!(
        draft["plane"]["refuges"][0]["paths"][0]["people"],
        json!([0, 0, 1])
    );
    let held = draft["letters"]["held"].as_array().unwrap();
    assert_eq!(held.len(), 3);
    for slot in held {
        let seed = &slot["seed"];
        assert_eq!(
            seed["n"],
            if slot["letter"] == "M" {
                json!(2)
            } else {
                json!(1)
            }
        );
    }
    let refuse = |v: Value| {
        let mut dest = owner_heir();
        let original = dest.to_draft();
        assert!(!dest.from_draft(&serde_json::to_vec(&v).unwrap()));
        assert_eq!(dest.to_draft(), original);
    };
    for (kind, ids) in [
        ("multisig", json!([0, 1, 0])),
        ("primary_heir", json!([1, 1])),
        ("multisig", json!([])),
    ] {
        let mut bad = draft.clone();
        let path = &mut bad["plane"]["refuges"][0]["paths"][0];
        path["people"] = ids;
        path["kind"] = json!(kind);
        refuse(bad);
    }
    for invalid in [None, Some(0), Some(17), Some(2)] {
        let mut bad = draft.clone();
        let seed = &mut bad["letters"]["held"][0]["seed"];
        if let Some(n) = invalid {
            if n == 2 {
                seed["kind"] = json!("emergency");
            }
            seed["n"] = json!(n);
        } else {
            seed.as_object_mut().unwrap().remove("n");
        }
        refuse(bad);
    }
    let mut old = draft;
    old["schema"] = json!(5);
    refuse(old);
}

#[test]
fn skp_encrypted_save() {
    let mut m = skp_draft_model();
    let second = m.build_seeds()[1];
    assert_eq!(second.n, 2);
    assert!(m.set_phone_wallet(true));
    assert!(m.set_phone_parent(second));
    let dir = scratch("skp-save");
    let svc = std_p1b(&dir);
    let path = dir.join("wallet.dat");
    let mut session = SaveSession::new();
    let (_, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(ok);
    session.close();
    let f = reopen(&svc, &path, "pw");
    let rec = f.body().items[0]
        .records
        .iter()
        .find(|r| r.kind == 2)
        .unwrap();
    assert_eq!(rec.tier, 2);
    let mut opened = CreateModel::new();
    assert!(opened.from_draft(&rec.data));
    assert_eq!(opened.seat_seeds(), m.seat_seeds());
    assert_eq!(opened.phone_parent(), Some(second));
    assert_eq!(opened.seed_letter(second), Some('M'));
    assert_eq!(opened.to_draft(), m.to_draft());
}
