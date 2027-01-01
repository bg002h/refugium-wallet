//! Plan lane D23, D23-2, `transport.rs`: the HTTP/1.1 JSON-RPC 1.0 client,
//! the cookie and its default paths (UI §4.2.1).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};
use std::time::Duration;

use refugium_node::cookie::{self, CookieEnv, CookieReadError, Os, ReadKind};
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
        c.getblockchaininfo().unwrap_err(),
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
        Failure::CookieMissing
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

// FOLLOWUPS `gui-d23-2-whole-diff-deferred-minors` M-1: the reply body is
// capped at `http::MAX_BODY`. A body over the cap is a body that is not a
// JSON-RPC reply (`Failure::Http` with the reply's status); one at the cap
// is read as before.

/// A server that answers one request with these bytes, head included, as
/// given, then closes.
fn wire_server(wire: Vec<u8>) -> u16 {
    use std::io::{BufRead, BufReader, Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut r = BufReader::new(stream.try_clone().unwrap());
        let mut length = 0usize;
        loop {
            let mut h = String::new();
            if r.read_line(&mut h).unwrap_or(0) == 0 {
                return;
            }
            let h = h.trim_end();
            if h.is_empty() {
                break;
            }
            if let Some((name, value)) = h.split_once(':')
                && name.eq_ignore_ascii_case("content-length")
            {
                length = value.trim().parse().unwrap();
            }
        }
        let mut body = vec![0; length];
        let _ = r.read_exact(&mut body);
        let mut stream = stream;
        // The client may refuse and close before it reads everything.
        let _ = stream.write_all(&wire);
        let _ = stream.flush();
    });
    port
}

/// One `getnetworkinfo` call answered by `wire`.
fn call_wire(name: &str, wire: Vec<u8>) -> Result<String, Failure> {
    let port = wire_server(wire);
    let path = support::cookie(name, "__cookie__:aaaa");
    let mut c = HttpCore::new(&connect_values(port, &path));
    c.read_cookie().unwrap();
    c.getnetworkinfo().map(|r| r.get().to_owned())
}

/// A JSON-RPC reply padded with trailing spaces (still JSON) to `len` bytes.
fn padded_reply(len: usize) -> Vec<u8> {
    let mut b = br#"{"result":7,"error":null,"id":1}"#.to_vec();
    assert!(len >= b.len());
    b.resize(len, b' ');
    b
}

fn with_length(status: u16, length: &str, body: &[u8]) -> Vec<u8> {
    let mut w = format!("HTTP/1.1 {status} X\r\nContent-Length: {length}\r\n\r\n").into_bytes();
    w.extend_from_slice(body);
    w
}

fn to_close(body: &[u8]) -> Vec<u8> {
    let mut w = b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n".to_vec();
    w.extend_from_slice(body);
    w
}

fn chunked(status: u16, chunks: &[&[u8]]) -> Vec<u8> {
    let mut w = format!("HTTP/1.1 {status} X\r\nTransfer-Encoding: chunked\r\n\r\n").into_bytes();
    for c in chunks {
        w.extend_from_slice(format!("{:x}\r\n", c.len()).as_bytes());
        w.extend_from_slice(c);
        w.extend_from_slice(b"\r\n");
    }
    w.extend_from_slice(b"0\r\n\r\n");
    w
}

/// `MAX_BODY + extra` bytes as chunks: the reply, then spaces.
fn chunked_to(status: u16, extra: usize) -> Vec<u8> {
    let head = br#"{"result":7,"error":null,"id":1}"#;
    let rest = vec![b' '; http::MAX_BODY / 2 - head.len()];
    let tail = vec![b' '; http::MAX_BODY / 2 + extra];
    chunked(status, &[head, &rest, &tail])
}

#[test]
fn reply_body_cap_is_64_mib() {
    assert_eq!(http::MAX_BODY, 64 * 1024 * 1024);
}

#[test]
fn reply_content_length_over_cap_refused() {
    let over = http::MAX_BODY + 1;
    for status in [200, 503] {
        let wire = with_length(status, &over.to_string(), &padded_reply(over));
        assert_eq!(
            call_wire("cap-cl-over", wire),
            Err(Failure::Http { status }),
            "Content-Length {over} at HTTP {status}"
        );
    }
}

#[test]
fn reply_content_length_huge_refused() {
    // u64::MAX, and a length past u64: refused before anything is read.
    for length in ["18446744073709551615", "99999999999999999999999"] {
        let wire = with_length(200, length, &padded_reply(64));
        assert_eq!(
            call_wire("cap-cl-huge", wire),
            Err(Failure::Http { status: 200 }),
            "Content-Length {length}"
        );
    }
}

#[test]
fn reply_chunked_total_over_cap_refused() {
    for status in [200, 503] {
        assert_eq!(
            call_wire("cap-chunked-over", chunked_to(status, 1)),
            Err(Failure::Http { status }),
            "chunked total MAX_BODY + 1 at HTTP {status}"
        );
    }
}

#[test]
fn reply_chunk_size_near_usize_max_refused() {
    for size in [
        "ffffffffffffffff",
        "fffffffffffffffe",
        "fffffffffffffffd",
        "ffffffffffffffffff",
    ] {
        let wire = format!("HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n{size}\r\nab")
            .into_bytes();
        assert_eq!(
            call_wire("cap-chunk-max", wire),
            Err(Failure::Http { status: 200 }),
            "chunk size {size}"
        );
    }
}

#[test]
fn reply_body_without_length_over_cap_refused() {
    assert_eq!(
        call_wire(
            "cap-close-over",
            to_close(&padded_reply(http::MAX_BODY + 1))
        ),
        Err(Failure::Http { status: 200 })
    );
}

#[test]
fn reply_at_cap_accepted() {
    let n = http::MAX_BODY;
    let by_length = with_length(200, &n.to_string(), &padded_reply(n));
    assert_eq!(call_wire("cap-at-cl", by_length), Ok("7".to_owned()));
    assert_eq!(
        call_wire("cap-at-chunked", chunked_to(200, 0)),
        Ok("7".to_owned())
    );
    assert_eq!(
        call_wire("cap-at-close", to_close(&padded_reply(n))),
        Ok("7".to_owned())
    );
}

#[test]
fn reply_small_bodies_unchanged() {
    let reply = padded_reply(40);
    assert_eq!(
        call_wire("cap-small-cl", with_length(200, "40", &reply)),
        Ok("7".to_owned())
    );
    assert_eq!(
        call_wire(
            "cap-small-chunked",
            chunked(200, &[&reply[..10], &reply[10..]])
        ),
        Ok("7".to_owned())
    );
    assert_eq!(
        call_wire("cap-small-close", to_close(&reply)),
        Ok("7".to_owned())
    );
    // A short body is still no reply; a non-JSON body still the status.
    assert_eq!(
        call_wire("cap-small-short", with_length(200, "41", &reply)),
        Err(Failure::NoReply)
    );
    assert_eq!(
        call_wire("cap-small-text", with_length(503, "4", b"oops")),
        Err(Failure::Http { status: 503 })
    );
    // An empty chunked body is not a JSON-RPC reply.
    assert_eq!(
        call_wire("cap-small-empty", chunked(200, &[])),
        Err(Failure::Http { status: 200 })
    );
}

// FOLLOWUPS `fix-http-cap-whole-diff-deferred-minors` M-1: every reply line
// is capped at `http::MAX_LINE` bytes, its newline included. A line that
// reaches the cap with no newline is refused at once: the status line as no
// reply (no status exists yet), a header or chunk-size line as a body that is
// not a JSON-RPC reply (`Failure::Http` with the status).

/// How long a refused line may take: far longer than reading 64 KiB from
/// 127.0.0.1, far shorter than forever.
const LINE_DEADLINE: Duration = Duration::from_secs(10);

/// A server that answers one request with `wire`, then holds the connection
/// open until the client closes it: a client that waits for a newline that
/// never comes never returns.
fn held_wire_server(wire: Vec<u8>) -> u16 {
    use std::io::{BufRead, BufReader, Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut r = BufReader::new(stream.try_clone().unwrap());
        let mut length = 0usize;
        loop {
            let mut h = String::new();
            if r.read_line(&mut h).unwrap_or(0) == 0 {
                return;
            }
            let h = h.trim_end();
            if h.is_empty() {
                break;
            }
            if let Some((name, value)) = h.split_once(':')
                && name.eq_ignore_ascii_case("content-length")
            {
                length = value.trim().parse().unwrap();
            }
        }
        let mut body = vec![0; length];
        let _ = r.read_exact(&mut body);
        let mut stream = stream;
        // The client may refuse and close before it reads everything.
        let _ = stream.write_all(&wire);
        let _ = stream.flush();
        // Held until the client closes (EOF or a reset).
        let mut rest = Vec::new();
        let _ = r.read_to_end(&mut rest);
    });
    port
}

/// One `getnetworkinfo` call answered by `wire` on a held connection, which
/// must return within `LINE_DEADLINE`.
fn call_held_wire(name: &str, wire: Vec<u8>) -> Result<String, Failure> {
    let port = held_wire_server(wire);
    let path = support::cookie(name, "__cookie__:aaaa");
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut c = HttpCore::new(&connect_values(port, &path));
        c.read_cookie().unwrap();
        let _ = tx.send(c.getnetworkinfo().map(|r| r.get().to_owned()));
    });
    rx.recv_timeout(LINE_DEADLINE).unwrap_or_else(|_| {
        panic!("{name}: no result within {LINE_DEADLINE:?}: the read did not stop at MAX_LINE")
    })
}

/// `head` padded with `a` to `len` bytes, no newline.
fn line_of(head: &str, len: u64) -> Vec<u8> {
    let len = usize::try_from(len).unwrap();
    let mut b = head.as_bytes().to_vec();
    assert!(len >= b.len());
    b.resize(len, b'a');
    b
}

#[test]
fn reply_status_line_over_cap() {
    // A status that would parse from the line's first bytes: still no reply.
    let wire = line_of("HTTP/1.1 200 OK ", http::MAX_LINE + 1);
    assert_eq!(
        call_held_wire("line-status-over", wire),
        Err(Failure::NoReply)
    );
}

#[test]
fn reply_header_line_over_cap() {
    for status in [200, 503] {
        let mut wire = format!("HTTP/1.1 {status} X\r\n").into_bytes();
        wire.extend(line_of("X-Pad: ", http::MAX_LINE + 1));
        assert_eq!(
            call_held_wire("line-header-over", wire),
            Err(Failure::Http { status }),
            "header line MAX_LINE + 1 at HTTP {status}"
        );
        // MAX_LINE + 1 bytes whose last is the newline: one byte over.
        let mut wire = format!("HTTP/1.1 {status} X\r\n").into_bytes();
        wire.extend(line_of("X-Pad: ", http::MAX_LINE - 1));
        wire.extend_from_slice(b"\r\n");
        assert_eq!(
            call_held_wire("line-header-over-crlf", wire),
            Err(Failure::Http { status }),
            "header line MAX_LINE + 1 with its CRLF at HTTP {status}"
        );
    }
}

#[test]
fn reply_chunk_size_line_over_cap() {
    for status in [200, 503] {
        let mut wire =
            format!("HTTP/1.1 {status} X\r\nTransfer-Encoding: chunked\r\n\r\n").into_bytes();
        // A chunk size with an extension that never ends.
        wire.extend(line_of("0;", http::MAX_LINE + 1));
        assert_eq!(
            call_held_wire("line-chunk-over", wire),
            Err(Failure::Http { status }),
            "chunk-size line MAX_LINE + 1 at HTTP {status}"
        );
    }
}

#[test]
fn reply_line_at_cap_minus_one_ok() {
    // A header line of MAX_LINE - 1 bytes, and one of MAX_LINE bytes, each
    // with its CRLF, then a reply read as before.
    for len in [http::MAX_LINE - 1, http::MAX_LINE] {
        let reply = padded_reply(40);
        let mut wire = b"HTTP/1.1 200 OK\r\nContent-Length: 40\r\n".to_vec();
        wire.extend(line_of("X-Pad: ", len - 2));
        wire.extend_from_slice(b"\r\n\r\n");
        wire.extend_from_slice(&reply);
        assert_eq!(
            call_held_wire("line-at-cap", wire),
            Ok("7".to_owned()),
            "header line of {len} bytes"
        );
    }
}

fn unreadable(kind: ReadKind, text: &str) -> Failure {
    Failure::CookieUnreadable(CookieReadError {
        kind,
        text: text.to_owned(),
    })
}

/// U1 and U1a (UI §4.2.1, D24-E15): `NotFound` is U1; any other error is U1a,
/// its ending chosen by the folder test first, then the error kind; the
/// text is the error's own `Display`.
#[test]
fn cookie_read_failure_kinds() {
    use std::io::{Error, ErrorKind};
    let p = Path::new("/c/.cookie");
    assert_eq!(
        cookie::read_failure(p, &Error::from(ErrorKind::NotFound), false),
        Failure::CookieMissing,
        "NotFound"
    );
    #[cfg(unix)]
    {
        assert_eq!(
            cookie::read_failure(p, &Error::from_raw_os_error(21), true),
            unreadable(ReadKind::Folder, "Is a directory (os error 21)"),
            "IsADirectory, a folder"
        );
        assert_eq!(
            cookie::read_failure(p, &Error::from_raw_os_error(13), true),
            unreadable(ReadKind::Folder, "Permission denied (os error 13)"),
            "PermissionDenied, a folder: the folder ending"
        );
        assert_eq!(
            cookie::read_failure(p, &Error::from_raw_os_error(13), false),
            unreadable(
                ReadKind::PermissionDenied,
                "Permission denied (os error 13)"
            ),
            "PermissionDenied, not a folder"
        );
    }
    #[cfg(windows)]
    {
        let e = Error::from_raw_os_error(5);
        assert_eq!(
            cookie::read_failure(p, &e, true),
            unreadable(ReadKind::Folder, &e.to_string()),
            "ERROR_ACCESS_DENIED, a folder"
        );
        assert_eq!(
            cookie::read_failure(p, &e, false),
            unreadable(ReadKind::PermissionDenied, &e.to_string()),
            "ERROR_ACCESS_DENIED, not a folder"
        );
    }
    assert_eq!(
        cookie::read_failure(
            p,
            &Error::new(ErrorKind::InvalidData, "stream did not contain valid UTF-8"),
            false
        ),
        unreadable(ReadKind::Other, "stream did not contain valid UTF-8"),
        "InvalidData"
    );
}

#[test]
fn cookie_size_limit_and_redaction() {
    let path = support::dir("cookie-size-limit").join(".cookie");
    let first = "__cookie__:aaaa";
    let body = format!("{first}\r\n{}", "x".repeat(4096 - first.len() - 2));
    std::fs::write(&path, &body).unwrap();
    let cookie = cookie::read_or_failure(&path).unwrap();
    assert_eq!(cookie.text(), first);
    assert_eq!(format!("{cookie:?}"), "Cookie(…)");
    std::fs::write(&path, body + "x").unwrap();
    assert_eq!(
        cookie::read_or_failure(&path).unwrap_err(),
        unreadable(ReadKind::Other, "cookie file exceeds 4096 bytes")
    );
}

#[cfg(target_os = "linux")]
#[test]
fn cookie_socket_is_rejected_as_nonregular_before_open() {
    use std::os::fd::AsRawFd;
    // Short socket address even in deeply nested target directories.
    let dir = std::fs::File::open(support::dir("cookie-socket")).unwrap();
    let path = std::path::PathBuf::from(format!("/proc/self/fd/{}/.cookie", dir.as_raw_fd()));
    let _listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
    let error = cookie::read(&path).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    assert_eq!(error.to_string(), "expected a regular cookie file");
}

#[cfg(unix)]
#[test]
fn cookie_fifo_refused_without_a_writer() {
    let path = support::dir("cookie-fifo").join(".cookie");
    assert!(
        std::process::Command::new("mkfifo")
            .arg(&path)
            .status()
            .unwrap()
            .success()
    );
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(cookie::read_or_failure(&path));
    });
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(5))
            .unwrap()
            .unwrap_err(),
        unreadable(ReadKind::Other, "expected a regular cookie file")
    );
}

/// The read itself is bounded: a procfs file reports length 0 but holds more than 4096 bytes.
#[cfg(target_os = "linux")]
#[test]
fn cookie_read_bounded_when_length_lies() {
    assert_eq!(
        cookie::read_or_failure(Path::new("/proc/self/smaps")).unwrap_err(),
        unreadable(ReadKind::Other, "cookie file exceeds 4096 bytes")
    );
}

/// U1 and U1a on real files (Linux: the literal texts are Linux's).
#[cfg(target_os = "linux")]
#[test]
fn cookie_read_real_files() {
    let d = support::dir("cookie-read-real-files");
    assert_eq!(
        cookie::read_or_failure(&d.join("missing")).unwrap_err(),
        Failure::CookieMissing,
        "no file"
    );
    assert_eq!(
        cookie::read_or_failure(&d).unwrap_err(),
        unreadable(ReadKind::Folder, "Is a directory (os error 21)"),
        "a folder"
    );
    let bad = d.join("bad");
    std::fs::write(&bad, [0xff, 0xfe]).unwrap();
    assert_eq!(
        cookie::read_or_failure(&bad).unwrap_err(),
        unreadable(ReadKind::Other, "stream did not contain valid UTF-8"),
        "not UTF-8"
    );
}
