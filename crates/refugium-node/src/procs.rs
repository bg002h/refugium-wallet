//! The running processes of the app's own user, per OS (MOH spec 5.1 R2,
//! item 19): Linux `/proc/<pid>/cmdline`, macOS `KERN_PROCARGS2`, Windows the
//! process command line through `windows-sys`. A process whose command line
//! cannot be read has `cmdline: None`; no elevation is asked on any OS.

use std::path::Path;

use crate::discover::{Host, Proc};

/// This computer: its own user's processes and its files.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemHost;

impl Host for SystemHost {
    fn processes(&self) -> Vec<Proc> {
        system_processes()
    }

    fn read_to_string(&self, path: &Path) -> Option<String> {
        // A conf is small; a larger file is not one.
        const LIMIT: u64 = 1 << 20;
        let meta = std::fs::metadata(path).ok()?;
        if !meta.is_file() || meta.len() > LIMIT {
            return None;
        }
        std::fs::read_to_string(path).ok()
    }
}

/// Split NUL-separated arguments (a trailing NUL ends the last one).
#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
fn split_nul(bytes: &[u8]) -> Vec<String> {
    let bytes = bytes.strip_suffix(&[0]).unwrap_or(bytes);
    bytes
        .split(|b| *b == 0)
        .map(|a| String::from_utf8_lossy(a).into_owned())
        .collect()
}

/// Split a Windows command line into arguments (quotes group, no escapes
/// other than the quote itself doubled in a quoted run).
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
fn split_windows(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let (mut in_quotes, mut started) = (false, false);
    for c in line.chars() {
        match c {
            '"' => {
                in_quotes = !in_quotes;
                started = true;
            }
            c if c.is_whitespace() && !in_quotes => {
                if started {
                    out.push(std::mem::take(&mut cur));
                    started = false;
                }
            }
            c => {
                cur.push(c);
                started = true;
            }
        }
    }
    if started {
        out.push(cur);
    }
    out
}

#[cfg(target_os = "linux")]
fn system_processes() -> Vec<Proc> {
    use std::os::unix::fs::MetadataExt;
    // SAFETY: geteuid has no preconditions and cannot fail.
    let me = unsafe { libc::geteuid() };
    let Ok(dir) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in dir.flatten() {
        let name = entry.file_name();
        if !name.to_string_lossy().bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.uid() != me {
            // Another user's process is never read.
            continue;
        }
        let cmdline = std::fs::read(entry.path().join("cmdline"))
            .ok()
            .filter(|b| !b.is_empty())
            .map(|b| split_nul(&b));
        out.push(Proc {
            own_user: true,
            cmdline,
        });
    }
    out
}

#[cfg(target_os = "macos")]
fn system_processes() -> Vec<Proc> {
    // SAFETY: geteuid has no preconditions and cannot fail.
    let me = unsafe { libc::geteuid() };
    // libproc.h: PROC_UID_ONLY (4) lists the processes of one effective user.
    const PROC_UID_ONLY: u32 = 4;
    // SAFETY: a null buffer asks for the size; the second call gets a buffer of that size.
    let bytes = unsafe { libc::proc_listpids(PROC_UID_ONLY, me, std::ptr::null_mut(), 0) };
    if bytes <= 0 {
        return Vec::new();
    }
    let mut pids = vec![0 as libc::pid_t; bytes as usize / std::mem::size_of::<libc::pid_t>() + 16];
    // SAFETY: the buffer holds `pids.len()` pids and its byte size is passed.
    let got = unsafe {
        libc::proc_listpids(
            PROC_UID_ONLY,
            me,
            pids.as_mut_ptr().cast(),
            (pids.len() * std::mem::size_of::<libc::pid_t>()) as libc::c_int,
        )
    };
    if got <= 0 {
        return Vec::new();
    }
    pids.truncate(got as usize / std::mem::size_of::<libc::pid_t>());
    pids.into_iter()
        .filter(|p| *p > 0)
        .map(|pid| Proc {
            own_user: true,
            cmdline: macos_args(pid),
        })
        .collect()
}

/// `KERN_PROCARGS2`: argc (an `int`), the executable path and its NUL padding,
/// then argc NUL-terminated arguments.
#[cfg(target_os = "macos")]
fn macos_args(pid: libc::pid_t) -> Option<Vec<String>> {
    let mut mib = [libc::CTL_KERN, libc::KERN_PROCARGS2, pid];
    let mut size: libc::size_t = 0;
    // SAFETY: a null buffer asks for the size.
    let r = unsafe {
        libc::sysctl(
            mib.as_mut_ptr(),
            3,
            std::ptr::null_mut(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    if r != 0 || size < 4 {
        return None;
    }
    let mut buf = vec![0u8; size];
    // SAFETY: the buffer holds `size` bytes.
    let r = unsafe {
        libc::sysctl(
            mib.as_mut_ptr(),
            3,
            buf.as_mut_ptr().cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    if r != 0 || size < 4 {
        return None;
    }
    buf.truncate(size);
    let argc = i32::from_ne_bytes([buf[0], buf[1], buf[2], buf[3]]);
    if argc <= 0 {
        return None;
    }
    let rest = &buf[4..];
    // Skip the executable path, then the NULs after it.
    let after_path = rest.iter().position(|b| *b == 0)?;
    let rest = &rest[after_path..];
    let start = rest.iter().position(|b| *b != 0)?;
    let args: Vec<String> = rest[start..]
        .split(|b| *b == 0)
        .take(argc as usize)
        .map(|a| String::from_utf8_lossy(a).into_owned())
        .collect();
    (args.len() == argc as usize).then_some(args)
}

#[cfg(windows)]
fn system_processes() -> Vec<Proc> {
    use windows_sys::Wdk::System::Threading::NtQueryInformationProcess;
    use windows_sys::Win32::Foundation::{
        CloseHandle, HANDLE, INVALID_HANDLE_VALUE, UNICODE_STRING,
    };
    use windows_sys::Win32::Security::{
        EqualSid, GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser,
    };
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_INFORMATION,
    };

    /// The user SID of a process handle, as the bytes of its TOKEN_USER.
    fn user_of(process: HANDLE) -> Option<Vec<u64>> {
        let mut token: HANDLE = std::ptr::null_mut();
        // SAFETY: `token` receives a handle that is closed below.
        if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 {
            return None;
        }
        let mut len = 0u32;
        // SAFETY: a null buffer asks for the size.
        unsafe { GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut len) };
        // u64 words keep the buffer aligned for the structs read from it.
        let mut buf = vec![0u64; (len as usize).div_ceil(8)];
        // SAFETY: the buffer holds at least `len` bytes.
        let ok = len > 0
            && unsafe {
                GetTokenInformation(token, TokenUser, buf.as_mut_ptr().cast(), len, &mut len)
            } != 0;
        // SAFETY: `token` came from OpenProcessToken.
        unsafe { CloseHandle(token) };
        ok.then_some(buf)
    }

    fn same_user(a: &[u64], b: &[u64]) -> bool {
        // SAFETY: both buffers were filled by GetTokenInformation(TokenUser).
        unsafe {
            let (a, b) = (
                &*a.as_ptr().cast::<TOKEN_USER>(),
                &*b.as_ptr().cast::<TOKEN_USER>(),
            );
            EqualSid(a.User.Sid, b.User.Sid) != 0
        }
    }

    // SAFETY: the current process pseudo-handle needs no closing.
    let Some(mine) = user_of(unsafe { GetCurrentProcess() }) else {
        return Vec::new();
    };
    // SAFETY: the snapshot handle is closed below.
    let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snap == INVALID_HANDLE_VALUE {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..PROCESSENTRY32W::default()
    };
    // SAFETY: `entry` has its size set.
    let mut more = unsafe { Process32FirstW(snap, &mut entry) } != 0;
    while more {
        let pid = entry.th32ProcessID;
        // SAFETY: the process handle is closed below.
        let process = unsafe { OpenProcess(PROCESS_QUERY_INFORMATION, 0, pid) };
        if !process.is_null() {
            if user_of(process).is_some_and(|u| same_user(&u, &mine)) {
                // ProcessCommandLineInformation (60): a UNICODE_STRING and its text.
                let mut buf = vec![0u64; 8 * 1024];
                let mut ret = 0u32;
                // SAFETY: the buffer holds `buf.len()` bytes.
                let status = unsafe {
                    NtQueryInformationProcess(
                        process,
                        60,
                        buf.as_mut_ptr().cast(),
                        (buf.len() * 8) as u32,
                        &mut ret,
                    )
                };
                let cmdline = (status >= 0)
                    .then(|| {
                        // SAFETY: on success the buffer starts with a UNICODE_STRING whose
                        // Buffer points inside the same buffer, `Length` bytes long.
                        let us = unsafe { &*buf.as_ptr().cast::<UNICODE_STRING>() };
                        let units = usize::from(us.Length) / 2;
                        if units == 0 || us.Buffer.is_null() {
                            return Vec::new();
                        }
                        let wide = unsafe { std::slice::from_raw_parts(us.Buffer, units) };
                        split_windows(&String::from_utf16_lossy(wide))
                    })
                    .filter(|a| !a.is_empty());
                out.push(Proc {
                    own_user: true,
                    cmdline,
                });
            }
            // SAFETY: `process` came from OpenProcess.
            unsafe { CloseHandle(process) };
        }
        // SAFETY: `entry` keeps its size.
        more = unsafe { Process32NextW(snap, &mut entry) } != 0;
    }
    // SAFETY: `snap` came from CreateToolhelp32Snapshot.
    unsafe { CloseHandle(snap) };
    out
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn system_processes() -> Vec<Proc> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_reads_its_own_process() {
        let me = std::env::current_exe().unwrap();
        let name = me.file_name().unwrap().to_string_lossy().into_owned();
        let all = SystemHost.processes();
        assert!(all.iter().all(|p| p.own_user));
        assert!(
            all.iter()
                .filter_map(|p| p.cmdline.as_ref())
                .any(|c| c[0].ends_with(&name)),
            "{name}"
        );
    }

    /// The `all(own_user)` check above cannot fail (the reader sets it); this one counts
    /// the /proc entries of other users, which must not come back.
    #[cfg(target_os = "linux")]
    #[test]
    fn linux_skips_other_users_processes() {
        use std::os::unix::fs::MetadataExt;
        // SAFETY: geteuid has no preconditions and cannot fail.
        let me = unsafe { libc::geteuid() };
        let (mut mine, mut other) = (0usize, 0usize);
        for e in std::fs::read_dir("/proc").unwrap().flatten() {
            if !e
                .file_name()
                .to_string_lossy()
                .bytes()
                .all(|b| b.is_ascii_digit())
            {
                continue;
            }
            match e.metadata() {
                Ok(m) if m.uid() == me => mine += 1,
                Ok(_) => other += 1,
                Err(_) => {}
            }
        }
        if other < 10 {
            return; // a sandbox with no other users' processes cannot show the fault
        }
        // Processes start and end during the count; the margin is far below `other`.
        assert!(SystemHost.processes().len() <= mine + other / 2);
    }

    #[test]
    fn nul_and_windows_splitting() {
        assert_eq!(split_nul(b"bitcoind\0-signet\0"), ["bitcoind", "-signet"]);
        assert_eq!(
            split_windows(
                r#""C:\Program Files\Bitcoin\bitcoin-qt.exe" -signet -datadir="D:\my data""#
            ),
            [
                r"C:\Program Files\Bitcoin\bitcoin-qt.exe",
                "-signet",
                r"-datadir=D:\my data"
            ]
        );
    }
}
