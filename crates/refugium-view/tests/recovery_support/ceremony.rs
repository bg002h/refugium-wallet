//! Shared fixture for the GUI sitting tests and the periodic recovery drill.
#![allow(clippy::unwrap_used, clippy::expect_used)]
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
    fn under(parent: &std::path::Path) -> TempDir {
        use std::os::unix::fs::DirBuilderExt;
        // Both GUI and model tests use this fixture. An exclusive random name also
        // works if a killed process left a private /dev/shm directory behind.
        let mut random = std::fs::File::open("/dev/urandom").unwrap();
        loop {
            let mut nonce = [0u8; 16];
            random.read_exact(&mut nonce).unwrap();
            let p = parent.join(format!("w2-xrepo-test-{:032x}", u128::from_le_bytes(nonce)));
            match std::fs::DirBuilder::new().mode(0o700).create(&p) {
                Ok(()) => return TempDir(p),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("create private practice folder: {e}"),
            }
        }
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
pub(crate) struct Sitting {
    child: Option<std::process::Child>,
    terminal_status: Option<PathBuf>,
    stdin: Box<dyn Write>,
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
        let err = child.stderr.take().unwrap();
        let out = child.stdout.take().unwrap();
        Self::observe(Some(child), None, Box::new(stdin), err, out)
    }

    /// A headless terminal forwards the command produced by the GUI unchanged.
    #[allow(dead_code)]
    pub(crate) fn from_gui(stream: std::os::unix::net::UnixStream, status: PathBuf) -> Sitting {
        Self::observe(
            None,
            Some(status),
            Box::new(stream.try_clone().unwrap()),
            stream,
            std::io::empty(),
        )
    }

    fn observe(
        child: Option<std::process::Child>,
        terminal_status: Option<PathBuf>,
        stdin: Box<dyn Write>,
        mut err: impl Read + Send + 'static,
        mut out: impl Read + Send + 'static,
    ) -> Sitting {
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
            terminal_status,
            stdin,
            err: seen,
        }
    }

    pub(crate) fn send(&mut self, line: &str) {
        self.stdin.write_all(line.as_bytes()).unwrap();
        self.stdin.write_all(b"\n").unwrap();
        self.stdin.flush().unwrap();
    }

    /// The launched terminal's exit status (terminal.py's file), waiting up to 15 s.
    #[allow(dead_code)]
    pub(crate) fn terminal_code(&self) -> String {
        let path = self
            .terminal_status
            .as_ref()
            .expect("a GUI-launched terminal");
        let end = Instant::now() + Duration::from_secs(15);
        loop {
            if let Ok(code) = std::fs::read_to_string(path) {
                return code.trim().to_owned();
            }
            assert!(Instant::now() < end, "the helper terminal did not exit");
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    fn transcribe_plate(&self, title: &str) -> String {
        let marker = format!("make plate \"{title}\" now");
        let transcript = self.wait_for(&marker);
        let before = transcript.split_once(&marker).unwrap().0;
        let lines: Vec<_> = before.lines().collect();
        let start = lines
            .iter()
            .rposition(|l| l.split_whitespace().next() == Some("1"))
            .expect("numbered words on the practice plate");
        let mut words = Vec::new();
        for line in &lines[start..start + 6] {
            let fields: Vec<_> = line.split_whitespace().collect();
            assert_eq!(fields.len(), 8, "four numbered words in each row");
            for pair in fields.chunks_exact(2) {
                assert_eq!(pair[0].parse::<usize>().unwrap(), words.len() + 1);
                words.push(pair[1]);
            }
        }
        words.join(" ")
    }

    // Read the public copy displayed by Q, including its final newline.
    fn displayed_record(&self, prefix: &str) -> String {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            if let Some(line) = self
                .err
                .lock()
                .unwrap()
                .split_inclusive('\n')
                .filter(|l| l.ends_with('\n'))
                .find(|l| l.starts_with(prefix))
            {
                return line.trim_end().rsplit_once(": ").unwrap().1.to_owned();
            }
            assert!(
                Instant::now() < end,
                "missing public practice display {prefix}"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Wait until stderr holds `needle` (60 s); the stderr so far.
    pub(crate) fn wait_for(&self, needle: &str) -> String {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            let s = self.err.lock().unwrap().clone();
            if s.contains(needle) {
                return s;
            }
            assert!(
                Instant::now() < end,
                "waiting for practice prompt {needle:?}"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

impl Drop for Sitting {
    fn drop(&mut self) {
        if let Some(child) = &mut self.child {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[path = "handoff.rs"]
pub(crate) mod drill;

pub(crate) fn walk(paper: bool, layout: Option<drill::Layout>) {
    walk_via(paper, layout, None)
}

/// GUI tests supply the real window's export, hand-back, mint and closing actions.
pub(crate) trait GuiIssuer {
    fn launch(&self, model: &mut CreateModel, folder: &std::path::Path) -> Sitting;
    fn cancel_after_draws(&self) -> bool;
    fn check_cancelled(&self);
    fn read_and_mint(&self, model: &mut CreateModel);
    fn read_closing(&self, model: &mut CreateModel);
}

pub(crate) fn configure_model(m: &mut CreateModel, layout: Option<drill::Layout>) {
    assert!(m.choose_build_my_own());
    m.set_now(1_790_985_704);
    let a = m.people()[0];
    m.set_person_name(a, "Alice");
    let b = person(m, "Bob", &[Role::Cosigner]);
    let c = person(m, "Carol", &[Role::Heir]);
    let v = m.add_refuge(Band::Vault).unwrap();
    if let Some(layout) = layout {
        drill::configure(m, v, [a, b, c], layout);
    } else {
        add_path(m, v, &[a, b], PathKind::Multisig);
        add_path(m, v, &[c], PathKind::PrimaryHeir);
    }
    m.set_platform(Platform::Linux);
    assert!(m.set_phone_wallet(true));
}

pub(crate) fn walk_via(paper: bool, layout: Option<drill::Layout>, gui: Option<&dyn GuiIssuer>) {
    use mr_codec::header::ChildLength;
    use mr_codec::history::search_above;
    use mr_codec::seeds::{Seed, SeedLanguage};
    use mr_codec::sitting::{closing, handback};
    let bin = std::env::var("MR_SITTING_BIN").expect("MR_SITTING_BIN names the mr-sitting binary");

    // mr-gui: the example plan (Alice, Bob, Carol), a phone wallet for Alice's seed B.
    let mut m = CreateModel::new();
    if gui.is_none() {
        configure_model(&mut m, layout);
    }
    let dir = TempDir::under(&std::env::temp_dir());
    let launched = if let Some(gui) = gui {
        Some(gui.launch(&mut m, &dir.0))
    } else {
        m.choose_sitting_folder(dir.0.clone());
        let node = Node::new(
            Network::signet(),
            PathBuf::from("/nonexistent/signet/.cookie"),
        );
        let out = if layout.is_some() {
            big(|| m.export_plan(&node, &refugium_view::create::RealApi))
        } else {
            m.export_plan(&node, &PathApi)
        };
        assert!(matches!(out, ExportOutcome::Written(_)), "{out:?}");
        None
    };
    let plan = String::from_utf8(m.exported_plan().unwrap().to_vec()).unwrap();
    let rooted = layout != Some(drill::Layout::Independent);
    assert_eq!(plan.contains("make grown root 1"), rooted, "{plan}");
    assert!(plan.contains("hot B 24"), "{plan}");
    assert!(plan.contains("hot-taken C,D"), "{plan}");
    let cmd = m.sit_command().unwrap();
    let (closing_in, closing_out) = cmd.closing.clone().unwrap();

    // The dialogue mr's own rows use for this plan (root 1 grown for B and D, C drawn), then
    // the phone wallet seed's plate: seed B's first free BIP-85 child at 24 words.
    let fresh_coins = |len: usize| {
        let mut bytes = vec![0u8; len.div_ceil(8)];
        std::fs::File::open("/dev/urandom")
            .unwrap()
            .read_exact(&mut bytes)
            .unwrap();
        (0..len)
            .map(|i| {
                if bytes[i / 8] & (128 >> (i % 8)) == 0 {
                    'T'
                } else {
                    'H'
                }
            })
            .collect::<String>()
    };
    let (root_coins, root_words, c_coins, c_words) = if gui.is_some() {
        // The root plate starts with A (four bits) and its public letter mask
        // (fifteen bits). The independent C-plate reserves four letter bits.
        let mut entropy = [0u8; 32];
        std::fs::File::open("/dev/urandom")
            .unwrap()
            .read_exact(&mut entropy)
            .unwrap();
        entropy[0] = (entropy[0] & 15) | 0x20;
        let c = Seed::from_entropy(SeedLanguage::English, &entropy, "").unwrap();
        let flips = (4..256)
            .map(|i| {
                if entropy[i / 8] & (128 >> (i % 8)) == 0 {
                    'T'
                } else {
                    'H'
                }
            })
            .collect();
        let coins = fresh_coins(237);
        let mask = mr_codec::app::root::mask_of_letters(&["B".to_owned(), "D".to_owned()]);
        let root =
            mr_codec::root::draws_entropy(mr_codec::root::Source::Coins, &coins, mask).unwrap();
        let expected = Seed::from_entropy(SeedLanguage::English, root.as_slice(), "").unwrap();
        (
            coins,
            expected.words_text().to_string(),
            flips,
            c.words_text().to_string(),
        )
    } else {
        (
            unbroken(ROOT_COINS),
            unbroken(ROOT_WORDS),
            unbroken(C_COINS),
            unbroken(C_WORDS),
        )
    };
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
    let (b_coins, drawn_b) = drill::drawn(1);
    let (d_coins, drawn_d) = drill::drawn(3);
    let parent = if rooted {
        seed_of(&grown(1).words)
    } else {
        drawn_b
    };
    let taken: std::collections::BTreeSet<u8> = [1u8, 2, 3].into_iter().collect();
    let (_, child) = search_above(&parent, ChildLength::Words24, &taken, None).unwrap();
    let d_words = if rooted {
        grown(3).words.to_string()
    } else {
        drawn_d.words_text().to_string()
    };
    let child_words = child.words_text().to_string();
    let mut lines: Vec<&str> = Vec::new();
    // Start; root 1's coins and passphrase; B and D; C's coins.
    lines.push("");
    if rooted {
        lines.extend(["3", &root_coins, "", "", "", "", ""]);
    } else {
        lines.extend(["3", &b_coins, "", "", ""]);
    }
    lines.extend(["3", &c_coins, "", "", ""]);
    if !rooted {
        lines.extend(["3", &d_coins, "", "", ""]);
    }
    let runtime = TempDir::under(std::path::Path::new("/dev/shm"));
    let mut s = launched.unwrap_or_else(|| Sitting::start(&bin, &cmd.args(), &runtime.0));
    for l in &lines {
        s.send(l);
    }
    // Read the physical copies from the actual numbered word displays. The
    // fixture mnemonics check the transcription; they never supply a backup.
    let b_words = parent.words_text();
    let first_title = if rooted {
        "KEEP; DO NOT LOAD"
    } else {
        "SEED B"
    };
    let hot_title = format!("HOT SEED {}", mr_codec::header::letter_char(child.letter()));
    if gui.is_some_and(GuiIssuer::cancel_after_draws) {
        s.transcribe_plate(first_title);
        let rt = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").unwrap());
        std::fs::write(rt.join("interrupt"), b"").unwrap();
        let end = Instant::now() + Duration::from_secs(15);
        while !s.terminal_status.as_ref().unwrap().is_file() {
            assert!(Instant::now() < end, "interrupted helper did not exit");
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_ne!(
            std::fs::read_to_string(s.terminal_status.as_ref().unwrap())
                .unwrap()
                .trim(),
            "0"
        );
        assert!(!cmd.hand_back.exists() && !closing_in.exists() && !closing_out.exists());
        gui.unwrap().check_cancelled();
        check_public_files(&dir.0, &[&root_coins, &root_words, &c_coins, &c_words]);
        std::fs::remove_file(rt.join("interrupt")).unwrap();
        return;
    }
    let mut copies = std::collections::BTreeMap::new();
    for (title, expected, blanks) in [
        (
            first_title,
            if rooted {
                root_words.as_str()
            } else {
                &b_words
            },
            if rooted { 4 } else { 2 },
        ),
        ("SEED C", c_words.as_str(), 2),
        ("SEED D", d_words.as_str(), if rooted { 1 } else { 2 }),
        (hot_title.as_str(), child_words.as_str(), 1),
    ] {
        let words = s.transcribe_plate(title);
        assert!(
            words == expected,
            "wrong words under the practice label {title}"
        );
        s.send("");
        s.send("y");
        s.send(&words);
        for _ in 0..blanks {
            s.send("");
        }
        assert!(copies.insert(title.to_owned(), words).is_none());
    }
    // The hand-back is written, and the sitting asks for the closing file.
    s.wait_for("wallet check, before any deposit");
    assert!(cmd.hand_back.is_file(), "the hand-back is written");
    let hb = handback::parse(&std::fs::read(&cmd.hand_back).unwrap()).unwrap();
    assert!(hb.hot.is_some(), "the real sitting made a phone wallet");

    // mr-gui reads it, Mints with the real create, and writes I8.
    if let Some(gui) = gui {
        gui.read_and_mint(&mut m);
    } else {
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
    }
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
    assert!(seen.contains("verify: passed for hot child"));
    s.wait_for("closing result written");
    assert!(closing_out.is_file());
    if let Some(gui) = gui {
        gui.read_closing(&mut m);
    } else {
        assert_eq!(m.read_closing_result(), ClosingRead::Pass);
    }
    assert!(m.spend_or_watch().is_some(), "W2-W-01 shows");
    if !paper {
        // The library-pinned helper asks for its engraving password after I9.
        // Choose its paper-only finish explicitly, without touching a device.
        s.wait_for("How many words, from 6 to 12?");
        for line in ["", "3", PW_FLIPS, "", "", PW_CHECK, "none", "y", ""] {
            s.send(line);
        }
        s.wait_for("SUCCESS!");
    } else {
        let inventory = std::fs::read(closing_in.with_extension("kits.json")).unwrap();
        let (_, items, _): (String, Vec<(String, String, String)>, Vec<String>) =
            serde_json::from_slice(&inventory).unwrap();
        s.wait_for("Type paper, steel, or both");
        s.send("paper");
        s.send("n"); // independently read each finished test copy
        if let Some(layout) = layout {
            drill::copy_and_check(&m, layout, &mut s, &items, &copies, &hot_title);
        } else {
            for (_, _, value) in &items {
                s.send("");
                let title = match value.as_str() {
                    "root 1" => "KEEP; DO NOT LOAD",
                    "seed C" => "SEED C",
                    "seed D" => "SEED D",
                    slot if slot.starts_with("hot ") => &hot_title,
                    _ => "",
                };
                s.send(copies.get(title).map_or(value.as_str(), String::as_str));
            }
        }
        s.wait_for("SUCCESS!");
        assert!(m.read_backup_progress());
        assert!(m.backups_complete());
        assert!(m.spot_rows().is_empty());
        assert!(!m.open_step(10));
    }
    if let Some(layout) = layout {
        drill::issuer_receipts(&m, layout, &hb);
    }
    if gui.is_some() {
        let secrets: &[&str] = &[
            &root_coins,
            &root_words,
            &c_coins,
            &c_words,
            &b_words,
            &d_words,
            &child_words,
        ];
        check_public_files(&dir.0, secrets);
        let kit = drill::Layout::Root.dir();
        for who in ["alice", "bob", "carol"] {
            check_public_file(&kit.join(who).join("public-kit.txt"), secrets);
        }
    }
    // The end.
    s.send("");
    let until = Instant::now() + Duration::from_secs(15);
    let status = loop {
        if let Some(child) = &mut s.child {
            if let Some(status) = child.try_wait().unwrap() {
                break status.success();
            }
        } else if let Ok(code) = std::fs::read_to_string(s.terminal_status.as_ref().unwrap()) {
            break code.trim() == "0";
        }
        assert!(
            Instant::now() < until,
            "helper did not exit after its final prompt"
        );
        std::thread::sleep(Duration::from_millis(25));
    };
    assert!(status, "the helper did not exit successfully");
}

fn normalized_canary(bytes: &[u8]) -> Vec<u8> {
    bytes
        .iter()
        .filter(|b| !b.is_ascii_whitespace())
        .map(u8::to_ascii_lowercase)
        .collect()
}

fn public_contains_canary(bytes: &[u8], canaries: &[&str]) -> bool {
    let public = normalized_canary(bytes);
    canaries.iter().any(|canary| {
        let secret = normalized_canary(canary.as_bytes());
        assert!(secret.len() >= 32);
        public.windows(secret.len()).any(|w| w == secret)
    })
}

#[test]
fn public_canary_detects_case_and_layout_changes() {
    let phrase = "canyon magenta mailbox orbit fuchsia marigold";
    let flips = "HTHTTHTTHHTHTHHTHTTHTTHHHHTHTHHTHTT";
    assert!(public_contains_canary(
        b"plate CANYON MAGENTA\nMAILBOX ORBIT FUCHSIA MARIGOLD",
        &[phrase, flips]
    ));
    assert!(public_contains_canary(
        flips.to_ascii_lowercase().as_bytes(),
        &[phrase, flips]
    ));
    assert!(!public_contains_canary(
        b"public helper receipt",
        &[phrase, flips]
    ));
}

fn check_public_file(path: &std::path::Path, canaries: &[&str]) {
    assert!(
        !public_contains_canary(&std::fs::read(path).unwrap(), canaries),
        "secret in public exchange artifact"
    );
}

fn check_public_files(dir: &std::path::Path, canaries: &[&str]) {
    for item in std::fs::read_dir(dir).unwrap() {
        let entry = item.unwrap();
        assert!(entry.file_type().unwrap().is_file());
        check_public_file(&entry.path(), canaries);
    }
}
