//! Real windows under Xvfb (addendum G-4, G-5a; plan U1's Done-when; R1-I9).
//!
//! The launcher runs with its real children: the UI child opens a real winit
//! window (femtovg when GL loads, else software; and `--software-render`) and
//! is made to fail *inside* its running event loop by a debug-only hook, after
//! or before its first frame. The launcher must then show UI §10.3's text
//! through the real message-only child. Each test:
//!
//! - reads the message window off Xvfb's framebuffer (`-fbdir`, XWD format)
//!   and compares it with the same message rendered headlessly by the same
//!   software renderer, so the window shows exactly that text;
//! - checks the text on stderr verbatim, and that no desktop helper ran;
//! - fails on ANY file written under HOME, the XDG directories, TMPDIR or the
//!   working directory (no residual is exempt here).
//!
//! These need an X server binary and the window-system libraries, so they are
//! `#[ignore]`d in the default run and run by `scripts/xvfb-tests.sh` (CI job
//! "xvfb"), which provides both and passes `--run-ignored only`.
//! `REFUGIUM_XVFB` names the Xvfb binary (default `Xvfb` on PATH).
//!
//! Display numbers: each test scans 200 numbers from `40 + pid % 400` (never a
//! desktop's :0 to :39), skips any with a live or unknown lock or a lone
//! socket, and reclaims a number whose lock names a dead pid (a runner's
//! earlier SIGKILLed servers leave lock and socket files behind). Xvfb is
//! stopped with SIGTERM (SIGKILL after 5 s) so it removes its own files.
#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::Read;
use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use mr_gui::screenshot;
use mr_gui::ui::MessageWindow;
use refugium_view::texts;
use slint::ComponentHandle;
use slint::platform::software_renderer::MinimalSoftwareWindow;
use std::rc::Rc;

const EXE: &str = env!("CARGO_BIN_EXE_mr-gui");
const SCREEN: (usize, usize) = (1280, 1024);
/// Environment the window stack may need from the test runner (library and
/// driver paths of the host or the Nix shell). Nothing that names a place to
/// write: HOME, the XDG directories and TMPDIR are the sandbox's.
const PASS_THROUGH: &[&str] = &[
    "LD_LIBRARY_PATH",
    "__EGL_VENDOR_LIBRARY_FILENAMES",
    "LIBGL_DRIVERS_PATH",
    "GBM_BACKENDS_PATH",
    "FONTCONFIG_FILE",
    "XKB_CONFIG_ROOT",
];

struct Xvfb {
    child: Child,
    display: String,
    fb: PathBuf,
}

/// How many display numbers one harness start scans.
const SCAN: u32 = 200;

/// The first display number this process tries: `40 + pid % 400`, so the scan
/// never reaches a desktop's own displays (:0 to :39).
fn default_base() -> u32 {
    40 + std::process::id() % 400
}

fn lock_path(n: u32) -> String {
    format!("/tmp/.X{n}-lock")
}

fn socket_path(n: u32) -> String {
    format!("/tmp/.X11-unix/X{n}")
}

/// An X lock file's text: the pid in ten columns, then a newline.
fn lock_text(pid: i32) -> String {
    format!("{pid:>10}\n")
}

/// Whether no process has this pid: signal 0 to it fails with ESRCH. (Any
/// other result, EPERM included, means the pid may be live.)
fn pid_is_gone(pid: i32) -> bool {
    // SAFETY: signal 0 only checks that the pid exists; `pid` is positive.
    let r = unsafe { libc::kill(pid, 0) };
    r == -1 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
}

/// Whether display number `n` may be tried. A free number (no lock, no
/// socket) may. A lock whose pid parses, is positive and names no process is
/// stale (a harness killed Xvfb with SIGKILL, which leaks both files): it and
/// the socket are removed and the number may be tried. EVERY other case
/// skips the number and removes nothing: a live pid (EPERM included), a lock
/// that is empty, unparsable or unreadable, a socket with no lock.
///
/// The lock is first moved aside (rename is atomic, so one of two processes
/// reclaiming the same number wins) and removed only if it still holds the
/// text judged stale; anything else is put back. Xvfb then refuses a display
/// whose lock it cannot create, which the caller treats as a lost race.
fn claim(n: u32) -> bool {
    let (lock, socket) = (lock_path(n), socket_path(n));
    let text = match std::fs::read_to_string(&lock) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return !Path::new(&socket).exists();
        }
        Err(_) => return false,
    };
    let Ok(pid) = text.trim().parse::<i32>() else {
        return false;
    };
    if pid <= 0 || !pid_is_gone(pid) {
        return false;
    }
    let aside = format!("{lock}.reclaim-{}", std::process::id());
    if std::fs::rename(&lock, &aside).is_err() {
        return false; // another process took it, or it is gone
    }
    if std::fs::read_to_string(&aside).ok().as_deref() != Some(text.as_str()) {
        // Not the stale lock any more (a live server made its own): put it back.
        let _ = std::fs::hard_link(&aside, &lock);
        let _ = std::fs::remove_file(&aside);
        return false;
    }
    let _ = std::fs::remove_file(&aside);
    let _ = std::fs::remove_file(&socket);
    true
}

impl Xvfb {
    fn start(dir: &Path) -> Xvfb {
        // A display number no other test of this run uses.
        Xvfb::start_scan(dir, default_base(), SCAN)
    }

    /// Start on the first of `base..base + count` that `claim` allows and
    /// that Xvfb then accepts.
    fn start_scan(dir: &Path, base: u32, count: u32) -> Xvfb {
        let bin = std::env::var("REFUGIUM_XVFB").unwrap_or_else(|_| "Xvfb".into());
        let fbdir = dir.join("fb");
        std::fs::create_dir_all(&fbdir).unwrap();
        for n in base..base + count {
            if !claim(n) {
                continue;
            }
            let child = Command::new(&bin)
                .arg(format!(":{n}"))
                .args(["-screen", "0", &format!("{}x{}x24", SCREEN.0, SCREEN.1)])
                .args(["-br", "-nolisten", "tcp", "-fbdir"])
                .arg(&fbdir)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap_or_else(|e| panic!("cannot start {bin}: {e} (set REFUGIUM_XVFB)"));
            // Dropped (so stopped with SIGTERM) on every path but the return.
            let mut x = Xvfb {
                child,
                display: format!(":{n}"),
                fb: fbdir.join("Xvfb_screen0"),
            };
            let until = Instant::now() + Duration::from_secs(10);
            while Instant::now() < until {
                // Ready once the socket exists AND the XWD header in -fbdir
                // carries the screen size: Xvfb creates that file before it
                // writes the header, and a read in between saw (0, 0).
                if Path::new(&socket_path(n)).exists() && x.fb_ready() {
                    return x;
                }
                if x.child.try_wait().unwrap().is_some() {
                    break; // lost a race for this number; try the next
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        panic!("no Xvfb display could be started");
    }

    /// SIGTERM, up to 5 s for the server to exit (it then removes its own
    /// lock and socket), then SIGKILL.
    fn stop(&mut self) {
        if !matches!(self.child.try_wait(), Ok(None)) {
            return; // already exited and reaped: its pid is not ours to signal
        }
        // SAFETY: SIGTERM to the pid of our own, still unreaped, child.
        unsafe { libc::kill(self.child.id() as libc::pid_t, libc::SIGTERM) };
        let until = Instant::now() + Duration::from_secs(5);
        while Instant::now() < until {
            if !matches!(self.child.try_wait(), Ok(None)) {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    /// Whether the XWD file exists and its header gives the screen size.
    fn fb_ready(&self) -> bool {
        let Ok(raw) = std::fs::read(&self.fb) else {
            return false;
        };
        let be = |i: usize| {
            raw.get(i * 4..i * 4 + 4)
                .map(|b| u32::from_be_bytes(b.try_into().unwrap()) as usize)
        };
        be(4) == Some(SCREEN.0) && be(5) == Some(SCREEN.1)
    }

    /// The screen as RGB rows, from the XWD file Xvfb keeps in `-fbdir`.
    fn screen(&self) -> Vec<[u8; 3]> {
        let raw = std::fs::read(&self.fb).unwrap();
        let be = |i: usize| u32::from_be_bytes(raw[i * 4..i * 4 + 4].try_into().unwrap());
        let header_size = be(0) as usize;
        let (width, height) = (be(4) as usize, be(5) as usize);
        let byte_order = be(7); // 0 LSBFirst
        let bits_per_pixel = be(11);
        let bytes_per_line = be(12) as usize;
        let ncolors = be(19) as usize;
        assert_eq!((width, height), SCREEN);
        assert_eq!(bits_per_pixel, 32, "Xvfb depth 24 stores 32-bit pixels");
        let data = &raw[header_size + ncolors * 12..];
        let mut out = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                let p = &data[y * bytes_per_line + x * 4..][..4];
                let v = if byte_order == 0 {
                    u32::from_le_bytes(p.try_into().unwrap())
                } else {
                    u32::from_be_bytes(p.try_into().unwrap())
                };
                out.push([(v >> 16) as u8, (v >> 8) as u8, v as u8]);
            }
        }
        out
    }
}

impl Drop for Xvfb {
    fn drop(&mut self) {
        self.stop();
    }
}

struct Sandbox {
    root: PathBuf,
    watched: PathBuf,
    bin: PathBuf,
    log: PathBuf,
}

impl Sandbox {
    fn new(name: &str) -> Sandbox {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("xvfb")
            .join(name);
        let _ = std::fs::remove_dir_all(&root);
        let watched = root.join("watched");
        for d in [
            "home", "config", "cache", "data", "state", "runtime", "tmp", "cwd",
        ] {
            std::fs::create_dir_all(watched.join(d)).unwrap();
        }
        std::fs::set_permissions(
            watched.join("runtime"),
            std::fs::Permissions::from_mode(0o700),
        )
        .unwrap();
        let (bin, log) = (root.join("bin"), root.join("log"));
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::create_dir_all(&log).unwrap();
        // Every desktop helper is a fake that records being run: with the
        // window-system libraries present, the message-only child must show
        // the message, and no helper may run.
        for h in mr_gui::launcher::HELPERS {
            let p = bin.join(h);
            std::fs::write(
                &p,
                format!(
                    "#!/bin/sh\necho ran > '{}/{h}.ran'\nexit 0\n",
                    log.display()
                ),
            )
            .unwrap();
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        Sandbox {
            root,
            watched,
            bin,
            log,
        }
    }

    fn launch(&self, x: &Xvfb, hooks: &str, args: &[&str], close_after_ms: u64) -> Child {
        let w = &self.watched;
        let mut cmd = Command::new(EXE);
        // Without it a program that offers mainnet opens on mainnet, and would look for the node
        // of this computer.
        cmd.args(["--network", "signet"])
            .args(args)
            .current_dir(w.join("cwd"))
            .env_clear()
            .env("PATH", &self.bin)
            .env("DISPLAY", &x.display)
            .env("HOME", w.join("home"))
            .env("XDG_CONFIG_HOME", w.join("config"))
            .env("XDG_CACHE_HOME", w.join("cache"))
            .env("XDG_DATA_HOME", w.join("data"))
            .env("XDG_STATE_HOME", w.join("state"))
            .env("XDG_RUNTIME_DIR", w.join("runtime"))
            .env("TMPDIR", w.join("tmp"))
            .env("REFUGIUM_TEST_HOOK", hooks)
            .env("REFUGIUM_TEST_CLOSE_AFTER_MS", close_after_ms.to_string())
            .env("REFUGIUM_TEST_FIRST_FRAME_TIMEOUT_MS", "20000")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        for k in PASS_THROUGH {
            if let Some(v) = std::env::var_os(k) {
                cmd.env(k, v);
            }
        }
        cmd.spawn().unwrap()
    }

    fn assert_nothing_written(&self) {
        self.assert_only_written(&[]);
    }

    /// Nothing is written but these files (paths under the watched folder). Each one named
    /// must exist, so an exemption cannot linger after the write it covers is gone.
    fn assert_only_written(&self, allowed: &[&str]) {
        let mut files = Vec::new();
        walk(&self.watched, &mut files);
        for a in allowed {
            assert!(
                files.contains(&self.watched.join(a)),
                "{a} was not written: {files:?}"
            );
        }
        files.retain(|f| !allowed.iter().any(|a| *f == self.watched.join(a)));
        assert!(
            files.is_empty(),
            "files written by the launcher or its children: {files:?}"
        );
    }

    fn helpers_run(&self) -> Vec<String> {
        std::fs::read_dir(&self.log)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect()
    }
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            walk(&p, out);
        } else {
            out.push(p);
        }
    }
}

/// A child's stderr, collected as it arrives.
type Shared = std::sync::Arc<std::sync::Mutex<String>>;

fn stderr_of(child: &mut Child) -> Shared {
    let out: Shared = Default::default();
    let o = out.clone();
    let mut err = child.stderr.take().unwrap();
    std::thread::spawn(move || {
        let mut buf = [0u8; 4096];
        while let Ok(n) = err.read(&mut buf) {
            if n == 0 {
                break;
            }
            o.lock()
                .unwrap()
                .push_str(&String::from_utf8_lossy(&buf[..n]));
        }
    });
    out
}

/// The window on the framebuffer: the bounding box of everything that is not
/// the black root (`-br`), as (x, y, w, h).
fn window_box(px: &[[u8; 3]]) -> Option<(usize, usize, usize, usize)> {
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
    for (i, p) in px.iter().enumerate() {
        if *p != [0, 0, 0] {
            let (x, y) = (i % SCREEN.0, i / SCREEN.0);
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
    }
    (x0 != usize::MAX).then(|| (x0, y0, x1 - x0 + 1, y1 - y0 + 1))
}

thread_local! {
    /// The headless window: Slint's platform is set once per process, so the
    /// window is made once and reused when the real window changes size
    /// while it is being mapped (a second `set_platform` fails with "The
    /// platform has already been initialized").
    static HEADLESS: std::cell::OnceCell<Rc<MinimalSoftwareWindow>> =
        const { std::cell::OnceCell::new() };
}

/// The message window as the headless software renderer draws it at `size`.
fn expected_message(message: &str, size: (usize, usize)) -> Vec<[u8; 3]> {
    let window = HEADLESS.with(|w| {
        w.get_or_init(|| screenshot::headless_window().unwrap())
            .clone()
    });
    let msg = MessageWindow::new().unwrap();
    msg.set_message(message.into());
    msg.show().unwrap();
    let frame = screenshot::capture(&window, (size.0 as u32, size.1 as u32), 1.0);
    msg.hide().unwrap();
    frame.rgb.chunks(3).map(|c| [c[0], c[1], c[2]]).collect()
}

/// Wait until the framebuffer shows exactly the expected window: `expected`
/// gives the image for a window size, or `None` while it cannot tell yet.
/// `context` describes the run (its stderr) for the failure message.
fn wait_for_window(
    x: &Xvfb,
    expected: impl Fn((usize, usize)) -> Option<Vec<[u8; 3]>>,
    context: impl Fn() -> String,
) {
    let until = Instant::now() + Duration::from_secs(30);
    let mut last = String::from("no window was ever drawn");
    while Instant::now() < until {
        let px = x.screen();
        let drawn = window_box(&px);
        if let Some((bw, bh)) = drawn.map(|(_, _, w, h)| (w, h))
            && last.starts_with("no window")
        {
            last = format!("a {bw}x{bh} window was drawn before the message was printed");
        }
        if let Some((bx, by, bw, bh)) = drawn
            && let Some(want) = expected((bw, bh))
        {
            let mut diff = 0;
            for yy in 0..bh {
                for xx in 0..bw {
                    if px[(by + yy) * SCREEN.0 + bx + xx] != want[yy * bw + xx] {
                        diff += 1;
                    }
                }
            }
            if diff == 0 {
                return;
            }
            last = format!("window {bw}x{bh} at {bx},{by}: {diff} pixels differ");
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    panic!(
        "the message window never showed the expected text: {last}; run so far: {}",
        context()
    );
}

/// The message the launcher printed, once it has: rebuilt from its parts and
/// checked verbatim against UI §10.3's composition.
fn printed_message(stderr: &str, crash: bool) -> Option<String> {
    let version = env!("CARGO_PKG_VERSION");
    let headline = if crash {
        texts::CRASH_HEADLINE
    } else {
        texts::START_FAILURE_HEADLINE
    };
    if !stderr.contains(headline) {
        return None;
    }
    let at = stderr
        .lines()
        .find_map(|l| l.strip_prefix(&format!("Version {version}, at ")))?
        .to_owned();
    let msg = if crash {
        let hint = stderr.contains(texts::SOFTWARE_RENDER_HINT);
        texts::crash_message(version, Some(&at), hint)
    } else {
        texts::start_failure_message(version, Some(&at), true, &[])
    };
    stderr.contains(&msg).then_some(msg)
}

/// Run the launcher under Xvfb with these hooks; wait for the message window
/// to show the printed text exactly; the window closes itself after 6 s (as
/// the user would). Returns the launcher's stderr.
fn shows_the_message(name: &str, hooks: &str, args: &[&str], crash: bool) -> String {
    let s = Sandbox::new(name);
    let x = Xvfb::start(&s.root);
    let mut child = s.launch(&x, hooks, args, 6000);
    let err = stderr_of(&mut child);
    let headless = std::cell::RefCell::new(None::<((usize, usize), Vec<[u8; 3]>)>);
    wait_for_window(
        &x,
        |size| {
            let msg = printed_message(&err.lock().unwrap(), crash)?;
            let mut h = headless.borrow_mut();
            if h.as_ref().is_none_or(|(s, _)| *s != size) {
                *h = Some((size, expected_message(&msg, size)));
            }
            h.as_ref().map(|(_, v)| v.clone())
        },
        || err.lock().unwrap().clone(),
    );
    let until = Instant::now() + Duration::from_secs(60);
    let status = loop {
        if let Some(st) = child.try_wait().unwrap() {
            break st;
        }
        assert!(Instant::now() < until, "the launcher did not exit");
        std::thread::sleep(Duration::from_millis(100));
    };
    std::thread::sleep(Duration::from_millis(200));
    let stderr = err.lock().unwrap().clone();
    // A crash is internal (101); a start failure cannot start (32): R12.
    assert_eq!(
        status.code(),
        Some(if crash { 101 } else { 32 }),
        "{stderr}"
    );
    let msg = printed_message(&stderr, crash).unwrap_or_else(|| panic!("{stderr}"));
    let at = msg.lines().nth(2).unwrap_or_default();
    assert!(at.contains("crates/mr-gui/src/child.rs:"), "{msg}");
    assert!(!stderr.contains("PLANTED-PAYLOAD"), "{stderr}");
    assert_eq!(
        s.helpers_run(),
        Vec::<String>::new(),
        "a helper ran: {stderr}"
    );
    s.assert_nothing_written();
    stderr
}

#[test]
#[ignore = "needs Xvfb and the window-system libraries: scripts/xvfb-tests.sh"]
fn crash_after_a_real_frame_shows_the_message_window() {
    let err = shows_the_message("crash", "ui-crash-after-drawn", &["--diagnostic"], true);
    // Whichever renderer drew the frame, the launcher saw it as a crash.
    assert!(err.contains("child ended: AfterFrame"), "{err}");
    if err.contains("femtovg child ended: AfterFrame") {
        assert!(err.contains(texts::SOFTWARE_RENDER_HINT), "{err}");
    }
    // Where GL is known to work (the flake's xvfb shell sets this, with Mesa's
    // llvmpipe), the femtovg path must be the one that drew: otherwise a
    // broken GL stack would pass here through the software fallback, and the
    // real-window femtovg coverage would vanish unseen (R2 A-M3).
    if std::env::var_os("REFUGIUM_XVFB_EXPECT_FEMTOVG").is_some() {
        assert!(err.contains("femtovg child ended: AfterFrame"), "{err}");
        assert!(err.contains(texts::SOFTWARE_RENDER_HINT), "{err}");
    }
}

#[test]
#[ignore = "needs Xvfb and the window-system libraries: scripts/xvfb-tests.sh"]
fn crash_of_the_software_child_shows_the_message_window_without_hint() {
    let err = shows_the_message(
        "crash-software",
        "ui-crash-after-drawn",
        &["--software-render", "--diagnostic"],
        true,
    );
    assert!(err.contains("software child ended: AfterFrame"), "{err}");
    assert!(!err.contains(texts::SOFTWARE_RENDER_HINT), "{err}");
}

#[test]
#[ignore = "needs Xvfb and the window-system libraries: scripts/xvfb-tests.sh"]
fn start_failure_in_real_windows_shows_the_message_window() {
    let err = shows_the_message(
        "start-failure",
        "ui-fail-at-first-draw",
        &["--diagnostic"],
        false,
    );
    // The software child really ran and failed too.
    assert!(err.contains("software child ended: BeforeFrame"), "{err}");
    assert!(!err.contains(texts::SOFTWARE_RENDER_HINT), "{err}");
}

/// The UI runs and the user closes it: exit 0, nothing written, no message.
#[test]
#[ignore = "needs Xvfb and the window-system libraries: scripts/xvfb-tests.sh"]
fn a_real_session_writes_nothing() {
    for args in [&[][..], &["--software-render"][..]] {
        let s = Sandbox::new(if args.is_empty() {
            "clean"
        } else {
            "clean-software"
        });
        let x = Xvfb::start(&s.root);
        let mut child = s.launch(&x, "", args, 1500);
        let err = stderr_of(&mut child);
        let status = child.wait().unwrap();
        std::thread::sleep(Duration::from_millis(200));
        let stderr = err.lock().unwrap().clone();
        assert!(status.success(), "{args:?}: {status:?} {stderr}");
        assert!(!stderr.contains("Refugium"), "{stderr}");
        assert!(s.helpers_run().is_empty());
        s.assert_nothing_written();
    }
}

/// Plan lane D23, D23-8 (lane U; plan review r3 build I-1): a real window,
/// launched with the debug-only hook `scripted-core-restore-set` (plan "Test
/// seams"), whose scripted Core serves checks 1 to 9, a Check, step 6 and a
/// Balance read for the restore set: the window walks Restore to Watching,
/// opens the dashboard, which shows the restore set's amounts, and opens Send,
/// enabled. The hook reports each stage on stderr, read from the window's
/// own state, then closes the window; the window is drawn on Xvfb's
/// framebuffer meanwhile.
#[test]
#[ignore = "needs Xvfb and the window-system libraries: scripts/xvfb-tests.sh"]
fn xvfb_round_restore_window() {
    let s = Sandbox::new("round-restore");
    let x = Xvfb::start(&s.root);
    let mut child = s.launch(
        &x,
        "scripted-core-restore-set",
        &["--software-render"],
        15_000,
    );
    let err = stderr_of(&mut child);
    let until = Instant::now() + Duration::from_secs(30);
    let mut drawn = None;
    while drawn.is_none() && Instant::now() < until {
        drawn = window_box(&x.screen());
        if drawn.is_none() {
            std::thread::sleep(Duration::from_millis(150));
        }
    }
    let until = Instant::now() + Duration::from_secs(90);
    let status = loop {
        if let Some(st) = child.try_wait().unwrap() {
            break st;
        }
        if Instant::now() > until {
            let _ = child.kill();
            panic!("the window did not end its walk: {}", err.lock().unwrap());
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    std::thread::sleep(Duration::from_millis(200));
    let stderr = err.lock().unwrap().clone();
    assert!(drawn.is_some(), "no window was drawn: {stderr}");
    for line in [
        "scripted-core-restore-set: Restore: Watching",
        "scripted-core-restore-set: Balance: Confirmed 0.00200000 sBTC, Unconfirmed 0.00000000 sBTC",
        "scripted-core-restore-set: Send: enabled",
    ] {
        assert!(stderr.contains(line), "{line:?} not reported: {stderr}");
    }
    assert!(status.success(), "{status:?} {stderr}");
    assert!(s.helpers_run().is_empty(), "a helper ran: {stderr}");
    // The dashboard opens with no explainer of its own (walk intro: the intro shows once, on
    // Start, and only with the hook `intro-auto` in a debug build), so no file is written.
    s.assert_nothing_written();
}

// ---- Display numbers: stale lock files (a runner's SIGKILLed earlier runs) ----

/// A pid that names no process: a child that has been waited for.
fn dead_pid() -> i32 {
    let mut c = Command::new("true").spawn().unwrap();
    let pid = c.id() as i32;
    c.wait().unwrap();
    assert!(pid_is_gone(pid), "pid {pid} still names a process");
    pid
}

/// Files made under /tmp for one test, removed on drop even when it fails. A
/// number whose lock now holds somebody else's text (another test process
/// started a server there) is left alone.
#[derive(Default)]
struct Planted {
    /// (display number, the lock text written, whether a socket was made)
    made: Vec<(u32, Option<String>, bool)>,
}

impl Planted {
    /// Make the lock (when `lock` is given) and socket files for `n`, only if
    /// neither exists (with no `lock`, only if there is no lock either); false, with nothing made, otherwise.
    fn plant(&mut self, n: u32, lock: Option<&str>, socket: bool) -> bool {
        let create = |p: String| {
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(p)
        };
        if lock.is_none() && Path::new(&lock_path(n)).exists() {
            return false; // a lone socket needs a number with no lock
        }
        if let Some(text) = lock {
            let Ok(mut f) = create(lock_path(n)) else {
                return false;
            };
            std::io::Write::write_all(&mut f, text.as_bytes()).unwrap();
        }
        if socket && create(socket_path(n)).is_err() {
            if lock.is_some() {
                let _ = std::fs::remove_file(lock_path(n));
            }
            return false;
        }
        self.made.push((n, lock.map(str::to_owned), socket));
        true
    }
}

impl Drop for Planted {
    fn drop(&mut self) {
        for (n, lock, socket) in &self.made {
            let now = std::fs::read_to_string(lock_path(*n)).ok();
            if now.is_some() && now != *lock {
                continue; // somebody else's lock now: not ours to remove
            }
            if lock.is_some() {
                let _ = std::fs::remove_file(lock_path(*n));
            }
            if *socket {
                let _ = std::fs::remove_file(socket_path(*n));
            }
        }
    }
}

/// A runner whose earlier runs left lock and socket files for dead pids must
/// still get a display, and the server the harness stops must remove its own
/// lock and socket. Every number this process's scan uses gets a stale lock
/// and socket (a number a live process holds, in a parallel test process, is
/// left alone and skipped by the harness too).
#[test]
#[ignore = "needs Xvfb and the window-system libraries: scripts/xvfb-tests.sh"]
fn starts_past_stale_locks_and_leaves_no_lock_or_socket_of_its_own() {
    let _one = one_at_a_time();
    let dead = lock_text(dead_pid());
    let base = default_base();
    let mut planted = Planted::default();
    let mut covered = 0;
    for n in base..base + SCAN {
        let already_stale = std::fs::read_to_string(lock_path(n))
            .ok()
            .and_then(|t| t.trim().parse::<i32>().ok())
            .is_some_and(|p| p > 0 && pid_is_gone(p));
        if planted.plant(n, Some(&dead), true) || already_stale {
            covered += 1;
        }
    }
    assert!(
        covered >= SCAN - 20,
        "only {covered} of {SCAN} numbers are stale"
    );
    let s = Sandbox::new("stale-locks");
    let x = Xvfb::start(&s.root);
    let n: u32 = x.display[1..].parse().unwrap();
    assert!(Path::new(&lock_path(n)).exists(), "the server made no lock");
    drop(x);
    assert!(
        !Path::new(&lock_path(n)).exists(),
        "the stopped server left its lock {}",
        lock_path(n)
    );
    assert!(
        !Path::new(&socket_path(n)).exists(),
        "the stopped server left its socket {}",
        socket_path(n)
    );
}

/// Held for a whole stale-lock test: these tests plant files on numbers that
/// another test's server may be about to take (Xvfb itself replaces an
/// unparsable lock it finds), so they run one at a time, whatever the runner.
fn one_at_a_time() -> std::fs::File {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(dir).unwrap();
    let f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join("xvfb-stale-locks.lock"))
        .unwrap();
    // SAFETY: flock on a descriptor this function owns; released on close.
    assert_eq!(unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX) }, 0);
    f
}

/// The last number of this process's scan that `planted` can make with this
/// lock text (and a socket): the far end, away from where scans start. A
/// number is first put through the harness's own `claim`, so a stale pair (a
/// lock naming a dead pid, as a runner's earlier SIGKILLed servers leave) is
/// reclaimed and planted on; a live or unknown lock or a lone socket is left
/// untouched and skipped.
fn plant_last(planted: &mut Planted, lock: Option<&str>) -> u32 {
    let base = default_base();
    (base..base + SCAN)
        .rev()
        .find(|&n| claim(n) && planted.plant(n, lock, true))
        .expect("no free display number to plant on")
}

/// A runner whose `/tmp` holds a dead-pid lock and socket on EVERY number of
/// this process's scan (the CI run that panicked here had 424 such pairs) must
/// still let the planting helper find a number: it reclaims a stale pair with
/// the harness's own `claim`, then plants. A number a live or unknown process
/// holds stays untouched.
#[test]
#[ignore = "needs Xvfb and the window-system libraries: scripts/xvfb-tests.sh"]
fn plant_last_reclaims_a_stale_number_when_every_number_is_taken() {
    let _one = one_at_a_time();
    let base = default_base();
    // Declared first, so dropped last: removes what it made on every path.
    let mut stale = Planted::default();
    let dead = lock_text(dead_pid());
    // Tolerant like `starts_past_stale_locks...`: a parallel test's `claim`
    // may reclaim one of these dead pairs a moment after it is planted, so a
    // number counts if this test planted it or its lock names a dead pid.
    let mut covered = 0;
    for n in base..base + SCAN {
        let already_stale = std::fs::read_to_string(lock_path(n))
            .ok()
            .and_then(|t| t.trim().parse::<i32>().ok())
            .is_some_and(|p| p > 0 && pid_is_gone(p));
        if stale.plant(n, Some(&dead), true) || already_stale {
            covered += 1;
        }
    }
    assert!(
        covered >= SCAN - 20,
        "only {covered} of {SCAN} numbers are stale: the scan is not full"
    );
    let me = lock_text(std::process::id() as i32);
    let mut live = Planted::default();
    let n = plant_last(&mut live, Some(&me));
    assert_eq!(std::fs::read_to_string(lock_path(n)).unwrap(), me);
    assert!(Path::new(&socket_path(n)).exists(), "no socket planted");
    // A lone socket needs a number with no lock: the next stale number.
    let mut lone = Planted::default();
    let m = plant_last(&mut lone, None);
    assert_ne!(m, n, "the held number was reused");
    assert!(!Path::new(&lock_path(m)).exists(), "a lock appeared");
    assert!(Path::new(&socket_path(m)).exists(), "no socket planted");
    // The number held by a live pid is still ours, untouched.
    assert_eq!(std::fs::read_to_string(lock_path(n)).unwrap(), me);
}

/// A lock naming a live process is never removed and its number is skipped:
/// here the test's own pid, with a socket beside it.
#[test]
#[ignore = "needs Xvfb and the window-system libraries: scripts/xvfb-tests.sh"]
fn a_lock_naming_a_live_process_is_kept_and_its_number_skipped() {
    let _one = one_at_a_time();
    let me = lock_text(std::process::id() as i32);
    let mut planted = Planted::default();
    let n = plant_last(&mut planted, Some(&me));
    let s = Sandbox::new("stale-live");
    let x = Xvfb::start_scan(&s.root, n, 50);
    assert_ne!(x.display, format!(":{n}"), "the harness used a held number");
    assert_eq!(std::fs::read_to_string(lock_path(n)).unwrap(), me);
    assert!(
        Path::new(&socket_path(n)).exists(),
        "its socket was removed"
    );
}

/// A lock that is empty, unparsable or names no real pid (0 and -1 would
/// signal a process group or every process), and a socket with no lock, are
/// all skipped and kept.
#[test]
#[ignore = "needs Xvfb and the window-system libraries: scripts/xvfb-tests.sh"]
fn an_unparsable_lock_or_a_lone_socket_is_kept_and_its_number_skipped() {
    let _one = one_at_a_time();
    let cases: [(&str, Option<&str>); 5] = [
        ("garbage", Some("not-a-pid\n")),
        ("empty", Some("")),
        ("zero", Some("0\n")),
        ("minus-one", Some("-1\n")),
        ("lone socket", None),
    ];
    let s = Sandbox::new("stale-unparsable");
    for (what, lock) in cases {
        let mut planted = Planted::default();
        let n = plant_last(&mut planted, lock);
        let x = Xvfb::start_scan(&s.root, n, 50);
        assert_ne!(
            x.display,
            format!(":{n}"),
            "{what}: the harness used a held number"
        );
        match lock {
            Some(text) => assert_eq!(
                std::fs::read_to_string(lock_path(n)).unwrap(),
                text,
                "{what}: lock changed"
            ),
            None => assert!(
                !Path::new(&lock_path(n)).exists(),
                "{what}: a lock appeared"
            ),
        }
        assert!(
            Path::new(&socket_path(n)).exists(),
            "{what}: socket removed"
        );
        drop(x);
    }
}

// ---- The monkey, part (b): seeded synthetic input to the real window --------
//
// The debug `mr-gui` launcher with its real UI child under Xvfb, and a seeded
// stream of X key and pointer events (XTEST through `xdotool`, which the
// flake's `xvfb` shell provides: no crate and no workflow change) sent to the
// real window. Crashes only. A run FAILS when the launcher or a child dies by
// a signal the test did not send, when the launcher exits with a code its own
// tests do not allow for the setup (0 for a clean session; 1 and UI §10.3's
// crash message for a UI child the test killed), or when anything prints a
// panic or an internal-error line.

/// The seeded generator of the event stream (splitmix64).
struct Stream(u64);

impl Stream {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    /// `n` events as the arguments of one `xdotool` run.
    fn batch(&mut self, n: usize) -> Vec<String> {
        // Tab, Shift+Tab, Return and space come up more often: they move the
        // focus and press what has it, which is most of what a user does.
        const KEYS: &[&str] = &[
            "Tab",
            "Tab",
            "Tab",
            "shift+Tab",
            "shift+Tab",
            "Return",
            "Return",
            "Return",
            "space",
            "space",
            "Escape",
            "space",
            "Left",
            "Right",
            "Up",
            "Down",
            "BackSpace",
            "Delete",
            "Home",
            "End",
            "Prior",
            "Next",
            "ctrl+a",
            "ctrl+c",
            "ctrl+v",
            "ctrl+x",
        ];
        // Valid signet values, digits at the limits, and odd text.
        let texts = [
            "mr1ppgpq30xqqzpgyy0l27ejqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmk8ftvxvvlyll7l"
                .to_owned(),
            "tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx".to_owned(),
            "0".to_owned(),
            "-1".to_owned(),
            "2147483648".to_owned(),
            "4294967296".to_owned(),
            "9223372036854775808".to_owned(),
            "18446744073709551616".to_owned(),
            "Ann".to_owned(),
            "\u{5e9}\u{5dc}\u{5d5}\u{5dd} abc".to_owned(),
            format!("e{}", "\u{301}".repeat(40)),
            "\u{1f600}\u{1f469}\u{200d}\u{1f469}".to_owned(),
        ];
        let (w, h) = (SCREEN.0, SCREEN.1);
        let mut a: Vec<String> = Vec::new();
        for _ in 0..n {
            let step: Vec<String> = match self.below(10) {
                0..=3 => vec!["key".into(), KEYS[self.below(KEYS.len())].into()],
                4 | 5 => vec![
                    "mousemove".into(),
                    self.below(w).to_string(),
                    self.below(h).to_string(),
                    "click".into(),
                    "1".into(),
                ],
                6 => vec![
                    "mousemove".into(),
                    self.below(w).to_string(),
                    self.below(h).to_string(),
                    "click".into(),
                    "3".into(),
                ],
                7 => vec![
                    "mousemove".into(),
                    self.below(w).to_string(),
                    self.below(h).to_string(),
                    "click".into(),
                    "--repeat".into(),
                    "3".into(),
                    if self.below(2) == 0 { "4" } else { "5" }.into(),
                ],
                8 => vec![
                    "type".into(),
                    "--delay".into(),
                    "3".into(),
                    "--".into(),
                    texts[self.below(texts.len())].clone(),
                ],
                _ => vec![
                    "mousemove".into(),
                    self.below(w).to_string(),
                    self.below(h).to_string(),
                    "mousedown".into(),
                    "1".into(),
                    "mousemove".into(),
                    self.below(w).to_string(),
                    self.below(h).to_string(),
                    "mouseup".into(),
                    "1".into(),
                ],
            };
            a.extend(step);
        }
        a
    }
}

/// One `xdotool` run against `x`'s display; `false` when it failed. It first
/// gives the app's window the X input focus (there is no window manager to
/// do it), as the W-38 rows do.
fn xdotool(x: &Xvfb, args: &[String]) -> bool {
    let bin = std::env::var("W38_XDOTOOL").unwrap_or_else(|_| "xdotool".into());
    let mut cmd = Command::new(bin);
    cmd.args([
        "search",
        "--onlyvisible",
        "--name",
        ".",
        "windowfocus",
        "--sync",
        "%1",
    ])
    .args(args)
    .env("DISPLAY", &x.display)
    .env_remove("WAYLAND_DISPLAY")
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null());
    cmd.status().is_ok_and(|s| s.success())
}

/// The pids whose parent is `pid` (the launcher's children).
fn children_of(pid: u32) -> Vec<u32> {
    let mut out = Vec::new();
    for e in std::fs::read_dir("/proc").unwrap().flatten() {
        let Ok(child) = e.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        let Ok(stat) = std::fs::read_to_string(e.path().join("stat")) else {
            continue;
        };
        // "pid (comm) S ppid ...": comm may hold spaces and parentheses.
        let ppid = stat
            .rsplit_once(')')
            .and_then(|(_, r)| r.split_whitespace().nth(1))
            .and_then(|p| p.parse::<u32>().ok());
        if ppid == Some(pid) {
            out.push(child);
        }
    }
    out
}

#[derive(Clone, Copy, PartialEq)]
enum Setup {
    /// A clean sandbox.
    Clean,
    /// The config folder (XDG_CONFIG_HOME) read-only.
    ReadOnlyConfig,
    /// The Node screen's port set to 1, so the node address is 127.0.0.1:1,
    /// where nothing listens.
    DeadNode,
    /// The UI child killed with SIGKILL in the middle of the walk.
    KillChild,
}

/// The seeded walk in one setup (see the section's header for the oracle).
fn real_monkey(name: &str, seed: u64, setup: Setup) {
    const WALK: Duration = Duration::from_secs(12);
    let s = Sandbox::new(name);
    if setup == Setup::ReadOnlyConfig {
        std::fs::set_permissions(
            s.watched.join("config"),
            std::fs::Permissions::from_mode(0o555),
        )
        .unwrap();
    }
    let x = Xvfb::start(&s.root);
    // The UI child closes itself (as a user would) after the walk.
    let close = WALK.as_millis() as u64 + 4_000;
    let mut child = s.launch(&x, "", &["--software-render"], close);
    let err = stderr_of(&mut child);
    let launcher = child.id();
    let fail = |what: &str| -> ! {
        let stderr = err.lock().unwrap().clone();
        panic!("monkey {name} (seed {seed}): {what}; launcher stderr: {stderr}");
    };

    // Wait for the first real frame.
    let until = Instant::now() + Duration::from_secs(30);
    while window_box(&x.screen()).is_none() {
        if Instant::now() > until {
            fail("no window was drawn");
        }
        if child.try_wait().unwrap().is_some() {
            fail("the launcher ended before a window was drawn");
        }
        std::thread::sleep(Duration::from_millis(150));
    }

    let mut stream = Stream(seed);
    if setup == Setup::DeadNode {
        // With no cookie file the window opens on the Node screen; five Tabs
        // from the start reach its Port field, which takes the typed text over
        // the old (counted in a headless run of this build). The port is then
        // 1: the node address is 127.0.0.1:1, where nothing listens. If a UI
        // change moves the field, the port stays at its default and the walk
        // still runs; this is not read back.
        let mut pre: Vec<String> = Vec::new();
        for _ in 0..5 {
            pre.extend(["key".into(), "Tab".into()]);
        }
        pre.extend(["type".into(), "--delay".into(), "30".into(), "1".into()]);
        pre.extend(["key".into(), "Tab".into()]);
        xdotool(&x, &pre);
    }

    let began = Instant::now();
    let mut killed = false;
    let mut batches = 0;
    let mut sent = 0;
    while began.elapsed() < WALK {
        if let Some(st) = child.try_wait().unwrap() {
            // The launcher may only end by itself after the walk.
            fail(&format!(
                "the launcher ended in the middle of the walk: {st:?}"
            ));
        }
        if setup == Setup::KillChild && !killed && began.elapsed() > WALK / 2 {
            let kids = children_of(launcher);
            assert!(!kids.is_empty(), "the launcher has no child to kill");
            // SAFETY: SIGKILL to a pid that is a live child of our own child.
            unsafe { libc::kill(kids[0] as libc::pid_t, libc::SIGKILL) };
            killed = true;
            break;
        }
        let args = stream.batch(12);
        sent += usize::from(xdotool(&x, &args));
        batches += 1;
        std::thread::sleep(Duration::from_millis(120));
    }
    eprintln!("monkey {name}: {batches} batches sent, {sent} accepted by xdotool");
    assert!(batches > 0, "no event batch was sent");
    // Events that cannot be sent make the walk empty: that is a failure, not
    // a pass (a missing xdotool or an X server refusing XTEST).
    assert!(
        sent > 0 || setup == Setup::KillChild,
        "no xdotool run succeeded: the walk sent no event"
    );

    if setup == Setup::KillChild {
        assert!(killed, "the child was never killed");
        // UI §10.3: the crash message, printed and shown in a real window.
        let version = env!("CARGO_PKG_VERSION");
        let printed = |t: &str| {
            [false, true]
                .into_iter()
                .map(|hint| texts::crash_message(version, None, hint))
                .find(|m| t.contains(m.as_str()))
        };
        wait_for_window(
            &x,
            |size| {
                let msg = printed(&err.lock().unwrap())?;
                Some(expected_message(&msg, size))
            },
            || err.lock().unwrap().clone(),
        );
    }

    let until = Instant::now() + Duration::from_secs(60);
    let status = loop {
        if let Some(st) = child.try_wait().unwrap() {
            break st;
        }
        if Instant::now() > until {
            let _ = child.kill();
            fail("the launcher did not exit");
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    std::thread::sleep(Duration::from_millis(200));
    let stderr = err.lock().unwrap().clone();
    // A killed child after its first frame is a crash: 101 (R12).
    let want = if setup == Setup::KillChild { 101 } else { 0 };
    if status.code() != Some(want) {
        fail(&format!(
            "the launcher ended {status:?} (a signal, or a code other than {want})"
        ));
    }
    for bad in ["panicked at", "internal error", "RUST_BACKTRACE"] {
        if stderr.to_lowercase().contains(&bad.to_lowercase()) {
            fail(&format!(
                "a panic or internal-error line ({bad:?}) was printed"
            ));
        }
    }
    if setup != Setup::KillChild {
        for headline in [texts::CRASH_HEADLINE, texts::START_FAILURE_HEADLINE] {
            if stderr.contains(headline) {
                fail("the launcher showed a crash or start-failure message");
            }
        }
    }
    assert!(s.helpers_run().is_empty(), "a helper ran: {stderr}");
}

#[test]
#[ignore = "needs Xvfb, xdotool and the window-system libraries: scripts/xvfb-tests.sh"]
fn monkey_real_window_clean_sandbox() {
    real_monkey("monkey-clean", 101, Setup::Clean);
}

#[test]
#[ignore = "needs Xvfb, xdotool and the window-system libraries: scripts/xvfb-tests.sh"]
fn monkey_real_window_read_only_config_folder() {
    real_monkey("monkey-readonly", 102, Setup::ReadOnlyConfig);
}

#[test]
#[ignore = "needs Xvfb, xdotool and the window-system libraries: scripts/xvfb-tests.sh"]
fn monkey_real_window_node_address_nothing_listens() {
    real_monkey("monkey-deadnode", 103, Setup::DeadNode);
}

#[test]
#[ignore = "needs Xvfb, xdotool and the window-system libraries: scripts/xvfb-tests.sh"]
fn monkey_real_window_ui_child_killed_mid_walk() {
    real_monkey("monkey-kill", 104, Setup::KillChild);
}
