//! rw#238 s2 I-1: the system default cookie follows the session's bound chain. Its own test
//! binary, because the session network is a process-wide `OnceLock`.
use refugium_node::node::Network;

#[test]
fn session_default_cookie_follows_the_bound_chain() {
    assert!(Network::testnet4().bind_session());
    let p = refugium_node::cookie::system_default_cookie_file_remembered(&[]);
    assert!(p.to_string_lossy().contains("testnet4"), "{p:?}");
    assert!(!p.to_string_lossy().contains("signet"), "{p:?}");
}
