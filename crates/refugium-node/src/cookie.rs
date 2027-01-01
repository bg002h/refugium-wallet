//! Bitcoin Core's cookie and the Cookie file field's default (UI §4.2.1
//! "Cookie file").

use std::fmt;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::core::Failure;

/// The cookie Core wrote: the first line of its cookie file
/// (`__cookie__:<hex>`). Its `Debug` shows no part of it.
#[derive(Clone, PartialEq, Eq)]
pub struct Cookie(String);

impl Cookie {
    /// A cookie of this text.
    pub fn new(text: &str) -> Self {
        Cookie(text.to_owned())
    }

    /// Its text, `user:password`.
    pub fn text(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Cookie {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Cookie(…)")
    }
}

/// Read the first line of a regular cookie file no larger than 4 KiB.
pub fn read(path: &Path) -> io::Result<Cookie> {
    // Avoid opening devices and waking FIFO writers. Still check the open
    // handle below in case the path changes between metadata and open.
    #[cfg(unix)]
    {
        let kind = std::fs::metadata(path)?.file_type();
        if !kind.is_file() && !kind.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected a regular cookie file",
            ));
        }
    }
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // A FIFO would otherwise wait for a writer before we can inspect its type.
        options.custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY);
    }
    let file = options.open(path)?;
    let meta = file.metadata()?;
    // Keep the system's folder error for U1a.
    #[cfg(unix)]
    if meta.is_dir() {
        return Err(io::Error::from_raw_os_error(libc::EISDIR));
    }
    if !meta.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a regular cookie file",
        ));
    }
    if meta.len() > LIMIT {
        return Err(too_large());
    }
    read_bounded(file)
}

const LIMIT: u64 = 4096;

fn too_large() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "cookie file exceeds 4096 bytes")
}

fn read_bounded(file: impl Read) -> io::Result<Cookie> {
    // Bound the read itself even if the file grows after the metadata check.
    let mut text = String::new();
    let mut bounded = file.take(LIMIT + 1);
    let read = bounded.read_to_string(&mut text);
    // A partial final character can make the UTF-8 conversion fail after the
    // reader has already consumed the extra byte.
    if bounded.limit() == 0 {
        return Err(too_large());
    }
    read?;
    let line = text.lines().next().unwrap_or_default();
    Ok(Cookie::new(line))
}

#[test]
fn cookie_size_precedes_utf8_at_the_read_boundary() {
    let mut bytes = vec![b'x'; 4096];
    assert!(read_bounded(bytes.as_slice()).is_ok());
    bytes.extend("é".as_bytes());
    let error = read_bounded(bytes.as_slice()).expect_err("too large");
    assert_eq!(error.to_string(), "cookie file exceeds 4096 bytes");
}

/// Which of reason U1a's endings a read error gets (UI §4.2.1, U1a).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadKind {
    /// The path is a folder, whatever the error.
    Folder,
    /// A permission refusal (error kind `PermissionDenied`).
    PermissionDenied,
    /// Any other error.
    Other,
}

/// Why a cookie file that exists cannot be read (reason U1a).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CookieReadError {
    /// Which ending the text gets.
    pub kind: ReadKind,
    /// The error's text (the `std::io::Error`'s `Display`): the system's, or
    /// one of [`read`]'s own two texts.
    pub text: String,
}

/// The failure a cookie read error gives: `NotFound` is
/// [`Failure::CookieMissing`] (U1); any other error is
/// [`Failure::CookieUnreadable`] (U1a), of kind `Folder` when `is_dir`, else
/// `PermissionDenied` for a permission refusal, else `Other`.
pub fn read_failure(_path: &Path, err: &std::io::Error, is_dir: bool) -> Failure {
    if err.kind() == std::io::ErrorKind::NotFound {
        return Failure::CookieMissing;
    }
    let kind = if is_dir {
        ReadKind::Folder
    } else if err.kind() == std::io::ErrorKind::PermissionDenied {
        ReadKind::PermissionDenied
    } else {
        ReadKind::Other
    };
    Failure::CookieUnreadable(CookieReadError {
        kind,
        text: err.to_string(),
    })
}

/// [`read`], its error given by [`read_failure`].
pub fn read_or_failure(path: &Path) -> Result<Cookie, Failure> {
    read(path).map_err(|e| read_failure(path, &e, path.is_dir()))
}

/// The OS whose default paths apply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    /// Linux (and every OS that is not macOS or Windows).
    Linux,
    /// macOS.
    MacOs,
    /// Windows.
    Windows,
}

impl Os {
    /// The OS this build runs on.
    pub fn this() -> Os {
        if cfg!(target_os = "windows") {
            Os::Windows
        } else if cfg!(target_os = "macos") {
            Os::MacOs
        } else {
            Os::Linux
        }
    }
}

/// The environment's directories the default is built from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CookieEnv {
    /// `HOME` (Linux, macOS).
    pub home: Option<PathBuf>,
    /// `%APPDATA%` (Windows).
    pub appdata: Option<PathBuf>,
    /// `%LOCALAPPDATA%` (Windows).
    pub local_appdata: Option<PathBuf>,
}

impl CookieEnv {
    /// This process's environment.
    pub fn this() -> CookieEnv {
        let var = |n: &str| {
            std::env::var_os(n)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        };
        CookieEnv {
            home: var("HOME"),
            appdata: var("APPDATA"),
            local_appdata: var("LOCALAPPDATA"),
        }
    }
}

/// The cookie of `chain` in the data folder `datadir`: Core keeps the main network's files in the
/// data folder itself, and every other chain's in a folder of the chain's name.
fn chain_cookie(datadir: &Path, chain: &str) -> PathBuf {
    if chain == "main" {
        datadir.join(".cookie")
    } else {
        datadir.join(chain).join(".cookie")
    }
}

/// The Cookie file field's default: the first that exists of this OS's paths
/// (Linux `~/.bitcoin/signet/.cookie`; macOS `~/Library/Application
/// Support/Bitcoin/signet/.cookie`; Windows `%APPDATA%\Bitcoin\signet\.cookie`,
/// then `%LOCALAPPDATA%\Bitcoin\signet\.cookie`). When none exists, this OS's
/// first path, except on Windows, where it is the `%APPDATA%` path when the
/// directory `%APPDATA%\Bitcoin` exists and otherwise the `%LOCALAPPDATA%`
/// path. `exists` says whether a file or directory exists.
pub fn default_cookie_file(os: Os, env: &CookieEnv, exists: &dyn Fn(&Path) -> bool) -> PathBuf {
    default_for_chain(os, env, exists, "signet")
}

fn default_for_chain(
    os: Os,
    env: &CookieEnv,
    exists: &dyn Fn(&Path) -> bool,
    chain: &str,
) -> PathBuf {
    let home = env.home.clone().unwrap_or_default();
    match os {
        Os::Linux => chain_cookie(&home.join(".bitcoin"), chain),
        Os::MacOs => chain_cookie(
            &home
                .join("Library")
                .join("Application Support")
                .join("Bitcoin"),
            chain,
        ),
        Os::Windows => {
            let appdata = env.appdata.clone().unwrap_or_default();
            let local = env.local_appdata.clone().unwrap_or_default();
            let (a, l) = (
                chain_cookie(&appdata.join("Bitcoin"), chain),
                chain_cookie(&local.join("Bitcoin"), chain),
            );
            if exists(&a) {
                a
            } else if exists(&l) {
                l
            } else if exists(&appdata.join("Bitcoin")) {
                a
            } else {
                l
            }
        }
    }
}

/// This OS's cookie paths, in the order the default tries them.
pub(crate) fn system_paths(os: Os, env: &CookieEnv, chain: &str) -> Vec<PathBuf> {
    let home = env.home.clone().unwrap_or_default();
    match os {
        Os::Linux => vec![chain_cookie(&home.join(".bitcoin"), chain)],
        Os::MacOs => vec![chain_cookie(
            &home
                .join("Library")
                .join("Application Support")
                .join("Bitcoin"),
            chain,
        )],
        Os::Windows => vec![
            chain_cookie(
                &env.appdata.clone().unwrap_or_default().join("Bitcoin"),
                chain,
            ),
            chain_cookie(
                &env.local_appdata
                    .clone()
                    .unwrap_or_default()
                    .join("Bitcoin"),
                chain,
            ),
        ],
    }
}

/// The Cookie file field's default with remembered cookie files (UI §4.2.1
/// Cookie file row, D24-E17): the first of `remembered` (most recent first)
/// that exists; else the first of this OS's paths that exists; else
/// `remembered[0]` when one is remembered; else [`default_cookie_file`].
pub fn default_cookie_file_remembered(
    remembered: &[PathBuf],
    os: Os,
    env: &CookieEnv,
    exists: &dyn Fn(&Path) -> bool,
) -> PathBuf {
    remembered_for_chain(remembered, os, env, exists, "signet")
}

/// Resolve remembered and platform-default cookies for a specific Core chain.
pub fn remembered_for_chain(
    remembered: &[PathBuf],
    os: Os,
    env: &CookieEnv,
    exists: &dyn Fn(&Path) -> bool,
    chain: &str,
) -> PathBuf {
    if let Some(p) = remembered.iter().find(|p| exists(p)) {
        return p.clone();
    }
    if let Some(p) = system_paths(os, env, chain).into_iter().find(|p| exists(p)) {
        return p;
    }
    if let Some(p) = remembered.first() {
        return p.clone();
    }
    default_for_chain(os, env, exists, chain)
}

/// [`default_cookie_file_remembered`] for this OS and environment.
pub fn system_default_cookie_file_remembered(remembered: &[PathBuf]) -> PathBuf {
    remembered_for_chain(
        remembered,
        Os::this(),
        &CookieEnv::this(),
        &|p| p.exists(),
        crate::node::Network::session().chain(),
    )
}
