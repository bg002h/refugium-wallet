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
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use mr_gui::zero_free::ZeroFree;
use refugium_view::create::CreateModel;
use refugium_view::saveload::model::weak_password;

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
