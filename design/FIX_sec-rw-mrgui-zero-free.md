# FIX_sec-rw-mrgui-zero-free: mr-gui's global allocator zeroes every block it frees

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-22. Class: other (not a funds path). Track: small (no flag,
type a holder sees, command or holder-visible text; ruled by coordinator
agent-reports/architect-sec-dialogpw-guiresidual.md Point 1 Q1, option (a)). Base: origin/main
3400a779335e11d21b481aec482aa468bb6f432c; every line number below is at that base. Gate:
`FIX=design/FIX_sec-rw-mrgui-zero-free.md env -u DISPLAY -u WAYLAND_DISPLAY PATH=/scratch/cache/fakebin:$PATH nix develop "git+file://$PWD" -c bash scripts/sec-rw-mrgui-zero-free-fix-gate.sh all`
(committed with this document; its header says what it does not cover). Modelled on mnemonic-refugium's
FIX_sec-mr-valve-zero-free (branch fix/sec-mr-valve-zero-free, c2a770e6; reviews r1 and r2); section 9 lists where
this one differs. It touches only mr-gui (a new module, `lib.rs`'s module list, `main.rs`), one new test file and one
sentence of design/SPEC_ui_refugium_wallet.md; no file of FIX_sec-rw-sl-dialog-pw, whose build merged as rw#186 (9b27f8e4).

## 1. Rows this closes

| Row (coordinator `status/secret-criticals.md`) | Grade | What this FIX does |
|---|---|---|
| secfix-rw-sldlg-zxcvbn-copies | I | closes it at the build merge: the copies zxcvbn makes and frees are zeroed when freed; row `zf_zxcvbn_frees_no_password` goes from 144 freed copies on the base to 0 |
| secfix-rw-sldlg-model-draft-churn | M | closes it at the build merge (the row names freed copies; the copies the models hold live are A5b's `k-arena-absent`); row `zf_create_draft_frees_no_name` goes from 4 to 0 for `to_draft`; the due check's and open's churn close by the same mechanism, not by their own row |
| saveload-plaintext-not-zeroized | I | closes its freed half (`items.rs` `loaded_draft`'s clone and `Continuation` when freed, the models' churn). FIX_sec-rw-sl-dialog-pw's build merged as rw#186 (9b27f8e4), so the row closes at this FIX's build merge (architect Q2) |

Narrowed, not closed (section 8 says why): `saveload-argon2-zeroize-off` and `rw163-s1-m2-argon2-matrix` (argon2's
heap blocks, the memory matrix included, are zeroed when freed; its stack copies are not; the `zeroize` feature was off when this FIX was
written and is on in crates/refugium-view/Cargo.toml:46 now, and no row here measures either), `arch1122-rw-p13-slint-keystroke-residue` (the Rust half of Slint's and winit's freed strings is zeroed;
the C libraries' key buffers are not).

No FOLLOWUPS line is added in the PR. After the merge, the coordinator updates the rows above (section 10 step 3).

## 2. Defect

`crates/mr-gui/src/main.rs:1-9` installs no global allocator, so mr-gui runs on Rust's `System` allocator (glibc
`malloc` on Linux, `HeapAlloc` on Windows). Neither clears a freed block, the old block a moving `realloc` leaves, or the
tail an in-place shrink splits off. So every plain copy of a secret that Rust code in mr-gui makes and drops stays
readable in freed heap until the block is reused. The measured case: SL-13's strength check
(`crates/refugium-view/src/saveload/model.rs:225-227`, `weak_password`, called on every edit of "Password" from the
12th character on through the probe at `crates/mr-gui/src/save_load.rs:243-247`) passes the typed password to
`zxcvbn::zxcvbn`, which frees 144 heap blocks still holding it on one call with a 22-character password (row
`zf_zxcvbn_frees_no_password` on the base). The Create and Restore models free draft copies the same way
(FIX_sec-rw-sl-dialog-pw section 8: `to_draft` 4, due check 3, open 37).

## 3. Rule (spec delta)

design/SPEC_ui_refugium_wallet.md §10.1, a new bullet after the "Residual:" bullet (L5342-5346), the architect's
text verbatim (block `fix-D-spec`):

"- Freed heap: mr-gui's global allocator zeroes every block it frees and moves every reallocation, so a copy that Rust
code in mr-gui makes and frees (the app, zxcvbn, serde_json, Slint's Rust side) does not stay in freed memory. It does
not wipe live buffers, the stack, or memory that C or C++ libraries, the graphics driver or the OS allocate outside it."

Decided edge cases (code-level, decided here):
- The allocator is `pub struct ZeroFree<A: GlobalAlloc>(pub A)` in a new module `crates/mr-gui/src/zero_free.rs`
  (`lib.rs` holds module declarations only, `scripts/check-unwrap-deny.sh`), and `main.rs` installs
  `#[global_allocator] static ALLOC: ZeroFree<System> = ZeroFree(System);`. Both mr-gui processes (the launcher and
  the UI child) are this binary, so both run on it. Test binaries of the lib and of `tests/` are not the binary and
  keep their own allocator.
- `dealloc` writes zeros over all `layout.size()` bytes, then frees through the inner allocator. The write is
  `std::ptr::write_bytes` followed by `zeroize::optimization_barrier` over the block (zeroize 1.9.0, already a
  dependency of mr-gui; the barrier is an empty `asm!` that takes the block's address and may read memory, so the
  compiler cannot drop the zeros as dead stores before `free`; glibc's `explicit_bzero` is the same memset plus
  barrier). It is portable (Linux and the windows-gnu target), unlike mr's `libc::explicit_bzero`, and it is a
  memset, not zeroize's per-byte volatile loop, so a large free (argon2's matrix, image buffers) costs a memset.
  Bytes of the chunk beyond `layout.size()` (the inner allocator's rounding) were never written by Rust and are not
  zeroed.
- `realloc` always moves, grow or shrink: the new block from the inner `alloc`; on null it returns null and leaves
  the old block live and unchanged (the `GlobalAlloc` contract); else it copies `min(layout.size(), new_size)` bytes
  and frees the old block through `ZeroFree::dealloc` (zeroed). So no in-place shrink tail and no in-place grow
  stays unzeroed. The inner `realloc` is never called.
- `alloc` and `alloc_zeroed` defer to the inner allocator unchanged.
- No printed text, exit code, flag or holder-visible behaviour changes. No toolkit-manual lockstep (no `mr` or
  `md-cli` flag or text).

## 4. Code delta (block `fix-D-code`)

The production block replaces the RED commit's pass-through `dealloc` and `realloc` (block `fix-R-rows` creates the
module with both deferring to the inner allocator, which is the base's behaviour, so the rows compile and fail on
it) with the zeroing ones, and adds `wipe`. Applied after block `fix-R-rows`.

```diff fix-D-code
diff --git i/crates/mr-gui/src/zero_free.rs w/crates/mr-gui/src/zero_free.rs
index c4671a9b..7448d2f4 100644
--- i/crates/mr-gui/src/zero_free.rs
+++ w/crates/mr-gui/src/zero_free.rs
@@ -14,8 +14,24 @@ use std::alloc::{GlobalAlloc, Layout};
 /// An allocator that zeroes every block it frees and moves every resize.
 pub struct ZeroFree<A: GlobalAlloc>(pub A);
 
-// SAFETY: every method defers to the inner allocator (the base's behaviour: the
-// production block of FIX_sec-rw-mrgui-zero-free replaces `dealloc` and `realloc`).
+/// Writes zeros over the `len` bytes at `p`. The write is kept: the
+/// optimization barrier makes the compiler treat the bytes as read after it,
+/// so it cannot drop the write as dead before the free (the same memset plus
+/// barrier glibc's `explicit_bzero` is).
+///
+/// # Safety
+/// `p` holds `len` writable bytes.
+unsafe fn wipe(p: *mut u8, len: usize) {
+    // SAFETY: the caller guarantees `p` holds `len` writable bytes.
+    unsafe { std::ptr::write_bytes(p, 0, len) };
+    // SAFETY: as above; the bytes were just written, so they are initialized.
+    zeroize::optimization_barrier(unsafe { std::slice::from_raw_parts(p, len) });
+}
+
+// SAFETY: `alloc` and `alloc_zeroed` defer to the inner allocator; `dealloc`
+// only writes zeros into the block it is given before the inner allocator
+// frees it; `realloc` is the inner `alloc`, a copy of the kept bytes and this
+// `dealloc`, and a failed `alloc` leaves the old block live and unchanged.
 unsafe impl<A: GlobalAlloc> GlobalAlloc for ZeroFree<A> {
     unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
         // SAFETY: the caller's guarantees for `layout` pass through.
@@ -26,12 +42,27 @@ unsafe impl<A: GlobalAlloc> GlobalAlloc for ZeroFree<A> {
         unsafe { self.0.alloc_zeroed(layout) }
     }
     unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
-        // SAFETY: the caller's guarantees for `ptr` and `layout` pass through.
+        // SAFETY: `ptr` is a live block of this allocator with `layout`, so it
+        // holds `layout.size()` writable bytes until it is freed below.
+        unsafe { wipe(ptr, layout.size()) };
+        // SAFETY: `ptr` was allocated by the inner allocator with `layout`.
         unsafe { self.0.dealloc(ptr, layout) }
     }
     unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
-        // SAFETY: the caller's guarantees pass through.
-        unsafe { self.0.realloc(ptr, layout, new_size) }
+        // SAFETY: the caller guarantees `new_size` is non-zero and, rounded up
+        // to `layout.align()`, fits an isize; `layout.align()` is valid.
+        let new = unsafe { Layout::from_size_align_unchecked(new_size, layout.align()) };
+        // SAFETY: `new` has a non-zero size.
+        let q = unsafe { self.0.alloc(new) };
+        if !q.is_null() {
+            // SAFETY: `ptr` holds `layout.size()` bytes and `q` holds
+            // `new_size`; both are live, so they do not overlap.
+            unsafe { std::ptr::copy_nonoverlapping(ptr, q, layout.size().min(new_size)) };
+            // SAFETY: `ptr` is a live block of this allocator with `layout`.
+            unsafe { self.dealloc(ptr, layout) };
+        }
+        // A null `q` leaves `ptr` live and unchanged, as `GlobalAlloc` requires.
+        q
     }
 }
 
```

```diff fix-D-spec
diff --git i/design/SPEC_ui_refugium_wallet.md w/design/SPEC_ui_refugium_wallet.md
index 42ba1b87..3d2da48c 100644
--- i/design/SPEC_ui_refugium_wallet.md
+++ w/design/SPEC_ui_refugium_wallet.md
@@ -5346,6 +5346,11 @@ the hot seed (§4.6). The rules below apply to both, except where a rule names t
   in freed memory until it is reused. No full secret is ever assembled outside the
   locked buffer. Core dumps stay off while a secret is held (framework addendum P-13,
   accepted by Brian's decision, 2026-10-05 10:35Z; O-11 closed).
+- Freed heap: mr-gui's global allocator zeroes every block it frees and moves every
+  reallocation, so a copy that Rust code in mr-gui makes and frees (the app, zxcvbn,
+  serde_json, Slint's Rust side) does not stay in freed memory. It does not wipe live
+  buffers, the stack, or memory that C or C++ libraries, the graphics driver or the OS
+  allocate outside it.
 - By default a secret field is exposed without its value (its role and a label such as
   "Passphrase, hidden"), so a screen-reader user can find it. Its value, and its length,
   are exposed only after the user turns that on for the screen, with a warning that
```

## 5. New rows (block `fix-R-rows`)

No existing test changes. Seven new rows, in three test binaries:

- Four unit rows in `zero_free.rs`'s `tests` module (the lib's unit-test binary). Each drives a local
  `ZeroFree<Rec>`, where `Rec` is a recording allocator over `System` that, at its own `dealloc`, counts the nonzero
  bytes of the WHOLE block it is given before it frees it. So every byte is checked, the first 32 included (the
  valve's rows could not check bytes 0-31, glibc's list words: valve r2 M-2 and secret row
  fixr1-valve-m2-red-range-narrow), and the check does not depend on the heap layout. `Rec::realloc` moves (a new
  block, the copy, its own `dealloc` of the old one, so the old block is checked) and counts its calls, so a
  `ZeroFree` that defers a resize to the inner allocator is seen. A `fail` flag makes `Rec::alloc` return null for
  the guard row.
- One row in `main.rs` (the binary's unit-test binary, built from `main.rs` with its `#[global_allocator]`), Linux
  only: a 4096-byte `Vec` of 0xA5 with a live 64-byte guard after it, dropped, read back through `/proc/self/mem` (a
  file read, not a Rust read of freed memory); bytes 32 to 4095 must hold no 0xA5. It fails when `main.rs` drops
  the `#[global_allocator]` line (gate plant PNOGLOBAL). It checks installation only; the whole-block check is the
  unit rows'.
- Two rows in a new integration test binary `crates/mr-gui/tests/zero_free_residue.rs`, whose global allocator is
  `ZeroFree` over FIX_sec-rw-sl-dialog-pw's scanning allocator `Scan` (as in crates/refugium-view/tests/save_residue.rs, rw#186) (hands out zeroed blocks; while armed, counts
  blocks it is given to free that hold the 8-byte marker `Qz7Lw2Vx`). Behind `ZeroFree`, `Scan` sees each block
  after it was zeroed, so a count above 0 is a freed copy `ZeroFree` did not wipe. Each test runs in its own process
  under nextest, so the counter is the test's own.

| Row | Test binary | Shows | RED on base + block `fix-R-rows` (as run) |
|---|---|---|---|
| `zf_free_zeroes_whole_block` | mr-gui lib | `dealloc` zeroes all `layout.size()` bytes | `freed block keeps 4096 of 4096 bytes nonzero` |
| `zf_realloc_grow_zeroes_old` | mr-gui lib | a grow moves, copies, and the old block reads zero at its free; the inner `realloc` is never called | `old block keeps 4096 of 4096 bytes nonzero` |
| `zf_realloc_shrink_zeroes_old` | mr-gui lib | a shrink moves, copies its head, and the whole old block (tail included) reads zero; the inner `realloc` is never called | `old block keeps 4096 of 4096 bytes nonzero` |
| `zf_realloc_fail_keeps_block` | mr-gui lib | guard: a resize that cannot be met returns null, frees nothing and leaves the block's bytes | PASS (guard row) |
| `zf_main_installs_zero_free` | mr-gui bin (Linux) | the binary installs the allocator | `freed block keeps 4064 marker bytes` |
| `zf_zxcvbn_frees_no_password` | zero_free_residue | `weak_password` on a 22-character typed password frees no block holding it | `blocks freed holding the password after the strength check: 144` |
| `zf_create_draft_frees_no_name` | zero_free_residue | a Create draft built and dropped frees no block holding a typed name | `blocks freed holding the name after a draft: 4` |

```diff fix-R-rows
diff --git i/crates/mr-gui/src/lib.rs w/crates/mr-gui/src/lib.rs
index a8f0f263..43b26d6b 100644
--- i/crates/mr-gui/src/lib.rs
+++ w/crates/mr-gui/src/lib.rs
@@ -34,3 +34,4 @@ pub mod test_hooks;
 pub mod ui;
 pub mod wizard;
 pub mod worker;
+pub mod zero_free;
diff --git i/crates/mr-gui/src/main.rs w/crates/mr-gui/src/main.rs
index 04d13042..741e49c1 100644
--- i/crates/mr-gui/src/main.rs
+++ w/crates/mr-gui/src/main.rs
@@ -4,6 +4,44 @@
 #![windows_subsystem = "windows"]
 #![deny(clippy::unwrap_used, clippy::expect_used)]
 
+use mr_gui::zero_free::ZeroFree;
+use std::alloc::System;
+
+/// UI spec §10.1 "Freed heap": every block the app frees is zeroed first.
+#[global_allocator]
+static ALLOC: ZeroFree<System> = ZeroFree(System);
+
 fn main() -> std::process::ExitCode {
     mr_gui::args::main_with(std::env::args_os())
 }
+
+/// The binary's allocator row (FIX_sec-rw-mrgui-zero-free section 5): this
+/// test binary is built from this file, so a plain `Vec` goes through the
+/// installed global allocator. The freed block is read back through
+/// `/proc/self/mem` (a file read, not a Rust read of freed memory), with a
+/// live guard block after it so it stays a heap chunk; bytes `[32, N)` are
+/// checked, clear of glibc's free-list words. Linux only (`/proc`).
+#[cfg(all(test, target_os = "linux"))]
+mod tests {
+    use std::fs::File;
+    use std::hint::black_box;
+    use std::os::unix::fs::FileExt;
+
+    const N: usize = 4096;
+    const MARK: u8 = 0xA5;
+
+    /// A block the binary frees holds none of its bytes past glibc's words.
+    #[test]
+    fn zf_main_installs_zero_free() {
+        let mem = File::open("/proc/self/mem").unwrap();
+        let block = black_box(vec![MARK; N]);
+        let guard = black_box(vec![1u8; 64]);
+        let addr = block.as_ptr() as usize;
+        drop(block);
+        let mut buf = [0u8; N];
+        mem.read_exact_at(&mut buf, addr as u64).unwrap();
+        drop(guard);
+        let left = buf[32..].iter().filter(|&&b| b == MARK).count();
+        assert_eq!(left, 0, "freed block keeps {left} marker bytes");
+    }
+}
diff --git i/crates/mr-gui/src/zero_free.rs w/crates/mr-gui/src/zero_free.rs
new file mode 100644
index 00000000..c4671a9b
--- /dev/null
+++ w/crates/mr-gui/src/zero_free.rs
@@ -0,0 +1,205 @@
+//! The zero-on-free allocator (FIX_sec-rw-mrgui-zero-free; UI spec §10.1
+//! "Freed heap"). `ZeroFree` wraps an allocator: it writes zeros over every
+//! block before it frees it, and resizes a block by allocating the new one,
+//! copying the kept bytes, then zeroing and freeing the old one (never in
+//! place). So a copy of a secret that Rust code in mr-gui makes and frees
+//! (the app, zxcvbn, serde_json, Slint's Rust side) does not stay in freed
+//! memory. `main.rs` installs `ZeroFree<System>` as the global allocator.
+//! It does not wipe live blocks, the stack, or memory that C or C++ code
+//! allocates outside it.
+#![deny(clippy::unwrap_used, clippy::expect_used)]
+
+use std::alloc::{GlobalAlloc, Layout};
+
+/// An allocator that zeroes every block it frees and moves every resize.
+pub struct ZeroFree<A: GlobalAlloc>(pub A);
+
+// SAFETY: every method defers to the inner allocator (the base's behaviour: the
+// production block of FIX_sec-rw-mrgui-zero-free replaces `dealloc` and `realloc`).
+unsafe impl<A: GlobalAlloc> GlobalAlloc for ZeroFree<A> {
+    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
+        // SAFETY: the caller's guarantees for `layout` pass through.
+        unsafe { self.0.alloc(layout) }
+    }
+    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
+        // SAFETY: the caller's guarantees for `layout` pass through.
+        unsafe { self.0.alloc_zeroed(layout) }
+    }
+    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
+        // SAFETY: the caller's guarantees for `ptr` and `layout` pass through.
+        unsafe { self.0.dealloc(ptr, layout) }
+    }
+    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
+        // SAFETY: the caller's guarantees pass through.
+        unsafe { self.0.realloc(ptr, layout, new_size) }
+    }
+}
+
+/// The zero-on-free rows (FIX_sec-rw-mrgui-zero-free section 5). Each row
+/// drives a `ZeroFree` over a recording allocator that, at its own `dealloc`,
+/// counts the nonzero bytes of the WHOLE block it is given, before it frees
+/// it: so every byte of the block is checked, the first ones included.
+#[cfg(test)]
+mod tests {
+    use super::ZeroFree;
+    use std::alloc::{GlobalAlloc, Layout, System};
+    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
+
+    const N: usize = 4096;
+    const MARK: u8 = 0xA5;
+
+    /// The inner allocator: `System`, recording every free and every resize.
+    #[derive(Default)]
+    struct Rec {
+        /// When set, every `alloc` fails (returns null).
+        fail: AtomicBool,
+        /// Blocks freed.
+        frees: AtomicUsize,
+        /// Size of the last block freed.
+        last_size: AtomicUsize,
+        /// Nonzero bytes the last freed block held when it was freed.
+        last_nonzero: AtomicUsize,
+        /// Calls of this allocator's `realloc`.
+        reallocs: AtomicUsize,
+    }
+
+    // SAFETY: every block comes from `System`; `dealloc` reads the block's
+    // `layout.size()` bytes, all written by the test, before it frees it.
+    unsafe impl GlobalAlloc for Rec {
+        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
+            if self.fail.load(Ordering::SeqCst) {
+                return std::ptr::null_mut();
+            }
+            // SAFETY: the caller's guarantees for `layout` pass through.
+            unsafe { System.alloc(layout) }
+        }
+        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
+            // SAFETY: `ptr` is live with `layout.size()` initialized bytes.
+            let block = unsafe { std::slice::from_raw_parts(ptr, layout.size()) };
+            let nonzero = block.iter().filter(|&&b| b != 0).count();
+            self.last_size.store(layout.size(), Ordering::SeqCst);
+            self.last_nonzero.store(nonzero, Ordering::SeqCst);
+            self.frees.fetch_add(1, Ordering::SeqCst);
+            // SAFETY: `ptr` was allocated by `System` with `layout`.
+            unsafe { System.dealloc(ptr, layout) }
+        }
+        /// A resize as an allocator that moves does it: a new block, the kept
+        /// bytes copied, the old block freed (and so checked) as it is.
+        unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
+            self.reallocs.fetch_add(1, Ordering::SeqCst);
+            // SAFETY: the caller's guarantees pass through.
+            let new = unsafe { Layout::from_size_align_unchecked(new_size, layout.align()) };
+            // SAFETY: `new` has a non-zero size.
+            let q = unsafe { self.alloc(new) };
+            if !q.is_null() {
+                // SAFETY: both blocks are live and hold at least the copied bytes.
+                unsafe { std::ptr::copy_nonoverlapping(ptr, q, layout.size().min(new_size)) };
+                // SAFETY: `ptr` is live with `layout`.
+                unsafe { self.dealloc(ptr, layout) };
+            }
+            q
+        }
+    }
+
+    /// A live block of `N` bytes of `MARK` from `zf`.
+    fn marked(zf: &ZeroFree<Rec>) -> (*mut u8, Layout) {
+        let l = Layout::from_size_align(N, 8).unwrap();
+        // SAFETY: non-zero size.
+        let p = unsafe { zf.alloc(l) };
+        assert!(!p.is_null());
+        // SAFETY: `p` holds `N` writable bytes.
+        unsafe { p.write_bytes(MARK, N) };
+        (p, l)
+    }
+
+    /// Whether the `len` bytes at `p` are all `MARK`.
+    fn all_marked(p: *const u8, len: usize) -> bool {
+        // SAFETY: the caller passes a live block of at least `len` bytes.
+        unsafe { std::slice::from_raw_parts(p, len) }
+            .iter()
+            .all(|&b| b == MARK)
+    }
+
+    /// A freed block holds no byte of what it held: every byte reads zero
+    /// when the inner allocator frees it.
+    #[test]
+    fn zf_free_zeroes_whole_block() {
+        let zf = ZeroFree(Rec::default());
+        let (p, l) = marked(&zf);
+        // SAFETY: `p` is a live block of `zf` with `l`.
+        unsafe { zf.dealloc(p, l) };
+        let (size, left) = (
+            zf.0.last_size.load(Ordering::SeqCst),
+            zf.0.last_nonzero.load(Ordering::SeqCst),
+        );
+        assert_eq!(zf.0.frees.load(Ordering::SeqCst), 1, "frees");
+        assert_eq!(size, N, "freed size");
+        assert_eq!(left, 0, "freed block keeps {left} of {N} bytes nonzero");
+    }
+
+    /// A grown block moves and keeps its bytes; the old block reads zero
+    /// when it is freed, and the inner allocator never resizes.
+    #[test]
+    fn zf_realloc_grow_zeroes_old() {
+        let zf = ZeroFree(Rec::default());
+        let (p, l) = marked(&zf);
+        // SAFETY: `p` is a live block of `zf` with `l`; the size is non-zero.
+        let q = unsafe { zf.realloc(p, l, 16 * N) };
+        assert!(!q.is_null(), "the grow failed");
+        let left = zf.0.last_nonzero.load(Ordering::SeqCst);
+        let (frees, reallocs) = (
+            zf.0.frees.load(Ordering::SeqCst),
+            zf.0.reallocs.load(Ordering::SeqCst),
+        );
+        let kept = all_marked(q, N);
+        // SAFETY: `q` is a live block of `zf` with the grown layout.
+        unsafe { zf.dealloc(q, Layout::from_size_align(16 * N, 8).unwrap()) };
+        assert_eq!(frees, 1, "the old block was not freed");
+        assert_eq!(left, 0, "old block keeps {left} of {N} bytes nonzero");
+        assert_eq!(reallocs, 0, "the inner allocator resized the block");
+        assert!(kept, "contents not copied");
+    }
+
+    /// A shrunk block moves and keeps its head; the old block reads zero
+    /// when it is freed, its tail included, and the inner allocator never
+    /// resizes (an in-place shrink would leave the tail unzeroed).
+    #[test]
+    fn zf_realloc_shrink_zeroes_old() {
+        let zf = ZeroFree(Rec::default());
+        let (p, l) = marked(&zf);
+        // SAFETY: `p` is a live block of `zf` with `l`; the size is non-zero.
+        let q = unsafe { zf.realloc(p, l, 100) };
+        assert!(!q.is_null(), "the shrink failed");
+        let left = zf.0.last_nonzero.load(Ordering::SeqCst);
+        let (frees, reallocs) = (
+            zf.0.frees.load(Ordering::SeqCst),
+            zf.0.reallocs.load(Ordering::SeqCst),
+        );
+        let kept = all_marked(q, 100);
+        // SAFETY: `q` is a live block of `zf` with the shrunk layout.
+        unsafe { zf.dealloc(q, Layout::from_size_align(100, 8).unwrap()) };
+        assert_eq!(frees, 1, "the old block was not freed");
+        assert_eq!(left, 0, "old block keeps {left} of {N} bytes nonzero");
+        assert_eq!(reallocs, 0, "the inner allocator resized the block");
+        assert!(kept, "contents not copied");
+    }
+
+    /// A resize that cannot be met returns null and leaves the old block live
+    /// and unchanged (a guard row: GREEN before the fix too).
+    #[test]
+    fn zf_realloc_fail_keeps_block() {
+        let zf = ZeroFree(Rec::default());
+        let (p, l) = marked(&zf);
+        zf.0.fail.store(true, Ordering::SeqCst);
+        // SAFETY: `p` is a live block of `zf` with `l`; the size is non-zero.
+        let q = unsafe { zf.realloc(p, l, 2 * N) };
+        zf.0.fail.store(false, Ordering::SeqCst);
+        let frees = zf.0.frees.load(Ordering::SeqCst);
+        assert!(q.is_null(), "a resize that cannot be met succeeded");
+        assert_eq!(frees, 0, "the old block was freed when the resize failed");
+        let kept = all_marked(p, N);
+        // SAFETY: a failed realloc leaves `p` live with `l`.
+        unsafe { zf.dealloc(p, l) };
+        assert!(kept, "the block changed when the resize failed");
+    }
+}
diff --git i/crates/mr-gui/tests/zero_free_residue.rs w/crates/mr-gui/tests/zero_free_residue.rs
new file mode 100644
index 00000000..eba26f21
--- /dev/null
+++ w/crates/mr-gui/tests/zero_free_residue.rs
@@ -0,0 +1,83 @@
+//! Freed-heap residue behind mr-gui's allocator (FIX_sec-rw-mrgui-zero-free section 5): the
+//! zxcvbn strength check and a Create draft leave no copy of a typed text in freed heap. This
+//! test binary's global allocator is mr-gui's `ZeroFree` over a scanning allocator that hands
+//! out zeroed blocks and, while armed, looks in every block it is given to free for the 8-byte
+//! marker `Qz7Lw2Vx`; a block freed with the marker in it is a copy that was not wiped. Each
+//! test runs in its own process under nextest, so the counter is the test's own.
+//!
+//! It does NOT cover: blocks still live when a window ends, memory this allocator never sees
+//! (stack, registers, Slint's C++ side, C libraries and the OS), and the installed allocator of
+//! the mr-gui binary itself (main.rs's own row `zf_main_installs_zero_free` checks that).
+
+use std::alloc::{GlobalAlloc, Layout, System};
+use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
+
+use mr_gui::zero_free::ZeroFree;
+use refugium_view::create::CreateModel;
+use refugium_view::saveload::model::weak_password;
+
+/// The marker: eight bytes no test text holds by chance.
+const MARK: &[u8] = b"Qz7Lw2Vx";
+/// A typed password that starts with the marker: 22 characters, so zxcvbn scores it.
+const PW: &str = "Qz7Lw2Vx-pass-Kt9Rm4Hs";
+
+static ARMED: AtomicBool = AtomicBool::new(false);
+static HITS: AtomicUsize = AtomicUsize::new(0);
+
+/// The scanning allocator `ZeroFree` wraps here (the scan of FIX_sec-rw-sl-dialog-pw, as in crates/refugium-view/tests/save_residue.rs, rw#186).
+struct Scan;
+
+// SAFETY: every call goes to `System`; `alloc` zeroes the block so `dealloc` reads only bytes
+// that were written, and it reads them before the block is given back.
+unsafe impl GlobalAlloc for Scan {
+    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
+        unsafe { System.alloc_zeroed(layout) }
+    }
+    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
+        if ARMED.load(Ordering::SeqCst) && layout.size() >= MARK.len() {
+            let block = unsafe { std::slice::from_raw_parts(ptr, layout.size()) };
+            if block.windows(MARK.len()).any(|w| w == MARK) {
+                HITS.fetch_add(1, Ordering::SeqCst);
+            }
+        }
+        unsafe { System.dealloc(ptr, layout) }
+    }
+}
+
+#[global_allocator]
+static A: ZeroFree<Scan> = ZeroFree(Scan);
+
+/// Blocks freed with the marker in them while `f` runs.
+fn freed_with_mark(f: impl FnOnce()) -> usize {
+    HITS.store(0, Ordering::SeqCst);
+    ARMED.store(true, Ordering::SeqCst);
+    f();
+    ARMED.store(false, Ordering::SeqCst);
+    HITS.load(Ordering::SeqCst)
+}
+
+/// SL-13's strength check on a typed password frees no block that still holds it.
+#[test]
+fn zf_zxcvbn_frees_no_password() {
+    let mut weak = None;
+    let left = freed_with_mark(|| weak = Some(weak_password(std::hint::black_box(PW))));
+    assert_eq!(weak, Some(false), "the password's strength");
+    assert_eq!(
+        left, 0,
+        "blocks freed holding the password after the strength check: {left}"
+    );
+}
+
+/// A Create draft built and dropped frees no block that still holds a typed name.
+#[test]
+fn zf_create_draft_frees_no_name() {
+    let mut m = CreateModel::new();
+    assert!(m.choose_preset("owner-heir"));
+    let a = m.participants()[0];
+    m.set_name(a, "Qz7Lw2Vx-Ann");
+    let left = freed_with_mark(|| drop(std::hint::black_box(m.to_draft())));
+    assert_eq!(
+        left, 0,
+        "blocks freed holding the name after a draft: {left}"
+    );
+}
```

## 6. RED and GREEN (as run)

The RED command (from the tree root, in the dev shell, `env -u DISPLAY -u WAYLAND_DISPLAY`; `JOBS` defaults to 2):

    cargo nextest run --locked --build-jobs "${JOBS:-2}" -j "${JOBS:-2}" -p mr-gui --lib --bins --test zero_free_residue --no-fail-fast -E 'test(/(^|::)zf_/)'

On the base with block `fix-R-rows` applied (seen 2026-11-22 and again by the gate 2026-11-23) it exits 100 and prints, among its lines:

    freed block keeps 4096 of 4096 bytes nonzero
    old block keeps 4096 of 4096 bytes nonzero
    freed block keeps 4064 marker bytes
    blocks freed holding the password after the strength check: 144
    blocks freed holding the name after a draft: 4
    7 tests run: 1 passed, 6 failed

With every block applied (the prototype) it exits 0 and prints `7 tests run: 7 passed`.

PROOF (the gate's `proof` stage, BASE plus every block, seen 2026-11-23): each planted mutant fails its rows:

| Plant | What it changes | Rows that fail (as run) |
|---|---|---|
| PHALF | `wipe` zeroes only the block's second half | `freed block keeps 2048 of 4096 bytes nonzero`: the three unit rows, `zf_main_installs_zero_free`, `zf_zxcvbn_frees_no_password`, `zf_create_draft_frees_no_name` (6; the guard row passes) |
| PSKIP | `wipe` zeroes from byte 32 on (the valve rows' blind spot) | `freed block keeps 32 of 4096 bytes nonzero`: the three unit rows and both residue rows (5); `zf_main_installs_zero_free` passes (it reads bytes 32 on only, the reason the unit rows check the whole block) |
| PINNER | `realloc` defers to the inner `realloc` | `old block keeps 4096 of 4096 bytes nonzero`: `zf_realloc_grow_zeroes_old`, `zf_realloc_shrink_zeroes_old` and both residue rows (4) |
| PFREEFAIL | `realloc` frees the old block when the new one is null | `the old block was freed when the resize failed`: `zf_realloc_fail_keeps_block` only (1) |
| PNOGLOBAL | `main.rs` loses its `#[global_allocator]` line | `freed block keeps 4064 marker bytes`: `zf_main_installs_zero_free` only (1) |

Not seen by any row: a mutant that drops the optimization barrier. The gate's info plant PNOBAR (the barrier line
deleted) prints `7 tests run: 7 passed`: in these test builds the zeros are read after they are written (by `Rec`
or `Scan`), and in main.rs's row the compiler kept the write without the barrier. So the barrier is argued (section
3), not measured.

## 7. Tests that change

None. Rows to watch, all GREEN in the gate's mr-gui suite with the fix: the tests that start the built `mr-gui`
binary (`tests/launcher.rs`, `tests/version.rs`, `tests/screenshots.rs`, `tests/xvfb.rs`, and on Windows
`tests/launcher_windows.rs`), since that binary now runs on `ZeroFree`; every other mr-gui and refugium-view test
binary keeps its own allocator. Seven new rows (section 5).

## 8. Scope (what this does NOT close)

- Live blocks: a copy still held (the models' drafts, `Continuation` while T30 shows, the Slint fields' text) is
  A5b's locked arena (`k-arena-absent`); a process end that frees nothing (an abort, `exit` with live blocks, a kill)
  leaves its live blocks as they were.
- The stack and registers (argon2's pre-hash `H0`, zxcvbn's or the codec's stack frames), kernel buffers, swap,
  core dumps (`k-core-dumps`).
- Memory C or C++ code allocates with `malloc` outside the Rust allocator: xkbcommon's and the X11/Wayland
  libraries' key buffers, fontconfig, the graphics driver, the portal's D-Bus buffers. So
  `arch1122-rw-p13-slint-keystroke-residue` narrows (its Rust half) but stays open, and P-13's accepted residual
  stands as written.
- argon2: its memory matrix (`vec![Block::default(); m_cost]`, argon2 0.5.3 lib.rs:230) and every other heap block
  it frees in mr-gui are now zeroed when freed; its stack copies are not. The `zeroize` feature was off when this FIX was
  written; crates/refugium-view/Cargo.toml:46 turns it on now, and no row here measures its effect. So
  `saveload-argon2-zeroize-off` and `rw163-s1-m2-argon2-matrix` narrow; the matrix is measured by `rw163_s1_m2_argon2_matrix` (rw#221); its stack copies are not.
- The optimization barrier in `wipe`: no row sees a `ZeroFree` that drops it (the info plant PNOBAR passes
  7 of 7), so a wipe that became a dead store would pass every row. The barrier is argued in section 3, not measured
  (`rw191-s1-m4`, `fixdoc-rwzf-barrier-unmeasured`).
- Test binaries other than the mr-gui binary's own (lib unit tests, `tests/*.rs`, refugium-view's) do not run on
  `ZeroFree`; they hold signet test data only.
- Cost: every resize copies (a doubling `Vec` copies O(total) bytes, as a moving `realloc` already did; glibc's
  `mremap` of a large chunk now holds the old and the new block at once), and every free writes its size in zeros
  (a 256 MiB argon2 matrix: one memset when the save ends). A large block allocated zeroed and never written has
  its pages touched by the zeroing before it is freed. Accepted: no timing row exists to change; the rows to watch
  (section 7) start the binary under xvfb.

## 9. Where this differs from FIX_sec-mr-valve-zero-free

- A new allocator, not a change to one: mr-sitting already had the valve; mr-gui had none. So the RED commit adds
  `ZeroFree` deferring to the inner allocator (the base's behaviour) and the GREEN commit makes it zero.
- Zeroing is `write_bytes` plus `zeroize::optimization_barrier`, not `libc::explicit_bzero`: mr-gui builds for
  Windows too, and `libc` is a Linux-only dependency of mr-gui.
- The unit rows check the whole block at its free through an inner recording allocator, not bytes 32 to 4095
  through `/proc/self/mem`, so they have no blind spot (valve r2 M-2) and run on every target. Only the
  installation row reads `/proc/self/mem` (Linux only).
- The guard row fails `Rec::alloc` on purpose, not with an impossible size, so it is deterministic and does not
  depend on a process-wide flag (valve r1 N-2).
- No heap-dump loop: mr-gui has no heap-residue script; the residue rows are the scanning-allocator rows of
  FIX_sec-rw-sl-dialog-pw, run behind `ZeroFree`.
- No memlock interaction: mr-gui locks no memory (A5b).

## 10. Build order (one PR)

1. RED commit: block `fix-R-rows` (with the pass-through `ZeroFree`). The RED command prints section 6's lines
   and exits 100.
2. GREEN commit: blocks `fix-D-code` and `fix-D-spec`. The RED command prints `7 tests run: 7 passed`; then the
   full CI surface (the gate's `proof` stage, and CI on the PR head: linux, windows, xvfb jobs).
3. After merge (coordinator, not in the PR): `secfix-rw-sldlg-zxcvbn-copies` and
   `secfix-rw-sldlg-model-draft-churn` closed at the merge commit; `saveload-plaintext-not-zeroized` closed at the
   merge commit (rw#186 merged first); the narrowed rows of section 1 annotated.

## 11. Gate

`FIX=design/FIX_sec-rw-mrgui-zero-free.md env -u DISPLAY -u WAYLAND_DISPLAY PATH=/scratch/cache/fakebin:$PATH nix develop "git+file://$PWD" -c bash scripts/sec-rw-mrgui-zero-free-fix-gate.sh all`
(stages red and proof: the rows, five plants, fmt, clippy for Linux and windows-gnu, check-unwrap-deny static, and
mr-gui's whole nextest suite). Run by the author 2026-11-23 (OUT=/scratch/cache/zf-gate3), `fails: 0`, exit 0, 43 `ok`
lines: red (every expect line, six rows fail, the guard row passes), GREEN `7 tests run: 7 passed`, the five plants
as in section 6, info PNOBAR `7 tests run: 7 passed`, fmt, clippy Linux and x86_64-pc-windows-gnu, unwrap-deny
static, mr-gui nextest `710 tests run: 710 passed, 20 skipped`. The header comment changed after that run (one
"does NOT cover" sentence); no command changed. The build gate is still full CI on the build PR.
