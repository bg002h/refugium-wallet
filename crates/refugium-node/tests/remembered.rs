//! Walk-2 PR 1, S2, `remembered.rs`: remembered cookie files, the model (UI
//! §4.2.1 "Remembered cookie files", "The first-run line", the Cookie file
//! row; D24-E17, D24-E32 (3)).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};

use refugium_node::checks;
use refugium_node::cookie::{self, CookieEnv, CookieReadError, Os, ReadKind};
use refugium_node::core::{Failure, Method};
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{AfterConnect, Network, Node, Ticket};
use refugium_node::remembered::{self, FileStore, PathStore};

use support::FakeClock;

fn paths(ps: &[&str]) -> Vec<PathBuf> {
    ps.iter().map(PathBuf::from).collect()
}

fn lines(text: &str) -> Vec<&str> {
    text.lines().collect()
}

#[test]
fn remembered_file_format() {
    let x = paths(&["/a", "/b c", "/é"]);
    let text = remembered::render(&x);
    assert_eq!(
        lines(&text),
        ["refugium cookie paths 1", "/a", "/b c", "/é"]
    );
    assert_eq!(remembered::parse(text.as_bytes()), x);
}

#[test]
fn remembered_bad_first_line() {
    assert!(remembered::parse(b"refugium cookie paths 2\n/a\n").is_empty());
    assert!(remembered::parse(b"").is_empty());
    assert!(remembered::parse(b"/a\n").is_empty());
    let d = support::dir("remembered-bad-first-line");
    assert!(FileStore::new(d.clone()).load().is_empty(), "no file");
    std::fs::create_dir(d.join("cookie-paths")).unwrap();
    assert!(
        FileStore::new(d.clone()).load().is_empty(),
        "cookie-paths a folder"
    );
    let d = support::dir("remembered-bad-first-line-2");
    std::fs::write(d.join("cookie-paths"), "refugium cookie paths 2\n/a\n").unwrap();
    let store = FileStore::new(d.clone());
    assert!(store.load().is_empty(), "a bad first line");
    store.save(&paths(&["/p"])).unwrap();
    let text = std::fs::read_to_string(d.join("cookie-paths")).unwrap();
    assert_eq!(lines(&text), ["refugium cookie paths 1", "/p"]);
}

#[test]
fn remember_moves_to_top() {
    let mut l = paths(&["/a", "/b", "/c"]);
    assert!(remembered::remember(&mut l, Path::new("/b")));
    assert_eq!(l, paths(&["/b", "/a", "/c"]));
    assert!(remembered::remember(&mut l, Path::new("/d")));
    assert_eq!(l, paths(&["/d", "/b", "/a", "/c"]));
}

#[test]
fn remember_skips_unrememberable() {
    let mut l = paths(&["/a"]);
    assert!(!remembered::remember(&mut l, Path::new("/x\ny")));
    assert_eq!(l, paths(&["/a"]), "\\n");
    assert!(!remembered::remember(&mut l, Path::new("/x\ry")));
    assert_eq!(l, paths(&["/a"]), "\\r");
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let p = Path::new(std::ffi::OsStr::from_bytes(b"/x\xff"));
        assert!(!remembered::remember(&mut l, p));
        assert_eq!(l, paths(&["/a"]), "not UTF-8");
    }
}

#[test]
fn remembered_file_details() {
    assert_eq!(
        remembered::parse(b"refugium cookie paths 1\r\n/a\r\n\r\n/b\r\n/a\r\n/x\ry\r\n/c"),
        paths(&["/a", "/b", "/c"])
    );
    assert!(
        remembered::parse(b"refugium cookie paths 1\n/a\n/\xff\n").is_empty(),
        "not UTF-8: a file that cannot be read"
    );
    assert_eq!(
        remembered::render(&paths(&["/a", "/b"])),
        "refugium cookie paths 1\n/a\n/b\n"
    );
    let d = support::dir("remembered-file-details");
    std::fs::write(
        d.join("cookie-paths"),
        "refugium cookie paths 1\r\n/a\r\n/b\r\n",
    )
    .unwrap();
    assert_eq!(FileStore::new(d).load(), paths(&["/a", "/b"]));
}

#[test]
fn file_store_writes_tmp_then_renames() {
    let base = support::dir("file-store-tmp");
    let d = base.join("missing").join("refugium");
    let store = FileStore::new(d.clone());
    store.save(&paths(&["/p"])).unwrap();
    let read = || std::fs::read_to_string(d.join("cookie-paths")).unwrap();
    assert_eq!(lines(&read()), ["refugium cookie paths 1", "/p"]);
    let names: Vec<String> = std::fs::read_dir(&d)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["cookie-paths"], "no lock file, no .tmp");
    std::fs::create_dir(d.join("cookie-paths.tmp")).unwrap();
    assert!(store.save(&paths(&["/q", "/p"])).is_err());
    assert_eq!(lines(&read()), ["refugium cookie paths 1", "/p"]);
}

#[test]
fn default_prefers_remembered_existing() {
    let env = CookieEnv {
        home: Some(PathBuf::from("/h")),
        ..CookieEnv::default()
    };
    let s = PathBuf::from("/h/.bitcoin/signet/.cookie");
    let r = paths(&["/r1", "/r2"]);
    let with = |exist: Vec<PathBuf>| move |p: &Path| exist.iter().any(|e| e == p);
    let def = |r: &[PathBuf], exist: Vec<PathBuf>| {
        cookie::default_cookie_file_remembered(r, Os::Linux, &env, &with(exist))
    };
    assert_eq!(
        def(&r, vec![PathBuf::from("/r2"), s.clone()]),
        PathBuf::from("/r2")
    );
    assert_eq!(def(&r, vec![s.clone()]), s);
    assert_eq!(def(&r, vec![]), PathBuf::from("/r1"));
    assert_eq!(def(&[], vec![]), s);
}

const NOW: u64 = support::NOW;

fn synced_core() -> ScriptedCore {
    ScriptedCore::new().synced(NOW)
}

fn u2_core() -> ScriptedCore {
    let s = ScriptedCore::new();
    s.cookie("__cookie__:aaaa");
    s.fail(Method::GetNetworkInfo, Failure::NoReply);
    s
}

/// Run `ticket`'s Connect on `core` and finish it.
fn finish(n: &mut Node, ticket: Ticket, core: &ScriptedCore) -> AfterConnect {
    let mut c = core.clone();
    let out = checks::connect(
        &mut c,
        ticket.values(),
        Network::signet(),
        &FakeClock::new(),
    );
    n.finish_connect(ticket, out)
}

fn start_up(n: &mut Node, resolve: &str, core: &ScriptedCore) -> AfterConnect {
    let r = PathBuf::from(resolve);
    let t = n.begin_start_up(&move || r.clone()).unwrap();
    finish(n, t, core)
}

fn connect(n: &mut Node, core: &ScriptedCore) -> AfterConnect {
    let t = n.begin_connect(&|| PathBuf::from("/never")).unwrap();
    finish(n, t, core)
}

fn node() -> Node {
    Node::new(Network::signet(), PathBuf::from("/default"))
}

#[test]
fn node_remembers_on_synced() {
    let mut n = node();
    n.load_remembered(paths(&["/a"]), &|| PathBuf::from("/b"));
    assert_eq!(n.cookie_field(), "/b");
    let a = start_up(&mut n, "/b", &synced_core());
    assert_eq!(n.remembered(), paths(&["/b", "/a"]), "the start-up try");
    assert!(a.save_remembered, "the start-up try saves");
    n.edit_cookie_file("/c");
    let a = connect(&mut n, &u2_core());
    assert_eq!(n.remembered(), paths(&["/b", "/a"]), "U2: unchanged");
    assert!(!a.save_remembered, "U2: no save");
    n.edit_cookie_file("/a");
    let a = connect(&mut n, &synced_core());
    assert_eq!(n.remembered(), paths(&["/a", "/b"]));
    assert!(a.save_remembered);
    let a = connect(&mut n, &synced_core());
    assert_eq!(
        n.remembered(),
        paths(&["/a", "/b"]),
        "/a at the top already"
    );
    assert!(a.save_remembered, "every Synced saves (review r1 I-6)");
    n.edit_cookie_file("/b");
    let t = n.begin_connect(&|| PathBuf::from("/never")).unwrap();
    n.edit_cookie_file("/z");
    finish(&mut n, t, &synced_core());
    assert_eq!(
        n.remembered(),
        paths(&["/b", "/a"]),
        "the Connect's own path, not the field's at the end"
    );
}

#[test]
fn first_run_line_rule() {
    const LINE: &str = "Refugium needs your Bitcoin Core node, running on signet on this \
                        computer. It did not find the node's cookie file where Bitcoin Core \
                        keeps it by default.";
    let u1a = ScriptedCore::new();
    u1a.cookie_error(CookieReadError {
        kind: ReadKind::Folder,
        text: "Is a directory (os error 21)".into(),
    });
    // Nothing remembered at start.
    let mut n = node();
    n.load_remembered(Vec::new(), &|| PathBuf::from("/s"));
    start_up(&mut n, "/s", &ScriptedCore::new());
    assert_eq!(n.first_run_line(), Some(LINE), "U1");
    let t = n.begin_connect(&|| PathBuf::from("/s")).unwrap();
    assert_eq!(
        n.first_run_line(),
        None,
        "gone when the next Connect starts"
    );
    finish(&mut n, t, &ScriptedCore::new());
    assert_eq!(n.first_run_line(), None, "and after it gives U1 again");
    for (case, core) in [("U1a", u1a), ("U2", u2_core()), ("Synced", synced_core())] {
        let mut n = node();
        n.load_remembered(Vec::new(), &|| PathBuf::from("/s"));
        start_up(&mut n, "/s", &core);
        assert_eq!(n.first_run_line(), None, "{case}");
    }
    // Something remembered at start.
    let mut n = node();
    n.load_remembered(paths(&["/r"]), &|| PathBuf::from("/r"));
    start_up(&mut n, "/r", &ScriptedCore::new());
    assert_eq!(n.first_run_line(), None, "remembered at start, U1");
}

#[test]
fn remembered_rows_and_use() {
    let mut n = node();
    n.load_remembered(paths(&["/a", "/b", "/c"]), &|| PathBuf::from("/a"));
    assert_eq!(n.cookie_field(), "/a");
    assert_eq!(n.remembered_rows(), paths(&["/b", "/c"]));
    n.use_cookie_path(Path::new("/c"));
    assert_eq!(n.cookie_field(), "/c");
    assert_eq!(n.remembered_rows(), paths(&["/a", "/b"]));
    let t = n.begin_connect(&|| PathBuf::from("/zzz")).unwrap();
    assert_eq!(t.values().cookie_file, PathBuf::from("/c"), "an edit");
    n.abandon(t);
    assert!(n.forget_cookie_path(Path::new("/b")));
    assert_eq!(n.remembered(), paths(&["/a", "/c"]));
    assert!(!n.forget_cookie_path(Path::new("/nope")));
}
