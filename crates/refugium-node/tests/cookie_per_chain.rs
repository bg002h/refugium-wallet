//! rw#238 s2 I-1: the Core cookie path follows the chain, not a fixed signet directory.
#![allow(clippy::unwrap_used)]
use std::path::{Path, PathBuf};

use refugium_node::cookie::{self, CookieEnv, Os};

#[test]
fn per_chain_cookie_paths() {
    let env = CookieEnv {
        home: Some(PathBuf::from("/h")),
        appdata: Some(PathBuf::from("/a")),
        local_appdata: Some(PathBuf::from("/l")),
    };
    let none = |_: &Path| false;
    let l = PathBuf::from("/l/Bitcoin/testnet4/.cookie");
    let only_l = |p: &Path| p == l;
    for (os, want, ex) in [
        (
            Os::Linux,
            "/h/.bitcoin/testnet4/.cookie",
            &none as &dyn Fn(&Path) -> bool,
        ),
        (
            Os::MacOs,
            "/h/Library/Application Support/Bitcoin/testnet4/.cookie",
            &none,
        ),
        (Os::Windows, "/l/Bitcoin/testnet4/.cookie", &only_l),
    ] {
        assert_eq!(
            cookie::remembered_for_chain(&[], os, &env, ex, "testnet4"),
            PathBuf::from(want),
            "{os:?}"
        );
    }
    // A signet cookie that exists is not a testnet4 cookie.
    let sig = |p: &Path| p == Path::new("/h/.bitcoin/signet/.cookie");
    assert_eq!(
        cookie::remembered_for_chain(&[], Os::Linux, &env, &sig, "testnet4"),
        PathBuf::from("/h/.bitcoin/testnet4/.cookie")
    );
}
