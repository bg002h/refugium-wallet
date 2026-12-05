//! W2 phase B, RULING 2 item (c): the cross-repo row with the REAL `mr-sitting` binary built
//! from mr at the pin (mr 7fc61f6afa33afecb503817740a3eeb38b37571d, `Cargo.toml`'s
//! `mr-codec` rev). Practice data (the signet test seeds of mr's SPEC_mr_sitting §9.6), no
//! real funds. Row: `w2_cross_repo_mr_sitting` (ignored: it needs that binary).
//!
//! mr-gui exports the plan of a phone wallet card; the real sitting reads it and answers
//! with a hand-back; mr-gui reads it, Mints with the real `api::create`, and writes the
//! closing file I8; the sitting reads I8, runs the parentage check and writes I9; mr-gui
//! reads I9 (W2-C-05) and spend or watch shows.
//!
//! Run (the binary: `CARGO_TARGET_DIR=/scratch/cache/mr-pin-target cargo build --locked -p
//! mr-sitting` in a checkout of mr at the pin; Linux with `unshare -rn`, as mr's own rows):
//!
//! `MR_SITTING_BIN=/scratch/cache/mr-pin-target/debug/mr-sitting cargo nextest run --locked
//! -p mr-gui --test gui_tests w2_cross_repo_sitting:: --run-ignored all`
#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(target_os = "linux")]

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use mr_codec::api::{
    CreateRequest, Failure as MrFailure, Io, MintedCard, Network as MrNetwork, Outcome, Report,
};
use refugium_node::node::{Network, Node};
use refugium_view::create::menu::path::PathKind;
use refugium_view::create::menu::{Band, RefugeId};
use refugium_view::create::phone::ClosingRead;
use refugium_view::create::sitting::{ExportOutcome, Platform, ReadOutcome};
use refugium_view::create::{CreateApi, CreateModel, Role, RowId};

// mr's practice data (SPEC_mr_sitting §9.6), kept with `|` and ` zzz` breaks as mr keeps them.
const ROOT_COINS: &str = "HTTHTHTTHHTHTTTHTTHTHTTTHHTHTTHHTTHTHHHHTTHTTTHHTT|HHHHTHTHTHTTHTHTTHTTTTHTTTHHHHTTHHTHHTTHTTTTHHTTTT|HTHTTHTTHHHHTHHHHHTTTTHTHTTTHHHHTHTTHTHHTTTHHTHHHT|TTTHTHHHTHHHTTTHTHTTHHHTTHHTHHTTHTTHTTHHTHTTHHHTHT|HTHTHTTHHTTHTHHTTHTHTHTHHTHTTHTTHHTHT";
const C_COINS: &str = "TTHHTHTTHTTTTTTHTTHTTHTTHHHHHHHTHTHTHTHTTHHHTTHTTH|HHTTTTHTTHTTHTHTTHHHHTHHHTHHTHHHHHHTTTTHTHTHHHHHTH|HTHTTTHHTHTHHHHTTHHHTTHTHTTHHTHHHHHHTTTHHTHHHHTHTT|HHTHHHHTTHTTTTTHHHHTTTHTTHTTHTTHHHTHHTHHHHTTHTTHTT|HTHHHTTHTTHTHHHTHTTTTHHTTHHHTHHHTTTTHHHHTHHTHTHHTH|HT";
const C_WORDS: &str = "cash dog negative stem include loyal zzz police swim lyrics unfair stuff topple zzz sample teach tattoo audit mystery resource zzz napkin chair major reveal suspect swear";
const ROOT_WORDS: &str = "anxiety above pledge enforce zzz play vendor pact engage zzz ball curve blue need zzz weapon monster flee thumb zzz reward defy mystery exchange zzz farm grab sponsor drastic";
const PW_FLIPS: &str = "THHTHHHTHTHTHTHTTTHTTHTTTTTHTHTTTHTHTTHHTTHHTHHTHHTTHHTTTHHTTTTHHT";
const PW_CHECK: &str = "huge holiday";

fn unbroken(s: &str) -> String {
    s.replace('|', "").replace(" zzz", "")
}

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> TempDir {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let p = std::env::temp_dir().join(format!(
            "w2-xrepo-test-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&p).unwrap();
        TempDir(p)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The path call's answer for the export (the plan's anchor): create wants the typed keys.
struct PathApi;

impl CreateApi for PathApi {
    fn create(
        &self,
        _r: CreateRequest,
        _n: MrNetwork,
        _io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        let typed: Vec<String> = (0..4)
            .map(|i| format!("typed @{i} at m/270028'/1'/{i}'"))
            .collect();
        Outcome {
            report: Report::default(),
            result: Err(MrFailure::invalid(format!(
                "create needs a key for every seat: {}; `mr` never generates a seed",
                typed.join(", ")
            ))),
        }
    }
}

struct FixedClock(u64);

impl refugium_node::node::Clock for FixedClock {
    fn now(&self) -> u64 {
        self.0
    }
}

fn person(m: &mut CreateModel, name: &str, roles: &[Role]) -> RowId {
    let id = m.add_person();
    m.set_person_name(id, name);
    for r in roles {
        m.tick_role(id, *r, true);
    }
    id
}

fn add_path(m: &mut CreateModel, r: RefugeId, ticked: &[RowId], kind: PathKind) {
    m.open_picker(r);
    for t in ticked {
        m.picker_tick(*t, true);
    }
    m.picker_choose(kind);
    m.picker_add().expect("the path is added");
}

fn synced_pair() -> (Node, refugium_node::fake::ScriptedCore) {
    use refugium_node::core::Method;
    let info = serde_json::json!({
        "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": 1_790_986_000u64,
        "mediantime": 1_790_985_000u64, "initialblockdownload": false,
        "pruned": false, "signet_challenge": "512103ad",
    });
    let sc = refugium_node::fake::ScriptedCore::new().synced_but(
        1_790_986_000,
        Method::GetBlockchainInfo,
        info.clone(),
    );
    let cookie = || PathBuf::from("/nonexistent/signet/.cookie");
    let mut node = Node::new(Network::signet(), cookie());
    node.connect_with(&sc.factory(), &FixedClock(1_790_986_000), &cookie)
        .unwrap();
    sc.reply(Method::GetBlockchainInfo, info);
    (node, sc)
}

fn big<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(s, f)
            .unwrap()
            .join()
            .unwrap()
    })
}

/// A running `mr-sitting` (in `unshare -rnm`, as mr's own rows run it) with its stderr
/// collected as it comes.
struct Sitting {
    child: std::process::Child,
    stdin: std::process::ChildStdin,
    err: Arc<Mutex<String>>,
}

impl Sitting {
    fn start(bin: &str, args: &[String], runtime: &std::path::Path) -> Sitting {
        let mut cmd = Command::new("unshare");
        cmd.args([
            "-rnm",
            "sh",
            "-c",
            "mount -t sysfs sysfs /sys && exec \"$0\" \"$@\"",
        ])
        .arg(bin)
        .args(args)
        .env_remove("TMUX")
        .env_remove("STY")
        .env("XDG_RUNTIME_DIR", runtime)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
        let mut child = cmd.spawn().expect("spawn mr-sitting under unshare");
        let stdin = child.stdin.take().unwrap();
        let mut err = child.stderr.take().unwrap();
        let mut out = child.stdout.take().unwrap();
        let seen = Arc::new(Mutex::new(String::new()));
        let sink = seen.clone();
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n) = err.read(&mut buf) {
                if n == 0 {
                    break;
                }
                sink.lock()
                    .unwrap()
                    .push_str(&String::from_utf8_lossy(&buf[..n]));
            }
        });
        std::thread::spawn(move || {
            let mut s = String::new();
            let _ = out.read_to_string(&mut s);
        });
        Sitting {
            child,
            stdin,
            err: seen,
        }
    }

    fn send(&mut self, line: &str) {
        self.stdin.write_all(line.as_bytes()).unwrap();
        self.stdin.write_all(b"\n").unwrap();
        self.stdin.flush().unwrap();
    }

    /// Wait until stderr holds `needle` (60 s); the stderr so far.
    fn wait_for(&self, needle: &str) -> String {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            let s = self.err.lock().unwrap().clone();
            if s.contains(needle) {
                return s;
            }
            assert!(
                Instant::now() < end,
                "waiting for {needle:?}; stderr so far:\n{s}"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

impl Drop for Sitting {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
#[ignore = "needs the real mr-sitting at mr 7fc61f6a in MR_SITTING_BIN (see this file's header for the command)"]
fn w2_cross_repo_mr_sitting() {
    walk(false);
}

#[test]
#[ignore = "requires MR_SITTING_BIN built with physical backup support"]
fn offline_paper_kit_round_trip() {
    walk(true);
}

fn walk(paper: bool) {
    use mr_codec::header::ChildLength;
    use mr_codec::history::search_above;
    use mr_codec::seeds::{Seed, SeedLanguage};
    use mr_codec::sitting::{closing, handback};
    let bin = std::env::var("MR_SITTING_BIN").expect("MR_SITTING_BIN names the mr-sitting binary");

    // mr-gui: the example plan (Alice, Bob, Carol), a phone wallet for Alice's seed B.
    let mut m = CreateModel::new();
    assert!(m.choose_build_my_own());
    m.set_now(1_790_985_704);
    let a = m.people()[0];
    m.set_person_name(a, "Alice");
    let b = person(&mut m, "Bob", &[Role::Cosigner]);
    let c = person(&mut m, "Carol", &[Role::Heir]);
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a, b], PathKind::Multisig);
    add_path(&mut m, v, &[c], PathKind::PrimaryHeir);
    m.set_platform(Platform::Linux);
    assert!(m.set_phone_wallet(true));
    let dir = TempDir::new();
    m.choose_sitting_folder(dir.0.clone());
    let node = Node::new(
        Network::signet(),
        PathBuf::from("/nonexistent/signet/.cookie"),
    );
    let out = m.export_plan(&node, &PathApi);
    assert!(matches!(out, ExportOutcome::Written(_)), "{out:?}");
    let plan = String::from_utf8(m.exported_plan().unwrap().to_vec()).unwrap();
    assert!(plan.contains("make grown root 1"), "{plan}");
    assert!(plan.contains("hot B 24"), "{plan}");
    assert!(plan.contains("hot-taken C,D"), "{plan}");
    let cmd = m.sit_command().unwrap();
    let (closing_in, closing_out) = cmd.closing.clone().unwrap();

    // The dialogue mr's own rows use for this plan (root 1 grown for B and D, C drawn), then
    // the phone wallet seed's plate: seed B's first free BIP-85 child at 24 words.
    let root_words = unbroken(ROOT_WORDS);
    let root_entropy: [u8; 32] = mr_codec::root::words_entropy(&root_words)
        .expect("the root words")
        .to_vec()
        .try_into()
        .expect("32 bytes");
    let master = mr_codec::root::root_master(&root_entropy, "").unwrap();
    let grown = |letter: u8| mr_codec::bip85::grown(&master, 1, letter).unwrap();
    let seed_of = |words: &str| {
        Seed::from_entropy(
            SeedLanguage::English,
            &mr_codec::root::words_entropy(words).expect("words"),
            "",
        )
        .unwrap()
    };
    let parent = seed_of(&grown(1).words);
    let taken: std::collections::BTreeSet<u8> = [1u8, 2, 3].into_iter().collect();
    let (_, child) = search_above(&parent, ChildLength::Words24, &taken, None).unwrap();
    let d_words = grown(3).words.to_string();
    let (root_coins, c_coins, c_words) =
        (unbroken(ROOT_COINS), unbroken(C_COINS), unbroken(C_WORDS));
    let child_words = child.words_text().to_string();
    let mut lines: Vec<&str> = Vec::new();
    // Start; root 1's coins and passphrase; B and D; C's coins.
    lines.extend(["", "3", &root_coins, "", "", ""]);
    lines.extend(["", ""]);
    lines.extend(["3", &c_coins, "", "", ""]);
    // The plates password, then each plate: root, B, C, D, the phone wallet seed's.
    if !paper {
        lines.extend(["", "3", PW_FLIPS, "", "", PW_CHECK]);
    }
    lines.extend(["", "y", &root_words, "", "", ""]);
    lines.extend([""]);
    lines.extend(["", "y", &c_words, "", ""]);
    lines.extend(["", "y", &d_words, ""]);
    lines.extend(["", "y", &child_words, ""]);
    let runtime = PathBuf::from(format!("/dev/shm/w2-xrepo-{}", std::process::id()));
    std::fs::create_dir_all(&runtime).unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&runtime, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let mut s = Sitting::start(&bin, &cmd.args(), &runtime);
    for l in &lines {
        s.send(l);
    }
    // The hand-back is written, and the sitting asks for the closing file.
    s.wait_for("wallet check, before any deposit");
    assert!(cmd.hand_back.is_file(), "the hand-back is written");
    let hb = handback::parse(&std::fs::read(&cmd.hand_back).unwrap()).unwrap();
    assert!(hb.hot.is_some(), "the real sitting made a phone wallet");

    // mr-gui reads it, Mints with the real create, and writes I8.
    assert_eq!(m.read_handback(None), ReadOutcome::Read);
    m.set_sibling_tick(true);
    for c in m.first_word_checks() {
        m.set_first_word_tick(c.letter, true);
    }
    let (mut node, sc) = synced_pair();
    let mut core = sc.clone();
    big(|| {
        m.mint(
            &mut node,
            &mut core,
            &FixedClock(1_790_986_000),
            &refugium_view::create::RealApi,
        )
    })
    .unwrap();
    let why: Vec<String> = m
        .mint_shown()
        .map(|s| s.panel().lines().iter().map(|l| l.text.clone()).collect())
        .unwrap_or_default();
    assert!(m.minted().is_some(), "a card: {why:?}");
    let i8 = closing::parse_i8(&std::fs::read(&closing_in).unwrap()).expect("I8 parses");
    assert!(i8.args.iter().any(|a| a == "--hot-record"), "{:?}", i8.args);

    // The sitting accepts it: it verifies and writes I9 (pass).
    s.send("");
    let seen = s.wait_for("wallet check passed");
    assert!(seen.contains("verify: passed for hot child"), "{seen}");
    s.wait_for("closing result written");
    assert!(closing_out.is_file());
    assert_eq!(m.read_closing_result(), ClosingRead::Pass);
    assert!(m.spend_or_watch().is_some(), "W2-W-01 shows");
    if paper {
        let inventory = std::fs::read(closing_in.with_extension("kits.json")).unwrap();
        let (_, items, _): (String, Vec<(String, String, String)>, Vec<String>) =
            serde_json::from_slice(&inventory).unwrap();
        s.wait_for("Type paper, steel, or both");
        s.send("paper");
        s.send("n"); // independently read each finished test copy
        let b_words = parent.words_text();
        for (_, _, value) in &items {
            s.send("");
            let seed = match value.as_str() {
                "root 1" => Some(root_words.as_str()),
                "seed B" => Some(b_words.as_str()),
                "seed C" => Some(c_words.as_str()),
                "seed D" => Some(d_words.as_str()),
                name if name.starts_with("hot ") => Some(child_words.as_str()),
                _ => None,
            };
            s.send(seed.unwrap_or(value));
        }
        s.wait_for("SUCCESS!");
        assert!(m.read_backup_progress());
        assert!(m.backups_complete());
        assert!(m.spot_rows().is_empty());
        assert!(!m.open_step(10));
    }
    // The end.
    s.send("");
    let status = s.child.wait().unwrap();
    assert!(status.success(), "{status:?}\n{}", s.err.lock().unwrap());
    let _ = std::fs::remove_dir_all(&runtime);
    drop(dir);
}
