//! The kits tests' shared values: the family's saved records and a save file with faults.
//! Signet test keys only.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use refugium_view::restore::RestoreModel;
use refugium_view::saveload::file::{
    Clock, FileOps, LockError, LockGuard, OpenFile, OsRandom, SaveServices, StdOps, WriteFile,
};
use refugium_view::saveload::format::{Item, KdfParams, Record};
use refugium_view::saveload::model::{OpenDialog, SaveSession};

use super::family::LINES;

/// The record kinds the tests write (the file format's numbers).
pub const CARD_TEXT: u16 = 0x0004;
pub const CARD_DIGEST: u16 = 0x0005;
pub const PLATE: u16 = 0x0006;
pub const SEAT_CHECK: u16 = 0x0007;
pub const KIT_NOTES: u16 = 0x0009;
pub const NETWORK: u16 = 0x000E;
pub const KITS: u16 = 0x0013;
/// A finished setup's item kind.
pub const SETUP: u8 = 3;

pub fn record(kind: u16, data: impl Into<Vec<u8>>) -> Record {
    Record {
        kind,
        tier: 2,
        data: data.into(),
    }
}

/// The family card's four strings.
pub fn card() -> Vec<String> {
    LINES[8..12].iter().map(|s| (*s).to_owned()).collect()
}

/// The family's eight key plates, seat 0 first (each entry space-separated strings).
pub fn plates() -> Vec<String> {
    LINES[0..8].iter().map(|s| (*s).to_owned()).collect()
}

/// The family's finished setup as records: card, digest, every plate and seat check.
pub fn setup() -> Vec<Record> {
    let digest = LINES[29].trim_start_matches("card digest: ");
    let mut v = vec![
        record(CARD_TEXT, card().join("\n")),
        record(CARD_DIGEST, digest),
    ];
    v.extend(plates().into_iter().map(|p| record(PLATE, p)));
    v.extend(LINES[13..21].iter().map(|c| record(SEAT_CHECK, *c)));
    v.push(record(NETWORK, "signet"));
    v
}

pub struct FixedClock;

impl Clock for FixedClock {
    fn now_secs(&self) -> u64 {
        1_797_805_524
    }
    fn utc_offset_secs(&self, _at_secs: u64) -> i32 {
        0
    }
}

/// The real file system; while `full` is set, creating a file fails (a full disk).
pub struct FaultOps {
    pub full: AtomicBool,
}

impl FileOps for FaultOps {
    fn len(&self, path: &Path) -> io::Result<u64> {
        StdOps.len(path)
    }
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        StdOps.read(path)
    }
    fn create(&self, path: &Path) -> io::Result<Box<dyn WriteFile>> {
        if self.full.load(Ordering::SeqCst) {
            return Err(io::Error::new(io::ErrorKind::StorageFull, "injected: full"));
        }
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

/// A fresh folder for `name`, this test's own: the harness names the test's thread after the
/// test, and two tests that share a `name` must not empty each other's folder. A thread
/// without a name (a spawned one) would share it, so that call panics.
pub fn scratch(name: &str) -> PathBuf {
    let thread = std::thread::current();
    let test = thread
        .name()
        .expect("scratch() is called on the test's own thread")
        .replace("::", "-");
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("kits")
        .join(test)
        .join(name);
    if d.exists() {
        fs::remove_dir_all(&d).unwrap();
    }
    fs::create_dir_all(&d).unwrap();
    d
}

/// Save services over `ops`, with the test KDF.
pub fn services(ops: Arc<FaultOps>) -> SaveServices {
    SaveServices {
        clock: Arc::new(FixedClock),
        ops,
        kdf: KdfParams::TEST,
        random: Arc::new(OsRandom),
        env: Default::default(),
    }
}

pub fn ops() -> Arc<FaultOps> {
    Arc::new(FaultOps {
        full: AtomicBool::new(false),
    })
}

/// A new file at `dir/w.dat` (password "pw") holding one finished setup of `records`.
pub fn new_file(svc: &SaveServices, dir: &Path, records: Vec<Record>) -> OpenFile {
    OpenFile::create(
        svc,
        &dir.join("w.dat"),
        refugium_view::saveload::format::Password::new("pw"),
        SETUP,
        records,
    )
    .unwrap()
}

/// The first item of an open file.
pub fn item(f: &OpenFile) -> Item {
    f.body().items[0].clone()
}

/// Open `dir/w.dat` into a session on Restore (a finished setup).
pub fn open_on_restore(svc: &SaveServices, dir: &Path) -> (SaveSession, RestoreModel) {
    let mut session = SaveSession::new();
    let mut create = refugium_view::create::CreateModel::new();
    let mut restore = RestoreModel::new();
    let mut d = OpenDialog::new(svc);
    d.set_path(&dir.join("w.dat").to_string_lossy());
    d.set_password("pw");
    let job = d.press_open(svc).expect("the checks pass");
    let ok = d.finish_with(job.run(), &mut create, &mut restore, &mut session);
    assert!(ok, "{:?}", d.message());
    if session.reopen_question().is_some() {
        assert!(session.open_in_restore(&mut restore));
    }
    assert!(session.item_is_setup_on_restore(), "opened on Restore");
    (session, restore)
}

/// The item of the file at `dir/w.dat`, as a fresh open reads it.
pub fn on_disk(svc: &SaveServices, dir: &Path) -> Item {
    let mut f = OpenFile::open(
        svc,
        &dir.join("w.dat"),
        refugium_view::saveload::format::Password::new("pw"),
    )
    .unwrap();
    let it = item(&f);
    f.close();
    it
}

// ----- the page's model on the family -----

use refugium_view::kits::moves::{Move, Refusal};
use refugium_view::kits::{KitsModel, NodeView, Seams};

/// The family's names by seat, with their letters and kit-note role words.
pub const FAMILY: [(&str, char, &str); 8] = [
    ("alice", 'O', "creator"),
    ("fay", 'E', "heir"),
    ("bob", 'F', "co-signer"),
    ("cara", 'C', "co-signer"),
    ("dan", 'J', "co-signer"),
    ("eve", 'L', "co-signer"),
    ("gus", 'B', "co-signer"),
    ("hal", 'H', "heir"),
];

/// Kit notes of (name, role word, letters).
pub fn notes(kits: &[(&str, &str, &[char])]) -> String {
    let mut out = String::new();
    for (name, role, letters) in kits {
        let seeds: Vec<String> = letters.iter().map(|l| format!("seed {l}")).collect();
        out.push_str(&format!(
            "kit {name} ({role}):\n  ms1 plates: {}\n",
            seeds.join(", ")
        ));
    }
    out
}

/// The family's kit notes.
pub fn family_notes() -> String {
    let kits: Vec<(&str, &str, [char; 1])> =
        FAMILY.iter().map(|(n, l, r)| (*n, *r, [*l])).collect();
    let kits: Vec<(&str, &str, &[char])> = kits.iter().map(|(n, r, l)| (*n, *r, &l[..])).collect();
    notes(&kits)
}

/// The finished setup with the family's kit notes.
pub fn family_setup() -> Vec<Record> {
    let mut r = setup();
    r.push(record(KIT_NOTES, family_notes()));
    r
}

/// Random bytes that count up: 01 02 .. 10, then 11 12 .. 20.
#[derive(Default)]
pub struct CountingRandom(std::sync::atomic::AtomicU8);

impl refugium_view::saveload::file::Random for CountingRandom {
    fn fill(&self, out: &mut [u8]) {
        for b in out {
            *b = self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
        }
    }
}

pub fn seams() -> Seams {
    Seams {
        clock: std::sync::Arc::new(FixedClock),
        random: std::sync::Arc::new(CountingRandom::default()),
        node: NodeView::default(),
        address: None,
        release: false,
    }
}

pub fn model_of(records: &[Record]) -> KitsModel {
    KitsModel::open(records, seams(), None, false).expect("the page opens")
}

/// The page of the family's setup.
pub fn family_model() -> KitsModel {
    model_of(&family_setup())
}

/// A move whose save answers Ok.
pub fn try_move(m: &mut KitsModel, mv: &Move) -> Result<(), Refusal> {
    let pending = m.propose(mv)?;
    m.commit(pending, Ok(())).expect("the save answered Ok");
    Ok(())
}

pub fn do_move(m: &mut KitsModel, mv: Move) {
    try_move(m, &mv).unwrap_or_else(|e| panic!("{mv:?}: {e:?}"));
}

pub fn who(m: &KitsModel, name: &str) -> usize {
    m.person(name).unwrap_or_else(|| panic!("no person {name}"))
}

/// The check file of one seed against the request saved into `dir`, as `kit-seed` writes it.
pub fn check_file(
    m: &KitsModel,
    request: &std::path::Path,
    letter: char,
    seat: u8,
) -> mr_codec::sitting::kit_files::CheckFile {
    use mr_codec::sitting::kit_files as kf;
    let bytes = std::fs::read(request).unwrap();
    let r = kf::read_request(&bytes).unwrap();
    let _ = m;
    kf::CheckFile {
        request: r.request,
        request_sha256: kf::request_sha256(&bytes),
        network: r.network,
        set: r.set,
        card: r.card,
        letter,
        seat,
        from: kf::From::Plate,
        passphrase: kf::Passphrase::None,
        copy: kf::CopyKind::Steel,
        seedhammer: kf::SeedHammer::Erased,
    }
}

/// Save the request into `dir` and record its number.
pub fn save_request(m: &mut KitsModel, dir: &std::path::Path) -> std::path::PathBuf {
    let (path, mv) = m.save_request(dir).expect("the request is written");
    do_move(m, mv);
    path
}

/// Read and accept a check file for one seed.
pub fn check_seed(m: &mut KitsModel, request: &std::path::Path, letter: char, seat: u8) {
    let text = check_file(m, request, letter, seat).to_text();
    let found = m.read_check(text.as_bytes()).expect("the file is read");
    let code = mr_codec::sitting::kit_files::check_code(text.as_bytes());
    let mv = m.code_typed(&found, &code).expect("the code agrees");
    do_move(m, mv);
}

/// Tick every code of a person's kit by its ending.
pub fn tick_all(m: &mut KitsModel, person: usize) {
    use refugium_view::kits::endings::Ending;
    let codes: Vec<String> = m
        .cards(person)
        .into_iter()
        .flat_map(|c| c.strings)
        .collect();
    for code in codes {
        match m.ending(person, &code[code.len() - 6..]) {
            Ending::Found(at) => do_move(m, Move::Tick { person, code: at }),
            Ending::Ticked(_) => {}
            other => panic!("{other:?} for {code}"),
        }
    }
}

/// The `0x0013` bytes with every kit given in 2020: a day given within a year counts as a look.
pub fn long_ago(bytes: Vec<u8>) -> Vec<u8> {
    fn walk(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Object(map) => {
                for (key, value) in map.iter_mut() {
                    if key == "given" && value.is_object() {
                        value["day"] = "2020-01-01".into();
                    } else {
                        walk(value);
                    }
                }
            }
            serde_json::Value::Array(list) => list.iter_mut().for_each(walk),
            _ => {}
        }
    }
    let mut v = serde_json::from_slice(&bytes).expect("the record is JSON");
    walk(&mut v);
    serde_json::to_vec(&v).expect("JSON")
}
