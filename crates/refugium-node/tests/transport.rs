//! Plan lane D23, D23-2, `transport.rs`: the HTTP/1.1 JSON-RPC 1.0 client,
//! the cookie and its default paths (UI §4.2.1).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};
use std::time::Duration;

use refugium_node::cookie::{self, CookieEnv, Os};
use refugium_node::core::{Core, Failure};
use refugium_node::fake::ScriptedCore;
use refugium_node::http::{self, HttpCore};
use refugium_node::node::{DEFAULT_PORT, Network, Node, NodeValues};
use serde_json::json;

use support::fake_http::{Answer, FakeHttp};

fn connect_values(port: u16, cookie: &Path) -> NodeValues {
    NodeValues {
        port,
        cookie_file: cookie.to_path_buf(),
        connect_cookie: None,
    }
}

/// `Basic` and the base64 of `__cookie__:aaaa` / `__cookie__:bbbb`.
const AUTH_A: &str = "Basic X19jb29raWVfXzphYWFh";
const AUTH_B: &str = "Basic X19jb29raWVfXzpiYmJi";

#[test]
fn rpc_request_is_jsonrpc_1_0() {
    let s = FakeHttp::start();
    s.push(Answer::result(support::networkinfo(310_100)));
    let path = support::cookie("rpc-1-0", "__cookie__:aaaa");
    let mut c = HttpCore::new(&connect_values(s.port(), &path));
    c.read_cookie().unwrap();
    let r = c.getnetworkinfo().unwrap();
    assert!(r.get().contains("310100"));
    let req = &s.requests()[0];
    let body = req.json().unwrap();
    let mut keys: Vec<&str> = body
        .as_object()
        .unwrap()
        .keys()
        .map(|k| k.as_str())
        .collect();
    keys.sort_unstable();
    assert_eq!(keys, ["id", "method", "params"], "no `jsonrpc` member");
    assert_eq!(body["method"], "getnetworkinfo");
    assert_eq!(body["params"], json!([]));
    assert_eq!(req.authorization.as_deref(), Some(AUTH_A));
    assert_eq!(req.path, "/");
}

#[test]
fn rpc_body_read_at_http_500() {
    let s = FakeHttp::start();
    s.push(Answer::rpc_error(
        500,
        -18,
        "Requested wallet does not exist or is not loaded",
    ));
    let path = support::cookie("rpc-500", "__cookie__:aaaa");
    let mut c = HttpCore::new(&connect_values(s.port(), &path));
    c.read_cookie().unwrap();
    assert_eq!(
        c.getwalletinfo("w").unwrap_err(),
        Failure::Rpc {
            code: -18,
            message: "Requested wallet does not exist or is not loaded".into()
        }
    );
    assert_eq!(s.requests()[0].path, "/wallet/w");
}

#[test]
fn rpc_body_read_at_http_404() {
    let s = FakeHttp::start();
    s.push(Answer::rpc_error(404, -32601, "Method not found"));
    let path = support::cookie("rpc-404", "__cookie__:aaaa");
    let mut c = HttpCore::new(&connect_values(s.port(), &path));
    c.read_cookie().unwrap();
    assert_eq!(
        c.listwallets().unwrap_err(),
        Failure::Rpc {
            code: -32601,
            message: "Method not found".into()
        }
    );
}

#[test]
fn cookie_read_before_every_request() {
    // A Connect: read once at check 1; the file rewritten between two of its
    // calls, the second still carries the first cookie.
    let s = FakeHttp::start();
    s.push(Answer::result(support::networkinfo(310_100)));
    s.push(Answer::result(support::bci()));
    let path = support::cookie("cookie-connect", "__cookie__:aaaa");
    let mut c = HttpCore::new(&connect_values(s.port(), &path));
    assert_eq!(c.read_cookie().unwrap().text(), "__cookie__:aaaa");
    c.getnetworkinfo().unwrap();
    std::fs::write(&path, "__cookie__:bbbb").unwrap();
    c.getblockchaininfo().unwrap();
    let auth: Vec<_> = s.requests().into_iter().map(|r| r.authorization).collect();
    assert_eq!(auth, [Some(AUTH_A.into()), Some(AUTH_A.into())], "connect");

    // Every other job: the file at the latest Connect's path is read again
    // before every request, and the request is sent only when it holds exactly
    // the Connect's cookie.
    let first = cookie::Cookie::new("__cookie__:aaaa");
    let job_values = |p: &PathBuf, port| NodeValues {
        port,
        cookie_file: p.clone(),
        connect_cookie: Some(first.clone()),
    };
    // The file unchanged: both calls sent, each signed with it.
    let s = FakeHttp::start();
    s.push(Answer::result(json!({"walletname": "w"})));
    s.push(Answer::result(json!([])));
    let path = support::cookie("cookie-unchanged", "__cookie__:aaaa");
    let mut c = HttpCore::new(&job_values(&path, s.port()));
    c.getwalletinfo("w").unwrap();
    c.listunspent("w", vec![]).unwrap();
    assert_eq!(s.count(), 2, "unchanged: both calls sent");
    assert!(
        s.requests()
            .iter()
            .all(|r| r.authorization.as_deref() == Some(AUTH_A))
    );
    // Rewritten with another cookie before the second call (row R13).
    let s = FakeHttp::start();
    s.push(Answer::result(json!({"walletname": "w"})));
    s.push(Answer::result(json!([])));
    let path = support::cookie("cookie-rewritten", "__cookie__:aaaa");
    let mut c = HttpCore::new(&job_values(&path, s.port()));
    c.getwalletinfo("w").unwrap();
    std::fs::write(&path, "__cookie__:bbbb").unwrap();
    assert_eq!(
        c.listunspent("w", vec![]).unwrap_err(),
        Failure::CookieChanged
    );
    assert_eq!(s.count(), 1, "rewritten: the second call is not sent");
    assert!(
        s.requests()
            .iter()
            .all(|r| r.authorization.as_deref() != Some(AUTH_B))
    );
    // Removed before the second call (row R12).
    let s = FakeHttp::start();
    s.push(Answer::result(json!({"walletname": "w"})));
    s.push(Answer::result(json!([])));
    let path = support::cookie("cookie-removed", "__cookie__:aaaa");
    let mut c = HttpCore::new(&job_values(&path, s.port()));
    c.getwalletinfo("w").unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(
        c.listunspent("w", vec![]).unwrap_err(),
        Failure::CookieUnreadable
    );
    assert_eq!(s.count(), 1, "removed: the second call is not sent");
}

#[test]
fn no_read_timeout() {
    let s = FakeHttp::start();
    s.push(Answer::after(
        Duration::from_secs(12),
        Answer::result(support::networkinfo(310_100)),
    ));
    let path = support::cookie("no-read-timeout", "__cookie__:aaaa");
    let mut c = HttpCore::new(&connect_values(s.port(), &path));
    c.read_cookie().unwrap();
    let r = c.getnetworkinfo();
    assert!(
        r.unwrap().get().contains("310100"),
        "a reply after 12 s is used"
    );
    // The configured read timeout of the stream it sent on: none.
    assert_eq!(c.last_read_timeout(), Some(None));
}

#[test]
fn connect_timeout_is_10s() {
    let path = support::cookie("connect-timeout", "__cookie__:aaaa");
    let c = HttpCore::new(&connect_values(1, &path));
    assert_eq!(c.connect_timeout(), Duration::from_secs(10));
    assert_eq!(http::CONNECT_TIMEOUT, Duration::from_secs(10));
}

fn exists(p: &Path) -> bool {
    p.exists()
}

fn touch(p: &Path) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, "__cookie__:aaaa").unwrap();
}

#[test]
fn default_cookie_paths() {
    let root = support::dir("default-cookie-paths");
    // Linux and macOS: their path, whether the file exists or not.
    let home = root.join("home");
    let env = CookieEnv {
        home: Some(home.clone()),
        appdata: None,
        local_appdata: None,
    };
    let linux = home.join(".bitcoin").join("signet").join(".cookie");
    let mac = home
        .join("Library")
        .join("Application Support")
        .join("Bitcoin")
        .join("signet")
        .join(".cookie");
    assert_eq!(
        cookie::default_cookie_file(Os::Linux, &env, &exists),
        linux,
        "linux, none"
    );
    assert_eq!(
        cookie::default_cookie_file(Os::MacOs, &env, &exists),
        mac,
        "macos, none"
    );
    touch(&linux);
    touch(&mac);
    assert_eq!(
        cookie::default_cookie_file(Os::Linux, &env, &exists),
        linux,
        "linux, file"
    );
    assert_eq!(
        cookie::default_cookie_file(Os::MacOs, &env, &exists),
        mac,
        "macos, file"
    );

    // Windows: %APPDATA% first, then %LOCALAPPDATA%.
    let win = |name: &str| {
        let d = root.join(name);
        let env = CookieEnv {
            home: Some(d.join("home")),
            appdata: Some(d.join("Roaming")),
            local_appdata: Some(d.join("Local")),
        };
        let a = d
            .join("Roaming")
            .join("Bitcoin")
            .join("signet")
            .join(".cookie");
        let l = d
            .join("Local")
            .join("Bitcoin")
            .join("signet")
            .join(".cookie");
        (env, a, l)
    };
    let (env, a, _) = win("w-appdata-file");
    touch(&a);
    assert_eq!(
        cookie::default_cookie_file(Os::Windows, &env, &exists),
        a,
        "appdata file"
    );
    let (env, a, l2) = win("w-both-files");
    touch(&a);
    touch(&l2);
    assert_eq!(
        cookie::default_cookie_file(Os::Windows, &env, &exists),
        a,
        "both files"
    );
    let (env, _, l3) = win("w-local-file");
    touch(&l3);
    assert_eq!(
        cookie::default_cookie_file(Os::Windows, &env, &exists),
        l3,
        "local file"
    );
    // Neither file nor %APPDATA%\Bitcoin: the %LOCALAPPDATA% path.
    let (env, _, l4) = win("w-nothing");
    assert_eq!(
        cookie::default_cookie_file(Os::Windows, &env, &exists),
        l4,
        "windows with neither file nor %APPDATA%\\Bitcoin"
    );
    // %APPDATA%\Bitcoin exists and no file: the %APPDATA% path.
    let (env, a5, _) = win("w-appdata-dir");
    std::fs::create_dir_all(env.appdata.as_ref().unwrap().join("Bitcoin")).unwrap();
    assert_eq!(
        cookie::default_cookie_file(Os::Windows, &env, &exists),
        a5,
        "windows with %APPDATA%\\Bitcoin and no file"
    );

    // Until the field is edited, every Connect resolves the default again
    // when it starts and the field shows the path it resolved.
    let (env, a6, l6) = win("w-reresolve");
    let resolve = || cookie::default_cookie_file(Os::Windows, &env, &exists);
    let sc = ScriptedCore::new();
    let clock = support::FakeClock::new();
    let mut n = Node::new(Network::signet(), resolve());
    assert_eq!(n.cookie_field(), l6.to_str().unwrap());
    n.connect_with(&sc.factory(), &clock, &resolve).unwrap();
    assert_eq!(
        sc.made_jobs()[0].cookie_file,
        l6,
        "first Connect: %LOCALAPPDATA%"
    );
    assert_eq!(n.cookie_field(), l6.to_str().unwrap());
    // Core 26.0, which always uses %APPDATA%, starts and writes its cookie.
    touch(&a6);
    n.connect_with(&sc.factory(), &clock, &resolve).unwrap();
    assert_eq!(
        sc.made_jobs()[1].cookie_file,
        a6,
        "second Connect reads %APPDATA%'s file"
    );
    assert_eq!(n.cookie_field(), a6.to_str().unwrap());
    // Once the holder edits the field, no Connect re-resolves it.
    let mine = root.join("mine").join(".cookie");
    n.edit_cookie_file(mine.to_str().unwrap());
    std::fs::remove_file(&a6).unwrap();
    n.connect_with(&sc.factory(), &clock, &resolve).unwrap();
    assert_eq!(
        sc.made_jobs()[2].cookie_file,
        mine,
        "an edited field is kept"
    );
    assert_eq!(n.cookie_field(), mine.to_str().unwrap());
}

#[test]
fn default_port_38332() {
    assert_eq!(DEFAULT_PORT, 38332);
    let n = Node::new(Network::signet(), PathBuf::from("c"));
    assert_eq!(n.port_field(), "38332");
    let sc = ScriptedCore::new();
    let mut n = n;
    n.connect_with(&sc.factory(), &support::FakeClock::new(), &|| {
        PathBuf::from("c")
    })
    .unwrap();
    assert_eq!(sc.made_jobs()[0].port, 38332);
}
