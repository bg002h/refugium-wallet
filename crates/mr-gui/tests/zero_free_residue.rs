//! Freed-heap residue behind mr-gui's allocator (FIX_sec-rw-mrgui-zero-free section 5): the
//! zxcvbn strength check and a Create draft leave no copy of a typed text in freed heap. This
//! test binary's global allocator is mr-gui's `ZeroFree` over a scanning allocator that hands
//! out zeroed blocks and, while armed, looks in every block it is given to free for the 8-byte
//! marker `Qz7Lw2Vx`; a block freed with the marker in it is a copy that was not wiped. Each
//! test runs in its own process under nextest, so the counter is the test's own.
//!
//! It does NOT cover: blocks still live when a window ends, memory this allocator never sees
//! (stack, registers, Slint's C++ side, C libraries and the OS), and the installed allocator of
//! the mr-gui binary itself (main.rs's own row `zf_main_installs_zero_free` checks that).

use std::alloc::{GlobalAlloc, Layout, System};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

use mr_gui::zero_free::ZeroFree;
use refugium_view::create::CreateModel;
use refugium_view::restore::scan_record::ConfigEnv;
use refugium_view::saveload::file::{Clock, OsRandom, SaveServices, StdOps};
use refugium_view::saveload::format::KdfParams;
use refugium_view::saveload::model::{SaveDialog, SaveSession, weak_password};

/// The marker: eight bytes no test text holds by chance.
const MARK: &[u8] = b"Qz7Lw2Vx";
/// A typed password that starts with the marker: 22 characters, so zxcvbn scores it.
const PW: &str = "Qz7Lw2Vx-pass-Kt9Rm4Hs";

static ARMED: AtomicBool = AtomicBool::new(false);
static HITS: AtomicUsize = AtomicUsize::new(0);

/// The scanning allocator `ZeroFree` wraps here (the scan of FIX_sec-rw-sl-dialog-pw, as in crates/refugium-view/tests/save_residue.rs, rw#186).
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
static A: ZeroFree<Scan> = ZeroFree(Scan);

/// Blocks freed with the marker in them while `f` runs.
fn freed_with_mark(f: impl FnOnce()) -> usize {
    HITS.store(0, Ordering::SeqCst);
    ARMED.store(true, Ordering::SeqCst);
    f();
    ARMED.store(false, Ordering::SeqCst);
    HITS.load(Ordering::SeqCst)
}

/// SL-13's strength check on a typed password frees no block that still holds it.
#[test]
fn zf_zxcvbn_frees_no_password() {
    let mut weak = None;
    let left = freed_with_mark(|| weak = Some(weak_password(std::hint::black_box(PW))));
    assert_eq!(weak, Some(false), "the password's strength");
    assert_eq!(
        left, 0,
        "blocks freed holding the password after the strength check: {left}"
    );
}

/// A Create draft built and dropped frees no block that still holds a typed name.
#[test]
fn zf_create_draft_frees_no_name() {
    let mut m = CreateModel::new();
    assert!(m.start_toggle_preset("owner-heir").is_ok());
    let a = m.participants()[0];
    m.set_name(a, "Qz7Lw2Vx-Ann");
    let left = freed_with_mark(|| drop(std::hint::black_box(m.to_draft())));
    assert_eq!(
        left, 0,
        "blocks freed holding the name after a draft: {left}"
    );
}
struct TestClock(AtomicU64);

impl Clock for TestClock {
    fn now_secs(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

/// A Create draft with a marked name, saved first and then saved again and again: no block freed
/// anywhere in a later save (the job's run included, where `items::name_to_write` parses the
/// draft) holds the name (rvr1-sldpw-m2-later-save-churn).
#[test]
fn zf_later_save_frees_no_name() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("zf-later-save");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("home")).unwrap();
    let cfg = dir.join("cfg").to_string_lossy().into_owned();
    let svc = SaveServices {
        clock: Arc::new(TestClock(AtomicU64::new(1_000))),
        ops: Arc::new(StdOps),
        kdf: KdfParams::TEST,
        random: Arc::new(OsRandom),
        env: ConfigEnv {
            xdg_config_home: Some(cfg.clone()),
            home: Some(dir.join("home").to_string_lossy().into_owned()),
            appdata: Some(cfg),
        },
    };
    let path = dir.join("home").join("later.dat");
    let mut session = SaveSession::new();
    let mut d = SaveDialog::new(&svc);
    d.set_path(&path.to_string_lossy());
    d.set_password("pw");
    d.set_again("pw");
    let job = d
        .press_save(&svc, CreateModel::new().to_draft())
        .expect("the checks pass");
    assert!(d.finish(job.run(), &mut session), "{:?}", d.message());
    drop(d);

    let mut m = CreateModel::new();
    assert!(m.start_toggle_preset("owner-heir").is_ok());
    for (i, name) in ["Qz7Lw2Vx-Ann", "Qz7Lw2Vx-Ben"].into_iter().enumerate() {
        let who = m.people()[i];
        m.set_name(who, name);
    }
    let first = m.to_draft();
    let second = m.to_draft();
    let left = freed_with_mark(|| {
        for draft in [first, second] {
            let job = session.begin_save(draft).expect("an item is open");
            let done = job.run();
            session.finish_save(done);
        }
        drop(session);
    });
    assert_eq!(
        left, 0,
        "blocks freed holding a name in later saves: {left}"
    );
}
