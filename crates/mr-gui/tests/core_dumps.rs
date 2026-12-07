//! k-core-dumps (UI §10.1; architect-secmn-stops-rw-1206 E7): the UI child turns core dumps
//! off, soft and hard limit, before it opens a window.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[cfg(target_os = "linux")]
#[test]
fn k_core_dumps_limit_is_zero() {
    mr_gui::child::dumps_off().unwrap();
    let mut lim = libc::rlimit {
        rlim_cur: 1,
        rlim_max: 1,
    };
    // SAFETY: getrlimit writes `lim`, which lives for the call.
    assert_eq!(unsafe { libc::getrlimit(libc::RLIMIT_CORE, &mut lim) }, 0);
    assert_eq!((lim.rlim_cur, lim.rlim_max), (0, 0));
}

/// The `Max core file size` row of `/proc/<pid>/limits`: (soft, hard) as printed.
#[cfg(target_os = "linux")]
fn core_limits_of(pid: u32) -> Option<(String, String)> {
    let text = std::fs::read_to_string(format!("/proc/{pid}/limits")).ok()?;
    let row = text.lines().find(|l| l.starts_with("Max core file size"))?;
    let mut f = row["Max core file size".len()..].split_whitespace();
    Some((f.next()?.to_string(), f.next()?.to_string()))
}

/// k-core-dumps, the child's own call: the real UI child (the launcher's own argument, held
/// in the provoked `ui-hang` path so it never opens a window) has soft and hard core limit 0
/// by the time any provoked path runs. The child starts with a non-zero core limit (set
/// here, so a host whose limit is already 0 cannot make the row pass), and the row fails if
/// `run_ui_child` does not call `dumps_off`.
#[cfg(target_os = "linux")]
#[test]
fn k_core_dumps_ui_child_turns_them_off() {
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    let mut c = Command::new(env!("CARGO_BIN_EXE_mr-gui"));
    c.args([mr_gui::args::UI_CHILD, "software"])
        .env("REFUGIUM_TEST_HOOK", "ui-hang")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // SAFETY: getrlimit and setrlimit between fork and exec; both async-signal-safe.
    unsafe {
        c.pre_exec(|| {
            let mut lim = libc::rlimit {
                rlim_cur: 0,
                rlim_max: 0,
            };
            if libc::getrlimit(libc::RLIMIT_CORE, &mut lim) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            let seed = lim.rlim_max.min(1 << 20);
            if seed == 0 {
                return Err(std::io::Error::other("host hard core limit is 0"));
            }
            lim.rlim_cur = seed;
            lim.rlim_max = seed;
            if libc::setrlimit(libc::RLIMIT_CORE, &lim) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = c
        .spawn()
        .expect("spawn the UI child (host hard core limit must be above 0)");
    let pid = child.id();
    let start = Instant::now();
    let mut seen = core_limits_of(pid);
    while seen != Some(("0".to_string(), "0".to_string()))
        && start.elapsed() < Duration::from_secs(10)
    {
        std::thread::sleep(Duration::from_millis(20));
        seen = core_limits_of(pid);
    }
    child.kill().expect("stop the UI child");
    child.wait().expect("reap the UI child");
    assert_eq!(
        seen,
        Some(("0".to_string(), "0".to_string())),
        "the UI child left its core limit as it was"
    );
}
