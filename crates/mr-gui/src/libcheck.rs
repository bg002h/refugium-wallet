//! Addendum G-4 step 1: before any window, check the runtime libraries the UI
//! will `dlopen` (addendum G-8). The X11 set or the Wayland set, by session; a
//! `dlopen` of each soname, where any failure counts as missing. A missing GL
//! library alone only skips the femtovg child.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use crate::test_hooks;

/// Which window system the session uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    /// `WAYLAND_DISPLAY` is set (winit prefers Wayland then).
    Wayland,
    /// `DISPLAY` is set.
    X11,
    /// Neither: no window can open.
    None,
    /// Not Linux: the window system is part of the OS.
    Native,
}

/// Addendum G-8: the X11 set. Every one is fatal if missing.
pub const X11_SET: &[&str] = &[
    "libX11.so.6",
    "libX11-xcb.so.1",
    "libXcursor.so.1",
    "libXi.so.6",
    "libxkbcommon.so.0",
    "libxkbcommon-x11.so.0",
    "libxcb-xkb.so.1",
];

/// The Wayland set. Addendum G-8 lists libwayland-client, libwayland-egl and
/// libxkbcommon; this differs on two points, proposed to the addendum's owner
/// (R1-M9): winit's cursor theme loads libwayland-cursor through wayland-sys,
/// which `expect`s it (wayland-sys 0.31.11 `src/cursor.rs`), so its absence is
/// a start failure and it belongs here; and libwayland-egl is needed only by
/// GL (wayland-sys `src/egl.rs`), so it is in [`WAYLAND_GL`] instead, and its
/// absence skips femtovg, as "a missing GL library alone does not end the
/// start" requires.
pub const WAYLAND_SET: &[&str] = &[
    "libwayland-client.so.0",
    "libwayland-cursor.so.0",
    "libxkbcommon.so.0",
];

/// Addendum G-8: GL, either one.
pub const GL_ANY: &[&str] = &["libEGL.so.1", "libGL.so.1"];

/// GL on Wayland: EGL and the Wayland EGL platform library, both.
pub const WAYLAND_GL: &[&str] = &["libEGL.so.1", "libwayland-egl.so.1"];

/// What the check found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibCheck {
    /// The session.
    pub session: Session,
    /// Missing sonames of the session's window-system set.
    pub missing: Vec<&'static str>,
    /// Whether a GL library loads.
    pub gl: bool,
}

impl LibCheck {
    /// Whether a window can open at all.
    pub fn window_system_ok(&self) -> bool {
        self.session != Session::None && self.missing.is_empty()
    }
}

/// Run the check.
pub fn check() -> LibCheck {
    let mut c = if cfg!(target_os = "linux") {
        linux_check()
    } else {
        native()
    };
    if test_hooks::on(test_hooks::ASSUME_WINDOW_SYSTEM) {
        c = LibCheck {
            session: Session::X11,
            missing: Vec::new(),
            gl: true,
        };
    }
    if test_hooks::on(test_hooks::ASSUME_NO_GL) {
        c.gl = false;
    }
    if let Some(soname) = test_hooks::missing_soname() {
        if c.session == Session::None {
            c.session = Session::X11;
        }
        if let Some(s) = X11_SET.iter().chain(WAYLAND_SET).find(|s| **s == soname)
            && !c.missing.contains(s)
        {
            c.missing.push(s);
        }
    }
    c
}

fn native() -> LibCheck {
    LibCheck {
        session: Session::Native,
        missing: Vec::new(),
        gl: true,
    }
}

fn linux_check() -> LibCheck {
    let set_var = |k: &str| std::env::var_os(k).is_some_and(|v| !v.is_empty());
    let (session, set) = if set_var("WAYLAND_DISPLAY") {
        (Session::Wayland, WAYLAND_SET)
    } else if set_var("DISPLAY") {
        (Session::X11, X11_SET)
    } else {
        (Session::None, &[][..])
    };
    let missing = set.iter().copied().filter(|s| !loadable(s)).collect();
    let gl = if session == Session::Wayland {
        WAYLAND_GL.iter().all(|s| loadable(s))
    } else {
        GL_ANY.iter().any(|s| loadable(s))
    };
    LibCheck {
        session,
        missing,
        gl,
    }
}

/// `dlopen` the soname; any failure is "missing" (addendum G-4, R10-M3).
#[cfg(target_os = "linux")]
pub fn loadable(soname: &str) -> bool {
    let Ok(name) = std::ffi::CString::new(soname) else {
        return false;
    };
    // SAFETY: `name` is a valid C string. Opening runs the library's
    // initialisers, which is what the UI child would do anyway; the handle is
    // closed at once.
    unsafe {
        let h = libc::dlopen(name.as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL);
        if h.is_null() {
            return false;
        }
        libc::dlclose(h);
    }
    true
}

/// Not Linux: nothing is `dlopen`ed by soname.
#[cfg(not(target_os = "linux"))]
pub fn loadable(_soname: &str) -> bool {
    true
}

/// `mr-gui --check-libs`: the result, for a terminal (addendum G-4).
pub fn report(c: &LibCheck) -> String {
    let mut out = format!("Session: {:?}\n", c.session);
    let set: &[&str] = match c.session {
        Session::Wayland => WAYLAND_SET,
        Session::X11 => X11_SET,
        Session::None => {
            out.push_str("No DISPLAY or WAYLAND_DISPLAY: no window can open.\n");
            &[]
        }
        Session::Native => &[],
    };
    let gl_set = if c.session == Session::Wayland {
        WAYLAND_GL
    } else {
        GL_ANY
    };
    for s in set.iter().chain(gl_set) {
        let ok = !c.missing.contains(s) && loadable(s);
        let pkgs = refugium_view::texts::packages_for(s)
            .map(|(d, f)| format!(" ({d} / {f})"))
            .unwrap_or_default();
        out.push_str(&format!(
            "{} {s}{pkgs}\n",
            if ok { "ok     " } else { "MISSING" }
        ));
    }
    out.push_str(if c.gl {
        "GL: available\n"
    } else {
        "GL: missing (software rendering)\n"
    });
    out
}
