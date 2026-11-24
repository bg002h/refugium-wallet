//! W-I8 (walk I): the message-only child asks to be stopped when its launcher dies.
#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[test]
fn walk_i8_message_child_dies_with_its_launcher() {
    mr_gui::message_child::die_with_parent();
    let mut sig: libc::c_int = 0;
    // SAFETY: PR_GET_PDEATHSIG writes one int through the pointer given.
    let rc = unsafe { libc::prctl(libc::PR_GET_PDEATHSIG, &mut sig as *mut libc::c_int) };
    assert_eq!(rc, 0);
    assert_eq!(sig, libc::SIGTERM);
}
