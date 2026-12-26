//! Shared fixture for the GUI sitting tests and the periodic recovery drill.
//!
//! One issue case runs the approval route (-2): the model approves, this case starts terminal.py's
//! pty mode with the production launcher's argv, scripts/offline-sitting-journey.py (mode `issue`)
//! types the helper's screens, and the model imports the delivered result by itself.
#![allow(clippy::unwrap_used, clippy::expect_used)]
// Two test crates share this module; each uses a different part of it.
#![allow(dead_code)]
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use mr_codec::sitting::{closing, handback};
use refugium_node::node::{Network, Node, Tip};
use refugium_view::create::menu::path::PathKind;
use refugium_view::create::menu::{Band, RefugeId};
use refugium_view::create::sitting::{ExportOutcome, Platform, ReadOutcome};
use refugium_view::create::{CreateModel, Role, RowId};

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

/// A helper terminal the window launched, seen through terminal.py's line transport.
pub(crate) struct Sitting {
    terminal_status: PathBuf,
    stdin: Box<dyn Write>,
    err: Arc<Mutex<String>>,
}

impl Sitting {
    /// A headless terminal forwards the command produced by the GUI unchanged.
    pub(crate) fn from_gui(stream: std::os::unix::net::UnixStream, status: PathBuf) -> Sitting {
        let stdin = Box::new(stream.try_clone().unwrap());
        let mut err = stream;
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
        Sitting {
            terminal_status: status,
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
    pub(crate) fn terminal_code(&self) -> String {
        let end = Instant::now() + Duration::from_secs(15);
        loop {
            if let Ok(code) = std::fs::read_to_string(&self.terminal_status) {
                return code.trim().to_owned();
            }
            assert!(Instant::now() < end, "the helper terminal did not exit");
            std::thread::sleep(Duration::from_millis(25));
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

#[path = "handoff.rs"]
pub(crate) mod drill;

/// GUI tests supply the real window's export and approval.
pub(crate) trait GuiIssuer {
    fn launch(&self, model: &mut CreateModel, folder: &std::path::Path) -> Sitting;
}

pub(crate) fn configure_model(m: &mut CreateModel, layout: Option<drill::Layout>) {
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

/// A byte-for-byte copy of `mr_gui::sitting_spawn::SCRIPT` (refugium-view cannot depend on
/// mr-gui); mr-gui's `ceremony_script_is_the_launcher_script` keeps the two equal.
pub(crate) const LAUNCH_SCRIPT: &str = r#"p=$1 l=$2 x=$3 f=$4; shift 4; helper() { /usr/bin/env -i PATH="$p" TERM="$TERM" ${l:+"LANG=$l"} ${x:+"XDG_RUNTIME_DIR=$x"} mr-sitting "$@"; }; if [ "$1" = sit ] && [ "$f" != refugium-offline-sitting-3 ]; then printf "%s" "The selected mr-sitting did not confirm the required approval format. Check the copy beside Refugium Wallet and the first copy on PATH. Use the mr-sitting from this Refugium Wallet release and try again. "; s=64; else helper "$@"; s=$?; fi; [ "$s" -eq 0 ] && [ "$1" = sit ] || { printf "%s" "Press Enter to close this window."; read -r _; }; exit "$s""#;

/// Ends the terminal.py process if the case panics.
struct Reap(Child);

impl Drop for Reap {
    fn drop(&mut self) {
        if let Ok(None) = self.0.try_wait() {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

fn wait_file(path: &std::path::Path, secs: u64, what: &str) {
    let end = Instant::now() + Duration::from_secs(secs);
    while !path.exists() {
        assert!(Instant::now() < end, "{what} did not appear");
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// One approved sitting on the approval route (-2), with no window. `layout` is `Some` for the
/// recovery drill (its kits go under `layout.dir()`) and `None` for the example shape.
/// Started by scripts/offline-sitting-journey.py (`issue`), which types the helper's screens.
pub(crate) fn issue(layout: Option<drill::Layout>) {
    let bin = PathBuf::from(
        std::env::var_os("MR_SITTING_BIN").expect("MR_SITTING_BIN names the mr-sitting binary"),
    );
    let runtime = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").expect("XDG_RUNTIME_DIR"));
    assert!(
        runtime.join("terminal-pty").is_file(),
        "the pty approval driver starts this case"
    );

    let mut m = CreateModel::new();
    configure_model(&mut m, layout);
    let dir = TempDir::under(&std::env::temp_dir());
    m.choose_sitting_folder(dir.0.clone());
    let node = Node::new(
        Network::signet(),
        PathBuf::from("/nonexistent/signet/.cookie"),
    );
    let out = big(|| m.export_plan(&node, &refugium_view::create::RealApi));
    assert!(matches!(out, ExportOutcome::Written(_)), "{out:?}");
    let plan = String::from_utf8(m.exported_plan().unwrap().to_vec()).unwrap();
    assert_eq!(
        plan.contains("make grown root 1"),
        layout == Some(drill::Layout::Root),
        "{plan}"
    );
    assert!(plan.contains("hot B 24"), "{plan}");
    assert!(plan.contains("hot-taken C,D"), "{plan}");
    if let Some(l) = layout {
        std::fs::create_dir(l.dir()).unwrap();
    }
    m.approve_offline_sitting(Tip {
        blocks: 324_700,
        mediantime: 1_790_985_000,
    })
    .unwrap();
    let cmd = m.sit_command().unwrap();
    let (closing_in, closing_out) = cmd.closing.clone().unwrap();

    // The production launcher's argv, through terminal.py's pty mode. It blocks until the pane
    // ends, so this case does not wait on it here.
    let path = std::env::var("PATH").unwrap_or_default();
    let search = format!("{}:{path}", bin.parent().unwrap().display());
    let format = Command::new(&bin)
        .arg("--sitting-format")
        .output()
        .expect("start mr-sitting");
    let terminal = Command::new("python3")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../ci/fresh-recovery/wallet_surface/terminal.py"
        ))
        .args(["-e", "/bin/sh", "-c", LAUNCH_SCRIPT, "sh"])
        .arg(search)
        .arg(std::env::var("LANG").unwrap_or_default())
        .arg(&runtime)
        .arg(String::from_utf8(format.stdout).unwrap().trim_end())
        .args(cmd.args())
        .env_clear()
        .env("PATH", &path)
        .env("XDG_RUNTIME_DIR", &runtime)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start terminal.py");
    let mut terminal = Reap(terminal);

    // mr writes the result last (mr offline.rs `deliver_marking`).
    let end = Instant::now() + Duration::from_secs(1800);
    let result_path = loop {
        let found = std::fs::read_dir(&dir.0)
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("refugium-result-") && n.ends_with(".json"))
                    && std::fs::read(p)
                        .ok()
                        .is_some_and(|b| serde_json::from_slice::<serde_json::Value>(&b).is_ok())
            });
        if let Some(p) = found {
            break p;
        }
        if let Some(status) = terminal.0.try_wait().unwrap() {
            panic!("terminal.py ended ({status}) before the helper delivered a result");
        }
        assert!(Instant::now() < end, "the helper delivered no result");
        std::thread::sleep(Duration::from_millis(250));
    };

    // The model imports it by itself, as the window does.
    m.set_runtime_dir(Some(runtime.clone()));
    assert_eq!(m.read_handback(None), ReadOutcome::Read);
    assert_eq!(
        m.offline_return_path().as_deref(),
        Some(result_path.as_path())
    );
    let result: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&result_path).unwrap()).unwrap();
    assert_eq!(result["format"], "refugium-offline-result-2");
    let core = &result["core"];
    let receipt = &result["receipt"];

    // M3: the wallet check, and the hand-back at the `--hand-back` path (delivered at SI-9).
    assert_eq!(receipt["wallet_check"], "passed");
    let hand_back = core["handback"].as_str().unwrap();
    assert_eq!(std::fs::read(&cmd.hand_back).unwrap(), hand_back.as_bytes());
    // M4: the hand-back parses and holds the phone wallet.
    let parsed = handback::parse(hand_back.as_bytes()).unwrap();
    assert!(parsed.hot.is_some(), "the real sitting made a phone wallet");
    // S4, M5: the import minted the card the sitting made, and says so.
    let items_in_receipt = receipt["items"].as_array().unwrap();
    assert_eq!(m.minted().unwrap().digest, core["digest"].as_str().unwrap());
    let banner = m.import_banner().unwrap();
    assert!(
        banner.starts_with(&format!(
            "Every backup of this wallet was read back in the sitting: {} backups in ",
            items_in_receipt.len()
        )),
        "{banner}"
    );
    // M6: I8, the finalizer's closing input, and the copy delivered at `--closing-in`.
    let i8 = closing::parse_i8(core["closing"].as_str().unwrap().as_bytes()).expect("I8 parses");
    assert!(i8.args.iter().any(|a| a == "--hot-record"), "{:?}", i8.args);
    assert_eq!(
        std::fs::read(&closing_in).unwrap(),
        core["closing"].as_str().unwrap().as_bytes()
    );
    // M7: I9, the sitting's closing check, delivered at `--closing-out`.
    let i9 = closing::parse_i9(&std::fs::read(&closing_out).unwrap()).expect("I9 parses");
    assert!(i9.pass, "the sitting's closing check did not pass");

    // M1: where each seed came from (spec 4.4 `seeds[]`), and the phone wallet's letter.
    let seeds = receipt["seeds"].as_array().unwrap();
    let seed = |letter: &str| {
        seeds
            .iter()
            .find(|s| s["letter"] == letter)
            .unwrap_or_else(|| panic!("the receipt has no seed {letter}: {seeds:?}"))
    };
    match layout {
        Some(drill::Layout::Root) => {
            assert_eq!(seed("root 1")["origin"], "drawn");
            assert_eq!(seed("root 1")["holder"], "Alice");
            assert_eq!(seed("B")["origin"], "grown root 1");
            assert_eq!(seed("C")["origin"], "drawn");
            assert_eq!(seed("D")["origin"], "grown root 1");
        }
        Some(drill::Layout::Independent) => {
            for letter in ["B", "C", "D"] {
                assert_eq!(seed(letter)["origin"], "drawn");
            }
        }
        None => {
            assert!(
                !seeds
                    .iter()
                    .any(|s| s["origin"].as_str().unwrap().starts_with("grown")),
                "{seeds:?}"
            );
        }
    }
    if layout != Some(drill::Layout::Root) {
        assert!(
            !seeds
                .iter()
                .any(|s| s["letter"].as_str().unwrap().starts_with("root")),
            "{seeds:?}"
        );
    }
    let phone: Vec<_> = seeds
        .iter()
        .filter(|s| s["origin"].as_str().unwrap().starts_with("phone child of"))
        .collect();
    assert_eq!(phone.len(), 1, "{seeds:?}");
    if layout.is_some() {
        assert_eq!(phone[0]["origin"], "phone child of B");
    }
    let hot = phone[0]["letter"].as_str().unwrap().to_owned();

    // M9 (SI-7c): every item was read back on paper, and every path restores.
    assert_eq!(receipt["test_network_skip"], false);
    let (_, items, _): (String, Vec<(String, String, String)>, Vec<String>) =
        serde_json::from_str(core["inventory"].as_str().unwrap()).unwrap();
    assert_eq!(
        items_in_receipt.len(),
        items.len(),
        "no SI-7b item is taken"
    );
    for item in items_in_receipt {
        assert_eq!(item["state"], "verified", "{item}");
        assert_eq!(
            item["copies"],
            serde_json::json!([{"form": "paper"}]),
            "{item}"
        );
    }
    let recovery = receipt["recovery"].as_array().unwrap();
    assert!(!recovery.is_empty());
    assert!(
        recovery.iter().all(|r| r["restorable"] == true),
        "{recovery:?}"
    );

    // The wallet-side files of the drill, from the delivered result.
    if let Some(l) = layout {
        drill::wallet_files(&m, &result_path, &l.dir());
    }

    // The driver types the holder files after the desktop shows the wallet.
    std::fs::write(
        runtime.join("desktop-shows-wallet"),
        dir.0.display().to_string(),
    )
    .unwrap();
    wait_file(
        &runtime.join("kits-written"),
        600,
        "the driver's kits-written",
    );

    // M8, S8, S9: the inventory against the driver's strings, the canary scan, the holder files.
    let kits = drill::read_kit_files(&runtime.join("kits"));
    drill::check_inventory(&m, layout, &items, &kits, &hot);
    let secrets = drill::secret_strings(&items, &kits);
    assert!(!secrets.is_empty());
    let canaries: Vec<&str> = secrets.iter().map(String::as_str).collect();
    check_public_files(&dir.0, &canaries);
    if let Some(l) = layout {
        for who in ["alice", "bob", "carol"] {
            check_public_file(&l.dir().join(who).join("public-kit.txt"), &canaries);
        }
        drill::check_holder_files(l);
    }

    // The helper ends with status 0, and so does terminal.py.
    wait_file(&runtime.join("terminal-status"), 600, "terminal-status");
    assert_eq!(
        std::fs::read_to_string(runtime.join("terminal-status"))
            .unwrap()
            .trim(),
        "0",
        "the helper did not exit successfully"
    );
    let end = Instant::now() + Duration::from_secs(600);
    let status = loop {
        if let Some(status) = terminal.0.try_wait().unwrap() {
            break status;
        }
        assert!(Instant::now() < end, "terminal.py did not exit");
        std::thread::sleep(Duration::from_millis(100));
    };
    assert!(status.success(), "terminal.py: {status}");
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
