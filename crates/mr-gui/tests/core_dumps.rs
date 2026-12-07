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
