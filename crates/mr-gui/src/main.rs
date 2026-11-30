//! `mr-gui`: the Refugium Wallet desktop app.
// Addendum G-5: no console window on Windows. The launcher attaches to its
// parent's console for `--diagnostic` (G-5a).
#![windows_subsystem = "windows"]
#![deny(clippy::unwrap_used, clippy::expect_used)]

use mr_gui::zero_free::ZeroFree;
use std::alloc::System;

/// UI spec §10.1 "Freed heap": every block the app frees is zeroed first.
#[global_allocator]
static ALLOC: ZeroFree<System> = ZeroFree(System);

/// Runs before std's runtime plugs a closed standard fd, so a closed stdout is
/// seen (the constellation exit-code spec R8; `diagnostics::probe_std_fds`).
#[cfg(target_os = "linux")]
#[used]
#[unsafe(link_section = ".init_array")]
static PROBE: extern "C" fn() = mr_gui::diagnostics::probe_std_fds;

fn main() -> std::process::ExitCode {
    mr_gui::args::main_with(std::env::args_os())
}

/// The binary's allocator row (FIX_sec-rw-mrgui-zero-free section 5): this
/// test binary is built from this file, so a plain `Vec` goes through the
/// installed global allocator. The freed block is read back through
/// `/proc/self/mem` (a file read, not a Rust read of freed memory), with a
/// live guard block after it so it stays a heap chunk; bytes `[32, N)` are
/// checked, clear of glibc's free-list words. Linux only (`/proc`).
#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::fs::File;
    use std::hint::black_box;
    use std::os::unix::fs::FileExt;

    const N: usize = 4096;
    const MARK: u8 = 0xA5;

    /// A block the binary frees holds none of its bytes past glibc's words.
    #[test]
    fn zf_main_installs_zero_free() {
        // glibc's MALLOC_PERTURB_ fills every freed chunk, so the block would read clean with no
        // wipe at all: refuse to pass under it (rvzf-r1-m3-perturb-false-pass).
        let perturb = std::env::var("MALLOC_PERTURB_").unwrap_or_default();
        assert!(
            perturb.is_empty() || perturb.trim() == "0",
            "MALLOC_PERTURB_={perturb} fills freed blocks itself, so this row cannot see the wipe; unset it"
        );
        let mem = File::open("/proc/self/mem").unwrap();
        let block = black_box(vec![MARK; N]);
        let guard = black_box(vec![1u8; 64]);
        let addr = block.as_ptr() as usize;
        drop(block);
        let mut buf = [0u8; N];
        mem.read_exact_at(&mut buf, addr as u64).unwrap();
        drop(guard);
        let left = buf[32..].iter().filter(|&&b| b == MARK).count();
        assert_eq!(left, 0, "freed block keeps {left} marker bytes");
    }
}
